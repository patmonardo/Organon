//! Shared first-order theorem matching for rewrites and derived rules.

use std::collections::BTreeSet;

use crate::ml::hol::{
    hol_0::{RuleResult, UniversalRules},
    name::Name,
    term::{Term, Variable},
    term_match::term_match_with_fixed,
    term_subst::TermSubst,
    theorem::Theorem,
};

pub(in crate::ml::hol) fn specialize_for_match<'t>(
    universal: &UniversalRules,
    theorem: &'t Theorem,
    avoid: impl IntoIterator<Item = &'t Term>,
) -> RuleResult<(Theorem, Vec<Variable>)> {
    let mut names: BTreeSet<_> = theorem
        .hypotheses()
        .iter()
        .chain([theorem.conclusion()])
        .chain(avoid)
        .flat_map(Term::free_variables)
        .map(|variable| variable.name)
        .collect();
    let mut fresh_names = (0..).map(|index| Name::global(format!("match_{index}")));
    let mut specialized = theorem.clone();
    let mut opened = Vec::new();
    while let Some((binder, _)) = universal.dest_forall(specialized.conclusion()) {
        let name = fresh_names
            .find(|name| names.insert(name.clone()))
            .expect("fresh variable names");
        let variable = Variable::new(name, binder.ty.clone());
        specialized = universal.spec(Term::variable(variable.clone()), &specialized)?;
        opened.push(variable);
    }
    Ok((specialized, opened))
}

/// Instantiate an already specialized theorem while keeping its context fixed.
/// The selector should pick a term free in the conclusion.
pub(in crate::ml::hol) fn try_instantiate_part(
    specialized: &Theorem,
    target: &Term,
    select: impl Fn(&Theorem) -> RuleResult<&Term>,
) -> RuleResult<Option<(Theorem, TermSubst)>> {
    let pattern = select(specialized)?;
    let hypotheses = specialized.hypotheses();
    let fixed = hypotheses.iter().flat_map(Term::free_variables).collect();
    let Ok(substitution) = term_match_with_fixed(pattern, target, &fixed) else {
        return Ok(None);
    };
    let fixed_types: BTreeSet<_> = hypotheses.iter().flat_map(Term::type_variables).collect();
    if substitution
        .type_subst()
        .replacements()
        .keys()
        .any(|name| fixed_types.contains(name))
    {
        return Ok(None);
    }
    let result = specialized.subst(&substitution)?;
    if result.hypotheses() != hypotheses || !select(&result)?.alpha_eq(target) {
        return Ok(None);
    }
    Ok(Some((result, substitution)))
}
