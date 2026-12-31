//! Shared Boolean definitions and derived inference over OpenTheory.

use std::collections::BTreeSet;

use crate::ml::hol::{
    name::Name,
    object_read::ReadArticle,
    object_thms::ObjectThms,
    rule,
    term::{ConstantProvenance, Term, TermKind, Variable},
    term_subst::TermSubst,
    theorem::Theorem,
    type_subst::TypeSubst,
    types::Type,
};

use super::{
    equal::{beta_apply, equation, equation_term, list_app_beta_rhs_rule},
    RuleResult,
};

/// The Boolean part of HOL Zero's CoreThry, using OpenTheory definitions.
pub struct CoreTheory {
    truth_definition: Theorem,
    falsity_definition: Theorem,
    negation_definition: Theorem,
    disjunction_definition: Theorem,
    existential_definition: Theorem,
    implication: ImplicationRules,
    universal: UniversalRules,
}

impl CoreTheory {
    /// Load the defining theorems exported by the standard bool-def article.
    pub fn from_bool_def(article: &ReadArticle) -> RuleResult<Self> {
        Self::from_definitions(|name| boolean_definition(article, name))
    }

    /// Load Boolean definitions from a replayed package that exports bool-def.
    pub fn from_theorems(imports: &ObjectThms) -> RuleResult<Self> {
        Self::from_definitions(|name| {
            find_boolean_definition(
                imports
                    .proofs()
                    .filter_map(|(_, proof)| proof.data().theorem().ok()),
                name,
            )
        })
    }

    fn from_definitions(definition: impl Fn(&str) -> RuleResult<Theorem>) -> RuleResult<Self> {
        let truth_definition = definition("T")?;
        let truth = prove_truth(&truth_definition)?;
        Ok(Self {
            truth_definition,
            falsity_definition: definition("F")?,
            negation_definition: definition("~")?,
            disjunction_definition: definition("\\/")?,
            existential_definition: definition("?")?,
            implication: ImplicationRules {
                conjunction: ConjunctionRules {
                    truth: truth.clone(),
                    conjunction: definition("/\\")?,
                },
                implication: definition("==>")?,
            },
            universal: UniversalRules {
                truth,
                forall: definition("!")?,
            },
        })
    }

    pub fn truth_definition(&self) -> &Theorem {
        &self.truth_definition
    }

    pub fn truth(&self) -> &Theorem {
        &self.universal.truth
    }

    pub(in crate::ml::hol) fn falsity_definition(&self) -> &Theorem {
        &self.falsity_definition
    }

    pub(in crate::ml::hol) fn negation_definition(&self) -> &Theorem {
        &self.negation_definition
    }

    /// The defining equation for Boolean disjunction, used to build case splits.
    pub fn disjunction_definition(&self) -> &Theorem {
        &self.disjunction_definition
    }

    pub fn conjunction_definition(&self) -> &Theorem {
        &self.conjunction_rules().conjunction
    }

    pub fn implication_definition(&self) -> &Theorem {
        &self.implication.implication
    }

    pub fn universal_definition(&self) -> &Theorem {
        &self.universal.forall
    }

    pub fn existential_definition(&self) -> &Theorem {
        &self.existential_definition
    }

    pub fn conjunction_rules(&self) -> &ConjunctionRules {
        &self.implication.conjunction
    }

    pub fn implication_rules(&self) -> &ImplicationRules {
        &self.implication
    }

    pub fn universal_rules(&self) -> &UniversalRules {
        &self.universal
    }

