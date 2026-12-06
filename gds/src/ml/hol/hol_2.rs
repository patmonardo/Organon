//! Typed patterns and first-match evaluation over OpenTheory terms.

use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
};

use super::{
    hol_0::{alpha_link_conv, list_app_beta_rhs_rule, CoreTheory, PairRules},
    hol_1::rewr_conv,
    name::Name,
    object_thms::ObjectThms,
    rule,
    term::{Term, Variable},
    theorem::Theorem,
    types::Type,
};

pub(super) type CaseResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

#[derive(Clone, Debug)]
pub enum Pattern {
    Bind(Variable),
    Wildcard(Type),
    Pair(Box<Pattern>, Box<Pattern>),
}

impl Pattern {
    pub fn pair(left: Self, right: Self) -> Self {
        Self::Pair(Box::new(left), Box::new(right))
    }

    fn check(&self, pairs: &PairRules, variables: &mut BTreeSet<Variable>) -> CaseResult<Type> {
        Ok(match self {
            Self::Bind(variable) => {
                if !variables.insert(variable.clone())
                    || variables
                        .iter()
                        .any(|bound| bound.name == variable.name && bound != variable)
                {
                    return Err(format!("duplicate pattern binding {}", variable.name).into());
                }
                variable.ty.clone()
            }
            Self::Wildcard(ty) => ty.clone(),
            Self::Pair(left, right) => {
                let left = left.check(pairs, variables)?;
                let right = right.check(pairs, variables)?;
                pairs.product_type(left, right)
            }
        })
    }

