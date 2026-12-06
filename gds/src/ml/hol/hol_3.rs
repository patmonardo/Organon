//! Ordered case denotations and lowering proofs over the shared OpenTheory theories.
//!
//! H4's PMATCH motivates the optional result of a clause and ordered choice.

use super::{
    hol_0::{list_app_beta_rhs_rule, CoreTheory, NaturalNumerals, PairRules},
    hol_1::RewriteIndex,
    hol_2::{
        boolean, decide_boolean_guard, equality, instantiate, CaseProgram, CaseResult,
        ConditionalRules, Pattern,
    },
    name::Name,
    object_thms::ObjectThms,
    rule,
    term::{Constant, Term, TermKind, Variable},
    term_subst::TermSubst,
    theorem::Theorem,
    type_subst::TypeSubst,
    types::{Type, TypeOp},
};

/// OpenTheory constants and computation rules used in a case denotation.
pub struct CaseTheory<'a> {
    core: &'a CoreTheory,
    pairs: &'a PairRules,
    conditionals: ConditionalRules,
    numerals: NaturalNumerals,
    option: TypeOp,
    none: Constant,
    some: Constant,
    option_case: Constant,
    computations: Vec<Theorem>,
    boolean_cases: Theorem,
}

impl<'a> CaseTheory<'a> {
    pub fn from_theorems(
        core: &'a CoreTheory,
        pairs: &'a PairRules,
        imports: &ObjectThms,
    ) -> CaseResult<Self> {
        let option_name =
            |component: &str| Name::new(vec!["Data".into(), "Option".into()], component);
        let constant = |name: Name| -> CaseResult<Constant> {
            Ok(imports
                .peek_const(&name)
                .ok_or_else(|| format!("missing OpenTheory constant {name}"))?
                .data()
                .constant()?
                .clone())
        };
        let option = imports
            .peek_type_op(&option_name("option"))
            .ok_or("missing OpenTheory option type")?
            .data()
            .type_operator()?
            .clone();
        let none = constant(option_name("none"))?;
        let some = constant(option_name("some"))?;
        let option_case = constant(Name::new(
            vec!["Data".into(), "Option".into(), "case".into(), "none".into()],
            "some",
        ))?;
        let conditionals = ConditionalRules::from_theorems(core, imports)?;
        let mut computations = Vec::from(conditionals.computation_laws());
        let universal = core.universal_rules();
        let mut boolean_cases = None;
        let mut have_none = false;
        let mut have_some = false;
        let disjunction = equality(core.disjunction_definition())?.0;
        let truth = boolean(core, true)?;
        let falsity = boolean(core, false)?;
        for (_, proof) in imports.proofs() {
            let theorem = proof.data().theorem()?;
            if !theorem.hypotheses().is_empty() {
                continue;
            }
            let (variables, body) = universal.strip_forall(theorem.conclusion());
            if let [value] = variables.as_slice() {
                if value.ty.is_bool() {
                    let term = Term::variable((*value).clone());
                    let expected = Term::apply_many(
                        disjunction.clone(),
                        [
                            Term::equality(term.clone(), truth.clone())?,
                            Term::equality(term, falsity.clone())?,
                        ],
                    )?;
                    if body == &expected {
                        boolean_cases = Some(theorem.clone());
                    }
                }
            }
            let Some((left, right)) = body.as_equality() else {
                continue;
            };
            let (head, args) = left.strip_applications();
            let [fallback, success, option] = args.as_slice() else {
                continue;
            };
            if !is_constant(head, &option_case) {
                continue;
            }
            let (constructor, arguments) = option.strip_applications();
            if !have_none
                && is_constant(constructor, &none)
                && arguments.is_empty()
                && right == *fallback
                && matches!(fallback.kind(), TermKind::Variable(_))
                && matches!(success.kind(), TermKind::Variable(_))
            {
                computations.push(theorem.clone());
                have_none = true;
            }
            if !have_some && is_constant(constructor, &some) {
                if let [value] = arguments.as_slice() {
                    if matches!(value.kind(), TermKind::Variable(_))
                        && matches!(fallback.kind(), TermKind::Variable(_))
                        && matches!(success.kind(), TermKind::Variable(_))
                        && right == &Term::apply((*success).clone(), (*value).clone())?
                    {
                        computations.push(theorem.clone());
                        have_some = true;
                    }
                }
            }
        }
        if !have_none || !have_some {
            return Err("missing OpenTheory option case computation laws".into());
        }
        Ok(Self {
            core,
            pairs,
            conditionals,
            numerals: NaturalNumerals::from_theorems(imports)?,
            option,
            none,
            some,
            option_case,
            computations,
            boolean_cases: boolean_cases.ok_or("missing OpenTheory Boolean cases theorem")?,
        })
    }