    /// Derive the statement of HZ's implication antisymmetry axiom.
    pub fn implication_antisymmetry(&self) -> RuleResult<Theorem> {
        let p = Variable::new(Name::global("p"), Type::bool());
        let q = Variable::new(Name::global("q"), Type::bool());
        let lhs = Term::variable(p.clone());
        let rhs = Term::variable(q.clone());
        let (implies, _) = equation(self.implication_definition())?;
        let forward = Term::apply_many(implies.clone(), [lhs.clone(), rhs.clone()])?;
        let backward = Term::apply_many(implies.clone(), [rhs.clone(), lhs.clone()])?;

        let proved_q = self
            .implication
            .mp(&Theorem::assume(forward.clone())?, &Theorem::assume(lhs)?)?;
        let proved_p = self
            .implication
            .mp(&Theorem::assume(backward.clone())?, &Theorem::assume(rhs)?)?;
        let equality = Theorem::deduct_antisym(&proved_p, &proved_q)?;
        let backward_implies_equality = self.implication.disch(backward, &equality)?;
        let both_imply_equality = self
            .implication
            .disch(forward, &backward_implies_equality)?;
        let for_q = self.universal.gen(q, &both_imply_equality)?;
        self.universal.gen(p, &for_q)
    }
}

/// The Boolean definitions needed for HOL Zero's implication rules.
pub struct ImplicationRules {
    conjunction: ConjunctionRules,
    implication: Theorem,
}

impl ImplicationRules {
    /// Select the defining equations from the standard OpenTheory bool-def article.
    pub fn from_bool_def(article: &ReadArticle) -> RuleResult<Self> {
        Ok(Self {
            conjunction: ConjunctionRules::from_bool_def(article)?,
            implication: boolean_definition(article, "==>")?,
        })
    }

    /// Discharge an antecedent, removing it from the hypotheses if present.
    pub fn disch(&self, antecedent: Term, theorem: &Theorem) -> RuleResult<Theorem> {
        let assumed = Theorem::assume(antecedent.clone())?;
        let consequent = theorem.conclusion().clone();
        let conjunction = self.conjunction.conj(&assumed, theorem)?;
        let from_conjunction = self
            .conjunction
            .conjunct1(&Theorem::assume(conjunction.conclusion().clone())?)?;
        // The two directions establish (p /\ q) = p while discharging p.
        let equality = Theorem::deduct_antisym(&conjunction, &from_conjunction)?;
        let definition = expand_binary(&self.implication, antecedent, consequent)?;
        Ok(Theorem::eq_mp(&rule::sym(&definition)?, &equality)?)
    }

    /// Apply an implication to a theorem proving its antecedent.
    pub fn mp(&self, implication: &Theorem, antecedent: &Theorem) -> RuleResult<Theorem> {
        let (premise, consequent) = self.implication_sides(implication)?;
        let definition = expand_binary(&self.implication, premise.clone(), consequent.clone())?;
        let equality = Theorem::eq_mp(&definition, implication)?;
        let conjunction = Theorem::eq_mp(&rule::sym(&equality)?, antecedent)?;
        self.conjunction.conjunct2(&conjunction)
    }

    /// Move the antecedent of an implication into the hypotheses.
    pub fn undisch(&self, implication: &Theorem) -> RuleResult<Theorem> {
        let (premise, _) = self.implication_sides(implication)?;
        self.mp(implication, &Theorem::assume(premise.clone())?)
    }

    /// Add a Boolean hypothesis without changing the theorem's conclusion.
    pub fn add_asm(&self, hypothesis: Term, theorem: &Theorem) -> RuleResult<Theorem> {
        self.undisch(&self.disch(hypothesis, theorem)?)
    }

    pub(in crate::ml::hol) fn implication_sides<'a>(
        &self,
        theorem: &'a Theorem,
    ) -> RuleResult<(&'a Term, &'a Term)> {
        binary_operands(theorem.conclusion(), equation(&self.implication)?.0)
            .ok_or_else(|| "expected an implication theorem".into())
    }
}

/// Conjunction introduction and elimination over the OpenTheory Boolean theory.
pub struct ConjunctionRules {
    truth: Theorem,
    conjunction: Theorem,
}

