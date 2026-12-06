//! Proof-producing decisions for the closed Boolean guard fragment.

use super::{equality, CaseResult};
use crate::ml::hol::{
    hol_0::{alpha_link_conv, boolean, conjunction, mk_bin_rule, CoreTheory},
    rule,
    term::Term,
    theorem::Theorem,
};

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
    let premises = mk_bin_rule(operator.clone(), &left, &right)?;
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
