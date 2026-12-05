//! HOL Zero-style forward rules derived in the OpenTheory kernel.

use std::error::Error;

use super::{
    name::Name,
    object_read::ReadArticle,
    rule,
    term::{Term, TermKind, Variable},
    theorem::Theorem,
    types::Type,
};

type RuleResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

/// The Boolean definitions needed for HOL Zero's implication rules.
pub struct ImplicationRules {
    truth: Theorem,
    conjunction: Theorem,
    implication: Theorem,
}

impl ImplicationRules {
    /// Select the defining equations from the standard OpenTheory bool-def article.
    pub fn from_bool_def(article: &ReadArticle) -> RuleResult<Self> {
        let truth_definition = boolean_definition(article, "T")?;
        let (_, right) = equation(&truth_definition)?;
        let (identity, _) = equation_term(right)?;
        let truth = Theorem::eq_mp(
            &rule::sym(&truth_definition)?,
            &Theorem::refl(identity.clone())?,
        )?;
        Ok(Self {
            truth,
            conjunction: boolean_definition(article, "/\\")?,
            implication: boolean_definition(article, "==>")?,
        })
    }

    /// Discharge an antecedent, removing it from the hypotheses if present.
    pub fn disch(&self, antecedent: Term, theorem: &Theorem) -> RuleResult<Theorem> {
        let assumed = Theorem::assume(antecedent.clone())?;
        let consequent = theorem.conclusion().clone();
        let conjunction = self.conjoin(&assumed, theorem)?;
        let from_conjunction = self.project(
            &Theorem::assume(conjunction.conclusion().clone())?,
            antecedent.clone(),
            consequent.clone(),
            false,
        )?;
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
        self.project(&conjunction, premise.clone(), consequent.clone(), true)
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

    fn implication_sides<'a>(&self, theorem: &'a Theorem) -> RuleResult<(&'a Term, &'a Term)> {
        let TermKind::Application(function, consequent) = theorem.conclusion().kind() else {
            return Err("expected an implication theorem".into());
        };
        let TermKind::Application(operator, premise) = function.kind() else {
            return Err("expected an implication theorem".into());
        };
        if operator != equation(&self.implication)?.0 {
            return Err("expected an implication theorem".into());
        }
        Ok((premise, consequent))
    }

    fn conjoin(&self, left: &Theorem, right: &Theorem) -> RuleResult<Theorem> {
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
            .collect::<std::collections::BTreeSet<_>>();
        let binder = (0..)
            .map(|index| Variable::new(Name::global(format!("f{index}")), binder.ty.clone()))
            .find(|variable| !used.contains(variable))
            .expect("the input has finitely many free variables");

        let left_eq = Theorem::deduct_antisym(left, &self.truth)?;
        let right_eq = Theorem::deduct_antisym(right, &self.truth)?;
        let applied = rule::rand(Term::variable(binder.clone()), &left_eq)?;
        let equality = Theorem::abs(binder, &Theorem::app(&applied, &right_eq)?)?;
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

    fn project(
        &self,
        conjunction: &Theorem,
        left: Term,
        right: Term,
        take_right: bool,
    ) -> RuleResult<Theorem> {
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
        let operands = reduce(with_operands, left, right)?;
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

fn equation_term(term: &Term) -> RuleResult<(&Term, &Term)> {
    term.as_equality().ok_or_else(|| "expected equality".into())
}

fn equation(theorem: &Theorem) -> RuleResult<(&Term, &Term)> {
    equation_term(theorem.conclusion())
}

fn boolean_definition(article: &ReadArticle, name: &str) -> RuleResult<Theorem> {
    article
        .exports
        .values()
        .map(|export| &export.theorem)
        .find(|theorem| {
            theorem.hypotheses().is_empty()
                && theorem.axioms().is_empty()
                && equation(theorem).is_ok_and(|(left, right)| {
                    matches!(left.kind(), TermKind::Constant(constant, _)
                        if constant.name().namespace() == ["Data", "Bool"]
                            && constant.name().component() == name
                            && matches!(constant.provenance(),
                                super::term::ConstantProvenance::Definition(body) if body == right))
                })
        })
        .cloned()
        .ok_or_else(|| format!("missing Data.Bool.{name} definition").into())
}

fn expand_binary(definition: &Theorem, left: Term, right: Term) -> RuleResult<Theorem> {
    let (_, body) = equation(definition)?;
    let applied = rule::rator(&rule::rator(definition, left.clone())?, right.clone())?;
    Ok(rule::trans(&applied, &beta2(body.clone(), left, right)?)?)
}

fn beta2(function: Term, left: Term, right: Term) -> RuleResult<Theorem> {
    let first = Theorem::beta_conv(Term::apply(function, left)?)?;
    let (_, reduced) = equation(&first)?;
    let second = Theorem::beta_conv(Term::apply(reduced.clone(), right.clone())?)?;
    Ok(rule::trans(&rule::rator(&first, right)?, &second)?)
}