impl ConjunctionRules {
    /// Load the definitions of truth and conjunction from the bool-def article.
    pub fn from_bool_def(article: &ReadArticle) -> RuleResult<Self> {
        Ok(Self {
            truth: truth_theorem(article)?,
            conjunction: boolean_definition(article, "/\\")?,
        })
    }

    /// Prove the conjunction of two conclusions under their combined hypotheses.
    pub fn conj(&self, left: &Theorem, right: &Theorem) -> RuleResult<Theorem> {
        let p = left.conclusion();
        let q = right.conclusion();
        let definition = expand_binary(&self.conjunction, p.clone(), q.clone())?;
        let (function, _) = equation_term(equation(&definition)?.1)?;
        let TermKind::Abstraction(binder, _) = function.kind() else {
            return Err("expected an abstraction in the conjunction definition".into());
        };

        // Choose a binder fresh in the input so abstraction cannot capture a
        // variable in a hypothesis.
        let used = left
            .hypotheses()
            .iter()
            .chain(right.hypotheses())
            .chain([p, q, self.truth.conclusion()])
            .flat_map(Term::free_variables)
            .collect::<BTreeSet<_>>();
        let binder = (0..)
            .map(|index| Variable::new(Name::global(format!("f{index}")), binder.ty.clone()))
            .find(|variable| !used.contains(variable))
            .expect("the input has finitely many free variables");

        let left_eq = Theorem::deduct_antisym(left, &self.truth)?;
        let right_eq = Theorem::deduct_antisym(right, &self.truth)?;
        let applied = mk_bin_rule(Term::variable(binder.clone()), &left_eq, &right_eq)?;
        let equality = Theorem::abs(binder, &applied)?;
        let conjunction = Theorem::eq_mp(&rule::sym(&definition)?, &equality)?;
        let truth = self.truth.conclusion();
        if left
            .hypotheses()
            .iter()
            .chain(right.hypotheses())
            .any(|hypothesis| hypothesis.alpha_eq(truth))
        {
            // Deduction antisymmetry can discharge truth when forming operand equalities.
            return Ok(rule::prove_hyp(
                &Theorem::assume(truth.clone())?,
                &conjunction,
            )?);
        }
        Ok(conjunction)
    }

    /// Prove the left conjunct under the original hypotheses.
    pub fn conjunct1(&self, conjunction: &Theorem) -> RuleResult<Theorem> {
        self.project(conjunction, false)
    }

    /// Prove the right conjunct under the original hypotheses.
    pub fn conjunct2(&self, conjunction: &Theorem) -> RuleResult<Theorem> {
        self.project(conjunction, true)
    }

    fn project(&self, conjunction: &Theorem, take_right: bool) -> RuleResult<Theorem> {
        let (left, right) =
            binary_operands(conjunction.conclusion(), equation(&self.conjunction)?.0)
                .ok_or("expected a conjunction theorem")?;
        let definition = expand_binary(&self.conjunction, left.clone(), right.clone())?;
        // Conjunction equates two functions. Applying the same projection
        // to each yields an equality between the selected operand and truth.
        let functions = Theorem::eq_mp(&definition, conjunction)?;
        let a = Variable::new(Name::global("a"), Type::bool());
        let b = Variable::new(Name::global("b"), Type::bool());
        let selected = if take_right { b.clone() } else { a.clone() };
        let projection = Term::abstract_over(a, Term::abstract_over(b, Term::variable(selected)));
        let applied = rule::rator(&functions, projection.clone())?;
        let (with_operands, with_truth) = equation(&applied)?;
        let reduce = |term: &Term, p, q| -> RuleResult<Theorem> {
            let outer = Theorem::beta_conv(term.clone())?;
            let inner = beta2(projection.clone(), p, q)?;
            Ok(rule::trans(&outer, &inner)?)
        };
        let operands = reduce(with_operands, left.clone(), right.clone())?;
        let truth = self.truth.conclusion();
        let truth_result = reduce(with_truth, truth.clone(), truth.clone())?;
        let selected_eq_truth = rule::trans(
            &rule::trans(&rule::sym(&operands)?, &applied)?,
            &truth_result,
        )?;
        Ok(Theorem::eq_mp(
            &rule::sym(&selected_eq_truth)?,
            &self.truth,
        )?)
    }
}

