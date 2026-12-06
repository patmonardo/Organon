//! Coverage derived from the witness provided by case lowering.

use super::CaseTheory;
use crate::ml::hol::{
    hol_0::list_app_beta_rhs_rule,
    hol_2::{equality, CaseResult},
    name::Name,
    rule,
    term::{Term, TermKind, Variable},
    term_subst::TermSubst,
    theorem::Theorem,
    type_subst::TypeSubst,
    types::Type,
};

impl CaseTheory<'_> {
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
            Term::equality(source.clone(), self.option.some(Term::variable(result))?)?,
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
}