    fn option_type(&self, payload: Type) -> Type {
        Type::operator(self.option.clone(), vec![payload])
    }

    fn none(&self, payload: Type) -> Term {
        Term::constant(self.none.clone(), self.option_type(payload))
    }

    fn some_operator(&self, payload: Type) -> Term {
        let option = self.option_type(payload.clone());
        Term::constant(self.some.clone(), Type::function(payload, option))
    }

    fn some(&self, payload: Term) -> CaseResult<Term> {
        Ok(Term::apply(
            self.some_operator(payload.ty().clone()),
            payload,
        )?)
    }

    fn choose(&self, payload: &Type, row: Term, tail: Term) -> CaseResult<Term> {
        let option = self.option_type(payload.clone());
        let some = self.some_operator(payload.clone());
        let ty = Type::function(
            option.clone(),
            Type::function(some.ty().clone(), Type::function(option.clone(), option)),
        );
        Ok(Term::apply_many(
            Term::constant(self.option_case.clone(), ty),
            [tail, some, row],
        )?)
    }

    fn indexed(&self, index: usize, body: Term) -> CaseResult<Term> {
        Ok(self
            .pairs
            .mk_pair(self.numerals.mk_nat(index.try_into()?)?, body)?)
    }

    /// Denote the ordered clauses at a typed input as an OpenTheory term.
    ///
    /// As in HOL₂, pair patterns inspect explicit pair constructors. Their
    /// components may be symbolic, so the resulting term can be quantified.
    pub fn denote(&self, program: &CaseProgram<'_>, input: &Term) -> CaseResult<Term> {
        if input.ty() != &program.input {
            return Err("expected a case input of the declared type".into());
        }
        let payload = self.pairs.product_type(
            self.numerals.mk_nat(0)?.ty().clone(),
            program.result.clone(),
        );
        let none = self.none(payload.clone());
        let mut tail = none.clone();
        for (index, clause) in program.clauses().iter().enumerate().rev() {
            let mut bindings = Vec::new();
            let row = if clause.pattern.bind(self.pairs, input, &mut bindings) {
                let body = equality(&instantiate(&clause.body, &bindings)?)?.1.clone();
                let success = self.some(self.indexed(index, body)?)?;
                match &clause.guard {
                    Some(guard) => {
                        let guard = equality(&instantiate(guard, &bindings)?)?.1.clone();
                        self.conditionals.term(guard, success, none.clone())?
                    }
                    None => success,
                }
            } else {
                none.clone()
            };
            tail = self.choose(&payload, row, tail)?;
        }
        Ok(tail)
    }

    /// For a guarded pair of bindings and a wildcard fallback, derive
    /// the universally quantified equation between the source and its lowering.
    pub fn prove_pair_fallback(&self, program: &CaseProgram<'_>) -> CaseResult<Theorem> {
        let [first, fallback] = program.clauses() else {
            return Err("expected two case clauses".into());
        };
        let Pattern::Pair(left, right) = &first.pattern else {
            return Err("expected a pair of bindings in the first clause".into());
        };
        let (Pattern::Bind(left), Pattern::Bind(right)) = (&**left, &**right) else {
            return Err("expected two named pair bindings".into());
        };
        if !matches!(fallback.pattern, Pattern::Wildcard(_)) || fallback.guard.is_some() {
            return Err("expected an unconditional wildcard fallback".into());
        }
        let guard = first
            .guard
            .as_ref()
            .ok_or("expected a guarded first clause")?;
        let input = self
            .pairs
            .mk_pair(Term::variable(left.clone()), Term::variable(right.clone()))?;
        let source = self.denote(program, &input)?;
        let lowered = self.conditionals.term(
            guard.clone(),
            self.indexed(0, first.body.clone())?,
            self.indexed(1, fallback.body.clone())?,
        )?;
        let target = self.some(lowered)?;
        let theorem = self.by_boolean_cases(guard, |assumed| {
            self.equate_by_computation(&source, &target, &[assumed])
        })?;
        let universal = self.core.universal_rules();
        universal.gen(left.clone(), &universal.gen(right.clone(), &theorem)?)
    }