pub(super) fn binary_operands<'a>(term: &'a Term, expected: &Term) -> Option<(&'a Term, &'a Term)> {
    let (operator, left, right) = term.as_binary_application()?;
    (operator == expected).then_some((left, right))
}

/// Lift two equalities through a fixed curried binary function.
pub fn mk_bin_rule(function: Term, left: &Theorem, right: &Theorem) -> RuleResult<Theorem> {
    let partial = rule::rand(function, left)?;
    Ok(Theorem::app(&partial, right)?)
}

/// Universal introduction and elimination derived from the OpenTheory Boolean definitions.
pub struct UniversalRules {
    truth: Theorem,
    forall: Theorem,
}

impl UniversalRules {
    /// Load the definitions of truth and universal quantification from the bool-def article.
    pub fn from_bool_def(article: &ReadArticle) -> RuleResult<Self> {
        Ok(Self {
            truth: truth_theorem(article)?,
            forall: boolean_definition(article, "!")?,
        })
    }

    /// Return the variable and body of one explicit universal binder.
    pub fn dest_forall<'a>(&self, term: &'a Term) -> Option<(&'a Variable, &'a Term)> {
        let (_, variable, body) = self.forall_abstraction(term)?;
        Some((variable, body))
    }

    /// Peel off the leading universal binders, outermost first.
    pub fn strip_forall<'a>(&self, term: &'a Term) -> (Vec<&'a Variable>, &'a Term) {
        let mut variables = Vec::new();
        let mut body = term;
        while let Some((variable, inner)) = self.dest_forall(body) {
            variables.push(variable);
            body = inner;
        }
        (variables, body)
    }

    /// Specialize a universally quantified theorem at a term of the binder's type.
    pub fn spec(&self, term: Term, theorem: &Theorem) -> RuleResult<Theorem> {
        let (predicate, _, _) = self
            .forall_abstraction(theorem.conclusion())
            .ok_or("expected a universally quantified theorem with an explicit binder")?;
        let definition = self.expand_forall(predicate.clone())?;
        let functions = Theorem::eq_mp(&definition, theorem)?;
        let eq_truth = beta_apply(&functions, &Theorem::refl(term)?)?;
        Ok(Theorem::eq_mp(&rule::sym(&eq_truth)?, &self.truth)?)
    }

    /// Generalize over a variable that does not occur free in any hypothesis.
    pub fn gen(&self, variable: Variable, theorem: &Theorem) -> RuleResult<Theorem> {
        let predicate = Term::abstract_over(variable.clone(), theorem.conclusion().clone());
        let mut eq_truth = Theorem::deduct_antisym(theorem, &self.truth)?;
        let truth = self.truth.conclusion();
        if theorem.hypotheses().iter().any(|hyp| hyp.alpha_eq(truth)) {
            // Deduction antisymmetry discharges truth, but GEN preserves the hypotheses.
            eq_truth = rule::prove_hyp(&Theorem::assume(truth.clone())?, &eq_truth)?;
        }
        let functions = Theorem::abs(variable, &eq_truth)?;
        let definition = self.expand_forall(predicate)?;
        Ok(Theorem::eq_mp(&rule::sym(&definition)?, &functions)?)
    }

    /// From equality of Boolean bodies, prove equality under universal quantification.
    pub fn mk_forall_rule(&self, variable: Variable, theorem: &Theorem) -> RuleResult<Theorem> {
        let predicates = Theorem::abs(variable, theorem)?;
        let (left, _) = equation(&predicates)?;
        let definition = self.instantiate_forall_definition(left.ty())?;
        let (forall, _) = equation(&definition)?;
        Ok(rule::rand(forall.clone(), &predicates)?)
    }

    fn forall_abstraction<'a>(&self, term: &'a Term) -> Option<(&'a Term, &'a Variable, &'a Term)> {
        let (forall, _) = self.forall.conclusion().as_equality()?;
        let TermKind::Constant(expected, _) = forall.kind() else {
            return None;
        };
        let TermKind::Application(operator, predicate) = term.kind() else {
            return None;
        };
        let (TermKind::Constant(actual, _), TermKind::Abstraction(variable, body)) =
            (operator.kind(), predicate.kind())
        else {
            return None;
        };
        (actual == expected && term.is_bool() && body.is_bool())
            .then_some((predicate, variable, body))
    }

    fn instantiate_forall_definition(&self, predicate_type: &Type) -> RuleResult<Theorem> {
        let (operator, _) = equation(&self.forall)?;
        let types = TypeSubst::match_type(
            operator.ty(),
            &Type::function(predicate_type.clone(), Type::bool()),
        )?;
        Ok(self.forall.subst(&TermSubst::new(types, [])?)?)
    }

    fn expand_forall(&self, predicate: Term) -> RuleResult<Theorem> {
        let definition = self.instantiate_forall_definition(predicate.ty())?;
        let application = rule::rator(&definition, predicate)?;
        let (_, right) = equation(&application)?;
        Ok(rule::trans(
            &application,
            &Theorem::beta_conv(right.clone())?,
        )?)
    }
}