    pub(super) fn bind(&self, pairs: &PairRules, term: &Term, bindings: &mut Vec<Binding>) -> bool {
        match self {
            Self::Bind(variable) => {
                bindings.push((variable.clone(), term.clone()));
                true
            }
            Self::Wildcard(_) => true,
            Self::Pair(left, right) => pairs.dest_pair(term).is_some_and(|(a, b)| {
                left.bind(pairs, a, bindings) && right.bind(pairs, b, bindings)
            }),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Clause {
    pub pattern: Pattern,
    pub guard: Option<Term>,
    pub body: Term,
}

pub type Binding = (Variable, Term);

#[derive(Debug)]
pub enum ClauseOutcome {
    PatternMiss,
    GuardFalse {
        bindings: Vec<Binding>,
        proof: Theorem,
    },
    Selected {
        bindings: Vec<Binding>,
        guard: Option<Theorem>,
        body: Theorem,
    },
}

#[derive(Debug)]
pub struct CaseEvaluation {
    /// Outcomes in source order, ending at the selected clause when one applies.
    pub outcomes: Vec<ClauseOutcome>,
}

impl CaseEvaluation {
    /// Return the zero-based clause index and its instantiated body.
    pub fn selected(&self) -> Option<(usize, &Term)> {
        let ClauseOutcome::Selected { body, .. } = self.outcomes.last()? else {
            return None;
        };
        Some((self.outcomes.len() - 1, body.conclusion().as_equality()?.1))
    }
}

/// A checked ordered case expression over constructor values.
pub struct CaseProgram<'a> {
    pairs: &'a PairRules,
    pub(super) input: Type,
    pub(super) result: Type,
    clauses: Vec<Clause>,
}

impl<'a> CaseProgram<'a> {
    pub fn new(
        pairs: &'a PairRules,
        input: Type,
        result: Type,
        clauses: Vec<Clause>,
    ) -> CaseResult<Self> {
        for clause in &clauses {
            let mut variables = BTreeSet::new();
            if clause.pattern.check(pairs, &mut variables)? != input {
                return Err("pattern type differs from case input type".into());
            }
            if clause.guard.as_ref().is_some_and(|guard| !guard.is_bool()) {
                return Err("case guard must have Boolean type".into());
            }
            if clause.body.ty() != &result {
                return Err("clause body type differs from case result type".into());
            }
            for expression in clause.guard.iter().chain([&clause.body]) {
                if !expression.free_variables().is_subset(&variables) {
                    return Err("case expression uses a variable outside its pattern".into());
                }
            }
        }
        Ok(Self {
            pairs,
            input,
            result,
            clauses,
        })
    }

    pub fn clauses(&self) -> &[Clause] {
        &self.clauses
    }

    /// Select the first matching clause whose guard is proved equal to truth.
    /// The guard conversion must prove a closed equality to truth or falsity.
    pub fn evaluate(
        &self,
        core: &CoreTheory,
        input: &Term,
        mut decide: impl FnMut(&Term) -> CaseResult<Theorem>,
    ) -> CaseResult<CaseEvaluation> {
        if input.ty() != &self.input || !input.free_variables().is_empty() {
            return Err("expected a closed case input of the declared type".into());
        }
        let truth = boolean(core, true)?;
        let falsity = boolean(core, false)?;
        let mut outcomes = Vec::new();
        for clause in &self.clauses {
            let mut bindings = Vec::new();
            if !clause.pattern.bind(self.pairs, input, &mut bindings) {
                outcomes.push(ClauseOutcome::PatternMiss);
                continue;
            }
            let guard = if let Some(guard) = &clause.guard {
                let instantiation = instantiate(guard, &bindings)?;
                let (_, guard) = equality(&instantiation)?;
                let decision = decide(guard)?;
                let (source, value) = equality(&decision)?;
                if !decision.hypotheses().is_empty() || !source.alpha_eq(guard) {
                    return Err("guard decision must prove an equality for the instantiated guard without hypotheses".into());
                }
                let passes = if value == &truth {
                    true
                } else if value == &falsity {
                    false
                } else {
                    return Err("guard decision must conclude truth or falsity".into());
                };
                let proof = rule::trans(&instantiation, &decision)?;
                if !passes {
                    outcomes.push(ClauseOutcome::GuardFalse { bindings, proof });
                    continue;
                }
                Some(proof)
            } else {
                None
            };
            let body = instantiate(&clause.body, &bindings)?;
            outcomes.push(ClauseOutcome::Selected {
                bindings,
                guard,
                body,
            });
            break;
        }
        Ok(CaseEvaluation { outcomes })
    }

    /// Prove the result of a closed case with a matching unconditional fallback.
    /// Structural matches determine the residual conditional expression.
    pub fn prove_selection(
        &self,
        core: &CoreTheory,
        conditionals: &ConditionalRules,
        input: &Term,
        decide: impl FnMut(&Term) -> CaseResult<Theorem>,
    ) -> CaseResult<Theorem> {
        let evaluation = self.evaluate(core, input, decide)?;
        let Some((selected, ClauseOutcome::Selected { guard, body, .. })) =
            evaluation.outcomes.iter().enumerate().next_back()
        else {
            return Err("expected a selected case clause".into());
        };

        let mut guarded = Vec::new();
        let mut fallback = None;
        for (index, clause) in self.clauses.iter().enumerate() {
            let mut bindings = Vec::new();
            if !clause.pattern.bind(self.pairs, input, &mut bindings) {
                continue;
            }
            let body = equality(&instantiate(&clause.body, &bindings)?)?.0.clone();
            if let Some(guard) = &clause.guard {
                let guard = equality(&instantiate(guard, &bindings)?)?.0.clone();
                guarded.push((index, guard, body));
            } else {
                fallback = Some(body);
                break;
            }
        }
        let mut tail = fallback.ok_or("expected a matching unconditional fallback")?;
        let mut conditionals_by_clause = BTreeMap::new();
        for (index, guard, body) in guarded.into_iter().rev() {
            let term = conditionals.term(guard, body, tail)?;
            conditionals_by_clause.insert(index, term.clone());
            tail = term;
        }

        let mut proof = body.clone();
        if let Some(guard) = guard {
            proof = rule::trans(
                &conditionals.reduce(
                    core,
                    conditionals_by_clause
                        .get(&selected)
                        .ok_or("missing selected conditional")?,
                    guard,
                )?,
                &proof,
            )?;
        }
        for (index, outcome) in evaluation.outcomes[..selected].iter().enumerate().rev() {
            if let ClauseOutcome::GuardFalse { proof: guard, .. } = outcome {
                proof = rule::trans(
                    &conditionals.reduce(
                        core,
                        conditionals_by_clause
                            .get(&index)
                            .ok_or("missing skipped conditional")?,
                        guard,
                    )?,
                    &proof,
                )?;
            }
        }
        Ok(proof)
    }
}

/// The polymorphic OpenTheory conditional and its two computation laws.
pub struct ConditionalRules {
    operator: super::term::Constant,
    when_true: Theorem,
    when_false: Theorem,
}

impl ConditionalRules {
    pub fn from_theorems(core: &CoreTheory, imports: &ObjectThms) -> CaseResult<Self> {
        let name = Name::new(vec!["Data".into(), "Bool".into()], "cond");
        let operator = imports
            .peek_const(&name)
            .ok_or("missing Boolean conditional")?
            .data()
            .constant()?
            .clone();
        let law = |condition: bool| -> CaseResult<Theorem> {
            let boolean = boolean(core, condition)?;
            for (_, proof) in imports.proofs() {
                let theorem = proof.data().theorem()?;
                let (variables, body) = core.universal_rules().strip_forall(theorem.conclusion());
                let [a, b] = variables.as_slice() else {
                    continue;
                };
                let Some((left, right)) = body.as_equality() else {
                    continue;
                };
                let (head, arguments) = left.strip_applications();
                if theorem.hypotheses().is_empty()
                    && matches!(head.kind(), super::term::TermKind::Constant(actual, _) if actual == &operator)
                    && matches!(a.ty.kind(), super::types::TypeKind::Variable(_))
                    && arguments
                        == [
                            &boolean,
                            &Term::variable((*a).clone()),
                            &Term::variable((*b).clone()),
                        ]
                    && right
                        == &Term::variable(if condition {
                            (*a).clone()
                        } else {
                            (*b).clone()
                        })
                {
                    return Ok(theorem.clone());
                }
            }
            Err("missing Boolean conditional computation law".into())
        };
        let when_true = law(true)?;
        let when_false = law(false)?;
        Ok(Self {
            operator,
            when_true,
            when_false,
        })
    }

    pub(super) fn term(&self, condition: Term, yes: Term, no: Term) -> CaseResult<Term> {
        let ty = yes.ty().clone();
        let operator_type = Type::function(
            Type::bool(),
            Type::function(ty.clone(), Type::function(ty.clone(), ty)),
        );
        Ok(Term::apply_many(
            Term::constant(self.operator.clone(), operator_type),
            [condition, yes, no],
        )?)
    }

    pub(super) fn computation_laws(&self) -> [Theorem; 2] {
        [self.when_true.clone(), self.when_false.clone()]
    }

    pub(super) fn reduce(
        &self,
        core: &CoreTheory,
        term: &Term,
        guard: &Theorem,
    ) -> CaseResult<Theorem> {
        let (operator, arguments) = term.strip_applications();
        let [input_condition, yes, no] = arguments.as_slice() else {
            return Err("expected a conditional".into());
        };
        let (condition, value) = equality(guard)?;
        let law = if value == &boolean(core, true)? {
            &self.when_true
        } else if value == &boolean(core, false)? {
            &self.when_false
        } else {
            return Err("expected a Boolean guard decision".into());
        };
        if !input_condition.alpha_eq(condition) {
            return Err("guard proof does not match residual conditional".into());
        }
        let lifted = rule::rator(
            &rule::rator(&rule::rand(operator.clone(), guard)?, (*yes).clone())?,
            (*no).clone(),
        )?;
        let (_, rewritten) = equality(&lifted)?;
        let proof = rewr_conv(core.universal_rules(), law, rewritten)?;
        Ok(rule::trans(&lifted, &proof)?)
    }
}

pub(super) fn instantiate(term: &Term, bindings: &[Binding]) -> CaseResult<Theorem> {
    let abstraction = Term::abstract_many(
        bindings.iter().map(|(variable, _)| variable.clone()),
        term.clone(),
    );
    list_app_beta_rhs_rule(
        &Theorem::refl(abstraction)?,
        bindings.iter().map(|(_, value)| value.clone()),
    )
}

pub(super) fn equality(proof: &Theorem) -> CaseResult<(&Term, &Term)> {
    proof
        .conclusion()
        .as_equality()
        .ok_or_else(|| "expected an equality theorem".into())
}

/// The imported Boolean constants used by the first case fragment.
pub fn boolean(core: &CoreTheory, value: bool) -> CaseResult<Term> {
    if value {
        Ok(core.truth().conclusion().clone())
    } else {
        Ok(equality(core.falsity_definition())?.0.clone())
    }
}

pub fn conjunction(core: &CoreTheory) -> CaseResult<&Term> {
    Ok(equality(core.conjunction_definition())?.0)
}

/// Decide closed Boolean guards built from truth, falsity and conjunction.
pub fn decide_boolean_guard(core: &CoreTheory, term: &Term) -> CaseResult<Theorem> {
    let truth = core.truth();
    let falsity = boolean(core, false)?;
    if term == truth.conclusion() || term == &falsity {
        return Ok(Theorem::refl(term.clone())?);
    }
    let operator = conjunction(core)?;
    let (head, left, right) = term
        .as_binary_application()
        .ok_or("unsupported Boolean guard")?;
    if head != operator {
        return Err("unsupported Boolean guard".into());
    }
    let left = decide_boolean_guard(core, left)?;
    let right = decide_boolean_guard(core, right)?;
    let (_, a) = equality(&left)?;
    let (_, b) = equality(&right)?;
    let reduced = Term::apply_many(operator.clone(), [a.clone(), b.clone()])?;
    let premises = super::hol_0::mk_bin_rule(operator.clone(), &left, &right)?;
    let rules = core.conjunction_rules();
    let result = if a == truth.conclusion() && b == truth.conclusion() {
        Theorem::deduct_antisym(&rules.conj(truth, truth)?, truth)?
    } else {
        let assumed = Theorem::assume(reduced.clone())?;
        let false_proof = if a == &falsity {
            rules.conjunct1(&assumed)?
        } else {
            rules.conjunct2(&assumed)?
        };
        let all = Theorem::eq_mp(core.falsity_definition(), &Theorem::assume(falsity)?)?;
        let from_false = core.universal_rules().spec(reduced.clone(), &all)?;
        Theorem::deduct_antisym(&from_false, &false_proof)?
    };
    let (source, _) = equality(&premises)?;
    let link = alpha_link_conv(source.clone(), term.clone())?;
    Ok(rule::trans(&rule::trans(&link, &premises)?, &result)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ml::hol::{
        article_version::ArticleVersion,
        interpretation::Interpretation,
        object_read, object_write,
        repository::Repository,
        theory_graph::{NativeTheoryBackend, PackageId, Specification, TheoryGraph},
    };
    use std::path::Path;

    #[test]
    fn ordered_pattern_cases_check_types_select_first_and_replay_proofs() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ml/hol/theories");
        let repository = Repository::open_source(path).unwrap();
        let spec = Specification {
            package: PackageId {
                name: "base".into(),
                version: vec![1, 221],
            },
            checksum: None,
            imports: Default::default(),
            interpretation: Interpretation::natural(),
        };
        let base = repository
            .import(&mut TheoryGraph::default(), &spec)
            .unwrap();
        let imports = base.article().thms(&NativeTheoryBackend);
        let run = || -> CaseResult<Theorem> {
            let core = CoreTheory::from_theorems(imports)?;
            let pairs = PairRules::from_theorems(core.universal_rules(), imports)?;
            let conditionals = ConditionalRules::from_theorems(&core, imports)?;
            let truth = boolean(&core, true)?;
            let falsity = boolean(&core, false)?;
            let input_type = pairs.product_type(Type::bool(), Type::bool());
            let x = Variable::new(Name::global("x"), Type::bool());
            let y = Variable::new(Name::global("y"), Type::bool());
            let pattern = Pattern::pair(Pattern::Bind(x.clone()), Pattern::Bind(y.clone()));
            let first = Clause {
                pattern,
                guard: Some(Term::variable(x.clone())),
                body: Term::variable(y.clone()),
            };
            let fallback = Clause {
                pattern: Pattern::Wildcard(input_type.clone()),
                guard: None,
                body: truth.clone(),
            };
            let program = CaseProgram::new(
                &pairs,
                input_type.clone(),
                Type::bool(),
                vec![first.clone(), fallback.clone()],
            )?;
            let choose = |guard: &Term| decide_boolean_guard(&core, guard);
            let both = pairs.mk_pair(truth.clone(), falsity.clone())?;
            let one = program.evaluate(&core, &both, choose)?;
            assert_eq!(one.selected(), Some((0, &falsity)));
            assert!(
                matches!(&one.outcomes[0], ClauseOutcome::Selected { bindings, .. }
                if bindings == &[(x.clone(), truth.clone()), (y.clone(), falsity.clone())])
            );

            let rejected = pairs.mk_pair(falsity.clone(), falsity.clone())?;
            let result = program.evaluate(&core, &rejected, choose)?;
            assert!(matches!(
                result.outcomes[0],
                ClauseOutcome::GuardFalse { .. }
            ));
            assert_eq!(result.selected(), Some((1, &truth)));
            let proof = program.prove_selection(&core, &conditionals, &rejected, choose)?;
            assert_eq!(equality(&proof)?.1, &truth);
            assert!(proof.hypotheses().is_empty());
            let earlier = program.prove_selection(&core, &conditionals, &both, choose)?;
            assert_eq!(equality(&earlier)?.1, &falsity);

            let v = Variable::new(Name::global("identity"), input_type.clone());
            let stuck = Term::apply(
                Term::abstract_over(v.clone(), Term::variable(v)),
                rejected.clone(),
            )?;
            let missed = program.evaluate(&core, &stuck, choose)?;
            assert!(matches!(missed.outcomes[0], ClauseOutcome::PatternMiss));
            let partial = CaseProgram::new(
                &pairs,
                input_type.clone(),
                Type::bool(),
                vec![first.clone()],
            )?;
            assert!(partial
                .evaluate(&core, &rejected, choose)?
                .selected()
                .is_none());
            assert!(program.evaluate(&core, &truth, choose).is_err());

            let duplicate = Clause {
                pattern: Pattern::pair(Pattern::Bind(x.clone()), Pattern::Bind(x)),
                ..first
            };
            assert!(
                CaseProgram::new(&pairs, input_type.clone(), Type::bool(), vec![duplicate])
                    .is_err()
            );
            let wrong_body = Clause {
                body: rejected,
                ..fallback
            };
            assert!(CaseProgram::new(&pairs, input_type, Type::bool(), vec![wrong_body]).is_err());
            Ok(proof)
        };
        let proof = run().unwrap();
        let text = object_write::derive_article(ArticleVersion::V6, imports, run).unwrap();
        let replayed = object_read::read_text(&text).unwrap();
        assert_eq!(
            replayed.exports[proof.sequent()].theorem.axioms(),
            proof.axioms()
        );
    }
}