    /// Rewrite a matched guarded clause. The body equality can assume the
    /// original guard equals truth. Both input equalities concern the binding
    /// supplied to the row, as in the matched portion of H4's row congruence.
    pub fn guarded_clause_congruence(
        &self,
        guards: &Theorem,
        bodies_on_success: &Theorem,
    ) -> CaseResult<Theorem> {
        let (guard, new_guard) = equality(guards)?;
        let (body, new_body) = equality(bodies_on_success)?;
        let none = self.none(body.ty().clone());
        let original =
            self.conditionals
                .term(guard.clone(), self.some(body.clone())?, none.clone())?;
        let rewritten =
            self.conditionals
                .term(new_guard.clone(), self.some(new_body.clone())?, none)?;
        self.by_boolean_cases(guard, |assumed| {
            let rewritten_guard = rule::trans(&rule::sym(guards)?, &assumed)?;
            let original_step = self.conditionals.reduce(self.core, &original, &assumed)?;
            let rewritten_step =
                self.conditionals
                    .reduce(self.core, &rewritten, &rewritten_guard)?;
            let middle = if equality(&assumed)?.1 == self.core.truth().conclusion() {
                rule::rand(self.some_operator(body.ty().clone()), bodies_on_success)?
            } else {
                Theorem::refl(self.none(body.ty().clone()))?
            };
            Ok(rule::trans(
                &rule::trans(&original_step, &middle)?,
                &rule::sym(&rewritten_step)?,
            )?)
        })
    }

    /// Specialize the preservation theorem and compute its two sides.
    /// Returns the selected clause index and the body result.
    pub fn check_pair_selection(
        &self,
        theorem: &Theorem,
        left: Term,
        right: Term,
    ) -> CaseResult<(u64, Term)> {
        let universal = self.core.universal_rules();
        let at_input = universal.spec(right, &universal.spec(left, theorem)?)?;
        let (source, target) = equality(&at_input)?;
        if !at_input.hypotheses().is_empty() {
            return Err("expected a preservation theorem without hypotheses".into());
        }
        let lowered = self.selection_payload(target)?;
        let (_, arguments) = lowered.strip_applications();
        let [guard, _, _] = arguments.as_slice() else {
            return Err("expected a lowered conditional".into());
        };
        let guard_value = decide_boolean_guard(self.core, guard)?;
        let index = RewriteIndex::new(self.core, &self.computations)?;
        let computed = index.simplify(target, std::slice::from_ref(&guard_value), 0, 128)?;
        let result = equality(&computed)?.1;
        let choice = self.selection_payload(result)?;
        let (clause, body) = self
            .pairs
            .dest_pair(choice)
            .ok_or("expected index and body")?;
        self.equate_by_computation(source, result, std::slice::from_ref(&guard_value))?;
        Ok((
            self.numerals
                .dest_nat(clause)
                .ok_or("expected a clause numeral")?,
            body.clone(),
        ))
    }