fn truth_theorem(article: &ReadArticle) -> RuleResult<Theorem> {
    prove_truth(&boolean_definition(article, "T")?)
}

fn prove_truth(definition: &Theorem) -> RuleResult<Theorem> {
    let (_, right) = equation(definition)?;
    let (identity, _) = equation_term(right)?;
    Ok(Theorem::eq_mp(
        &rule::sym(definition)?,
        &Theorem::refl(identity.clone())?,
    )?)
}

fn boolean_definition(article: &ReadArticle, name: &str) -> RuleResult<Theorem> {
    find_boolean_definition(article.exports.values().map(|export| &export.theorem), name)
}

pub(super) fn find_boolean_definition<'a>(
    theorems: impl IntoIterator<Item = &'a Theorem>,
    name: &str,
) -> RuleResult<Theorem> {
    let name = Name::new(vec!["Data".into(), "Bool".into()], name);
    theorems
        .into_iter()
        .find(|theorem| {
            theorem.hypotheses().is_empty()
                && theorem.axioms().is_empty()
                && equation(theorem).is_ok_and(|(left, right)| {
                    matches!(left.kind(), TermKind::Constant(constant, _)
                        if constant.name() == &name
                            && matches!(constant.provenance(),
                                ConstantProvenance::Definition(body) if body == right))
                })
        })
        .cloned()
        .ok_or_else(|| format!("missing {name} definition").into())
}

fn expand_binary(definition: &Theorem, left: Term, right: Term) -> RuleResult<Theorem> {
    list_app_beta_rhs_rule(definition, [left, right])
}

fn beta2(function: Term, left: Term, right: Term) -> RuleResult<Theorem> {
    let first = Theorem::beta_conv(Term::apply(function, left)?)?;
    let (_, reduced) = equation(&first)?;
    let second = Theorem::beta_conv(Term::apply(reduced.clone(), right.clone())?)?;
    Ok(rule::trans(&rule::rator(&first, right)?, &second)?)
}

/// The imported Boolean constants used by the first case fragment.
pub fn boolean(core: &CoreTheory, value: bool) -> RuleResult<Term> {
    if value {
        Ok(core.truth().conclusion().clone())
    } else {
        Ok(equation(core.falsity_definition())?.0.clone())
    }
}

pub fn conjunction(core: &CoreTheory) -> RuleResult<&Term> {
    Ok(equation(core.conjunction_definition())?.0)
}