    /// Derive existence of a selected result from the lowering witness.
    pub fn prove_coverage(&self, preservation: &Theorem) -> CaseResult<Theorem> {
        let universal = self.core.universal_rules();
        let (binders, _) = universal.strip_forall(preservation.conclusion());
        let [left, right] = binders.as_slice() else {
            return Err("expected a universally quantified pair preservation theorem".into());
        };
        let instance = universal.spec(
            Term::variable((*right).clone()),
            &universal.spec(Term::variable((*left).clone()), preservation)?,
        )?;
        let (source, target) = equality(&instance)?;
        let witness = self.selection_payload(target)?;
        let fresh = |ty: Type| {
            let used = instance.conclusion().free_variables();
            (0..)
                .map(|i| Variable::new(Name::global(format!("case_coverage_{i}")), ty.clone()))
                .find(|variable| !used.contains(variable))
                .expect("fresh variables")
        };
        let result = fresh(witness.ty().clone());
        let predicate = Term::abstract_over(
            result.clone(),
            Term::equality(source.clone(), self.some(Term::variable(result))?)?,
        );
        let exists = self.core.existential_definition();
        let operator_type = Type::function(predicate.ty().clone(), Type::bool());
        let types = TypeSubst::match_type(equality(exists)?.0.ty(), &operator_type)?;
        let definition =
            list_app_beta_rhs_rule(&exists.subst(&TermSubst::new(types, [])?)?, [predicate])?;
        let expanded = equality(&definition)?.1;
        let q = fresh(Type::bool());
        // Specialize the expanded encoding at an arbitrary Boolean q.
        let TermKind::Application(_, abstraction) = expanded.kind() else {
            return Err("expected existential encoding".into());
        };
        let beta =
            Theorem::beta_conv(Term::apply(abstraction.clone(), Term::variable(q.clone()))?)?;
        let implications = self.core.implication_rules();
        let (_, implication) = equality(&beta)?;
        let (_, proposition, _) = implication
            .as_binary_application()
            .ok_or("expected implication")?;
        let specialized =
            universal.spec(witness.clone(), &Theorem::assume(proposition.clone())?)?;
        let (premise, _) = implications.implication_sides(&specialized)?;
        let reduce = Theorem::beta_conv(premise.clone())?;
        let witness_proof = Theorem::eq_mp(&rule::sym(&reduce)?, &instance)?;
        let arbitrary_result = implications.mp(&specialized, &witness_proof)?;
        let encoding = universal.gen(
            q,
            &implications.disch(proposition.clone(), &arbitrary_result)?,
        )?;
        let proved = Theorem::eq_mp(&rule::sym(&definition)?, &encoding)?;
        universal.gen((*left).clone(), &universal.gen((*right).clone(), &proved)?)
    }

    fn selection_payload<'t>(&self, term: &'t Term) -> CaseResult<&'t Term> {
        let (operator, arguments) = term.strip_applications();
        if let [payload] = arguments.as_slice() {
            if is_constant(operator, &self.some) {
                return Ok(payload);
            }
        }
        Err("expected a successful case result".into())
    }

    fn equate_by_computation(
        &self,
        left: &Term,
        right: &Term,
        facts: &[Theorem],
    ) -> CaseResult<Theorem> {
        let index = RewriteIndex::new(self.core, &self.computations)?;
        let left = index.simplify(left, facts, 0, 128)?;
        let right = index.simplify(right, facts, 0, 128)?;
        Ok(rule::trans(&left, &rule::sym(&right)?)?)
    }

    fn by_boolean_cases(
        &self,
        guard: &Term,
        mut branch: impl FnMut(Theorem) -> CaseResult<Theorem>,
    ) -> CaseResult<Theorem> {
        let universal = self.core.universal_rules();
        let implications = self.core.implication_rules();
        let split = universal.spec(guard.clone(), &self.boolean_cases)?;
        let (_, yes, no) = split
            .conclusion()
            .as_binary_application()
            .ok_or("expected Boolean cases disjunction")?;
        let when_true = branch(Theorem::assume(yes.clone())?)?;
        let when_false = branch(Theorem::assume(no.clone())?)?;
        let expanded = list_app_beta_rhs_rule(
            self.core.disjunction_definition(),
            [yes.clone(), no.clone()],
        )?;
        let elimination = universal.spec(
            when_true.conclusion().clone(),
            &Theorem::eq_mp(&expanded, &split)?,
        )?;
        let when_true = implications.disch(yes.clone(), &when_true)?;
        let when_false = implications.disch(no.clone(), &when_false)?;
        implications.mp(&implications.mp(&elimination, &when_true)?, &when_false)
    }
}

fn is_constant(term: &Term, constant: &Constant) -> bool {
    matches!(term.kind(), TermKind::Constant(actual, _) if actual == constant)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::ml::hol::{
        article_version::ArticleVersion,
        hol_2::{conjunction, Clause},
        interpretation::Interpretation,
        object_read, object_write,
        repository::Repository,
        theory_graph::{NativeTheoryBackend, PackageId, Specification, TheoryGraph},
    };

    #[test]
    fn case_laws_and_quantified_lowering_replay() -> CaseResult<()> {
        let repository = Repository::open_source(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ml/hol/theories"),
        )?;
        let base = repository.import(
            &mut TheoryGraph::default(),
            &Specification {
                package: PackageId {
                    name: "base".into(),
                    version: vec![1, 221],
                },
                checksum: None,
                imports: Default::default(),
                interpretation: Interpretation::natural(),
            },
        )?;
        let imports = base.article().thms(&NativeTheoryBackend);
        let core = CoreTheory::from_theorems(imports)?;
        let pairs = PairRules::from_theorems(core.universal_rules(), imports)?;
        let theory = CaseTheory::from_theorems(&core, &pairs, imports)?;
        let m = Variable::new(Name::global("mentions_graph"), Type::bool());
        let l = Variable::new(Name::global("long_enough"), Type::bool());
        let guard = Term::apply_many(
            conjunction(&core)?.clone(),
            [Term::variable(m.clone()), Term::variable(l.clone())],
        )?;
        let truth = boolean(&core, true)?;
        let falsity = boolean(&core, false)?;
        let input_type = pairs.product_type(Type::bool(), Type::bool());
        let first = Clause {
            pattern: Pattern::pair(Pattern::Bind(m.clone()), Pattern::Bind(l.clone())),
            guard: Some(guard.clone()),
            body: truth.clone(),
        };
        let fallback = Clause {
            pattern: Pattern::Wildcard(input_type.clone()),
            guard: None,
            body: falsity.clone(),
        };
        let program = CaseProgram::new(
            &pairs,
            input_type.clone(),
            Type::bool(),
            vec![first.clone(), fallback],
        )?;

        let prove = || theory.prove_pair_fallback(&program);
        let preservation = prove()?;
        let replay =
            |theorem: &Theorem, derive: &dyn Fn() -> CaseResult<Theorem>| -> CaseResult<Theorem> {
                let article = object_write::derive_article(ArticleVersion::V6, imports, derive)?;
                let checked = object_read::read_text(&article)?;
                assert_eq!(checked.exports.len(), 1);
                let proof = &checked.exports.values().next().unwrap().theorem;
                assert_eq!(proof.axioms(), theorem.axioms());
                assert_eq!(proof.hypotheses().len(), theorem.hypotheses().len());
                Ok(proof.clone())
            };
        let checked = replay(&preservation, &prove)?;
        assert!(checked.hypotheses().is_empty());
        let (variables, _) = core.universal_rules().strip_forall(checked.conclusion());
        assert_eq!(variables, [&m, &l]);
        for (mentions, long) in [(true, true), (true, false), (false, true), (false, false)] {
            let (index, body) = theory.check_pair_selection(
                &preservation,
                boolean(&core, mentions)?,
                boolean(&core, long)?,
            )?;
            assert_eq!(index, if mentions && long { 0 } else { 1 });
            assert_eq!(body, boolean(&core, mentions && long)?);
        }
        let coverage = theory.prove_coverage(&preservation)?;
        assert!(coverage.hypotheses().is_empty());
        replay(&coverage, &|| {
            theory.prove_coverage(&theory.prove_pair_fallback(&program)?)
        })?;

        let check_guard = Term::variable(m);
        let changed_guard = Term::variable(l);
        let guard_eq = Term::equality(check_guard.clone(), changed_guard)?;
        let body_eq = Term::equality(check_guard, truth.clone())?;
        let congruence = || {
            theory.guarded_clause_congruence(
                &Theorem::assume(guard_eq.clone())?,
                &Theorem::assume(body_eq.clone())?,
            )
        };
        let law = congruence()?;
        assert_eq!(law.hypotheses().iter().collect::<Vec<_>>(), [&guard_eq]);
        replay(&law, &congruence)?;

        let empty = CaseProgram::new(&pairs, input_type.clone(), Type::bool(), vec![])?;
        let partial = CaseProgram::new(&pairs, input_type.clone(), Type::bool(), vec![first])?;
        let pair = pairs.mk_pair(truth.clone(), truth)?;
        let none = theory.denote(&empty, &pair)?;
        // A pair-typed free variable has no explicit constructor for HOL₂ to inspect.
        let stuck = Term::variable(Variable::new(Name::global("opaque_pair"), input_type));
        let miss = theory.denote(&partial, &stuck)?;
        let missed = theory.equate_by_computation(&miss, &none, &[])?;
        assert!(missed.hypotheses().is_empty());
        Ok(())
    }
}
