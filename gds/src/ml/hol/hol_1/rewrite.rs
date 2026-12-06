//! Typed equation matching and ordered rewrite indexing.

use super::{
    conversion::align_conversion,
    theorem_match::{specialize_for_match, try_instantiate_part},
    ConvResult, OptionalConvResult,
};
use crate::ml::hol::{
    hol_0::{CoreTheory, UniversalRules},
    term::{Constant, Term, TermKind, Variable},
    term_match::term_match_with_fixed,
    theorem::Theorem,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
};

/// Specialize and match an equality theorem's left side against the target.
///
/// This is the structural matching slice of HOL Light's REWR_CONV. Free
/// variables shared with hypotheses are fixed and instantiation must preserve
/// the hypotheses. The theorem's left side uses the target's exact spelling.
pub fn rewr_conv(universal: &UniversalRules, theorem: &Theorem, target: &Term) -> ConvResult {
    try_rewr_conv(universal, theorem, target)?
        .ok_or_else(|| "rewrite does not match the term".into())
}

/// Try a rewrite while distinguishing a miss from a malformed rewrite.
pub fn try_rewr_conv(
    universal: &UniversalRules,
    theorem: &Theorem,
    target: &Term,
) -> OptionalConvResult {
    let Some(result) = match_rewrite(universal, theorem, target, |theorem| {
        rewrite_left(theorem.conclusion())
    })?
    else {
        return Ok(None);
    };
    Ok(Some(align_conversion(result, target)?))
}

/// Match a conditional equation and apply it using a proof of its instantiated condition.
pub fn try_conditional_rewr_conv(
    core: &CoreTheory,
    theorem: &Theorem,
    target: &Term,
    prove: impl FnOnce(&Term) -> OptionalConvResult,
) -> OptionalConvResult {
    try_conditional_rewrite_where(core, theorem, target, prove, |_| Ok(true))
}

fn try_conditional_rewrite_where(
    core: &CoreTheory,
    theorem: &Theorem,
    target: &Term,
    prove: impl FnOnce(&Term) -> OptionalConvResult,
    accept: impl FnOnce(&Term) -> Result<bool, Box<dyn Error + Send + Sync>>,
) -> OptionalConvResult {
    let implication = core.implication_rules();
    let Some(matched) = match_rewrite(core.universal_rules(), theorem, target, |theorem| {
        let (_, equality) = implication.implication_sides(theorem)?;
        rewrite_left(equality)
    })?
    else {
        return Ok(None);
    };
    let (condition, equation) = implication.implication_sides(&matched)?;
    if !accept(equation)? {
        return Ok(None);
    }
    let Some(proof) = prove(condition)? else {
        return Ok(None);
    };
    if !proof.conclusion().alpha_eq(condition) {
        return Err("proof does not establish the rewrite condition".into());
    }
    Ok(Some(align_conversion(
        implication.mp(&matched, &proof)?,
        target,
    )?))
}

pub(in crate::ml::hol) fn rewrite_left(
    equation: &Term,
) -> Result<&Term, Box<dyn Error + Send + Sync>> {
    equation
        .as_equality()
        .map(|(left, _)| left)
        .ok_or_else(|| "expected a rewrite equality".into())
}

fn match_rewrite(
    universal: &UniversalRules,
    theorem: &Theorem,
    target: &Term,
    left: impl Fn(&Theorem) -> Result<&Term, Box<dyn Error + Send + Sync>>,
) -> OptionalConvResult {
    let (specialized, _) = specialize_for_match(universal, theorem, [target])?;
    Ok(try_instantiate_part(&specialized, target, left)?.map(|(theorem, _)| theorem))
}

/// Try rewrite theorems in caller order, stopping at the first match.
pub fn first_rewrite(
    universal: &UniversalRules,
    theorems: &[Theorem],
    term: &Term,
) -> OptionalConvResult {
    for theorem in theorems {
        if let Some(proof) = try_rewr_conv(universal, theorem, term)? {
            return Ok(Some(proof));
        }
    }
    Ok(None)
}

/// Try equations and conditional equations in order, skipping unproved conditions.
pub fn first_contextual_rewrite(
    core: &CoreTheory,
    theorems: &[Theorem],
    term: &Term,
    mut prove: impl FnMut(&Term) -> OptionalConvResult,
) -> OptionalConvResult {
    for theorem in theorems {
        let result = try_contextual_rule(core, theorem, term, &mut prove, |_| Ok(true))?;
        if result.is_some() {
            return Ok(result);
        }
    }
    Ok(None)
}

fn try_contextual_rule(
    core: &CoreTheory,
    theorem: &Theorem,
    term: &Term,
    prove: impl FnOnce(&Term) -> OptionalConvResult,
    accept: impl FnOnce(&Term) -> Result<bool, Box<dyn Error + Send + Sync>>,
) -> OptionalConvResult {
    let universal = core.universal_rules();
    let (_, body) = universal.strip_forall(theorem.conclusion());
    if body.as_equality().is_some() {
        if let Some(proof) = try_rewr_conv(universal, theorem, term)? {
            if accept(proof.conclusion())? {
                return Ok(Some(proof));
            }
        }
        Ok(None)
    } else {
        try_conditional_rewrite_where(core, theorem, term, prove, accept)
    }
}

/// Index an ordered collection of rewrite theorems by the constant at
/// the head of each left side. Other patterns remain general candidates.
pub struct RewriteIndex<'a> {
    pub(super) core: &'a CoreTheory,
    theorems: &'a [Theorem],
    constants: BTreeMap<Constant, Vec<usize>>,
    general: Vec<usize>,
    permutative: BTreeSet<usize>,
}

impl<'a> RewriteIndex<'a> {
    pub(in crate::ml::hol) fn core(&self) -> &'a CoreTheory {
        self.core
    }

    #[cfg(test)]
    pub(super) fn candidate_counts(&self) -> (usize, usize) {
        (self.general.len(), self.constants.len())
    }

    pub fn new(
        core: &'a CoreTheory,
        theorems: &'a [Theorem],
    ) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let mut index = Self {
            core,
            theorems,
            constants: BTreeMap::new(),
            general: Vec::new(),
            permutative: BTreeSet::new(),
        };
        let (implication, _) = core
            .implication_definition()
            .conclusion()
            .as_equality()
            .ok_or("expected an implication definition")?;
        for (position, theorem) in theorems.iter().enumerate() {
            let (bound, body) = core.universal_rules().strip_forall(theorem.conclusion());
            let equation = match body.as_binary_application() {
                Some((operator, _, consequent)) if operator == implication => consequent,
                _ => body,
            };
            let left = rewrite_left(equation)?;
            if is_permutative(theorem, &bound, equation) {
                index.permutative.insert(position);
            }
            match head_constant(left) {
                Some(constant) => index
                    .constants
                    .entry(constant.clone())
                    .or_default()
                    .push(position),
                None => index.general.push(position),
            }
        }
        Ok(index)
    }

    /// Try candidates in the original rule order using the usual proof checks.
    pub fn rewrite(
        &self,
        term: &Term,
        prove: impl FnMut(&Term) -> OptionalConvResult,
    ) -> OptionalConvResult {
        self.rewrite_where(term, prove, false)
    }

    pub(super) fn rewrite_where(
        &self,
        term: &Term,
        mut prove: impl FnMut(&Term) -> OptionalConvResult,
        repeating: bool,
    ) -> OptionalConvResult {
        let mut candidates = self.general.clone();
        if let Some(positions) = head_constant(term).and_then(|head| self.constants.get(head)) {
            candidates.extend(positions);
            candidates.sort_unstable();
        }
        for position in candidates {
            let result = try_contextual_rule(
                self.core,
                &self.theorems[position],
                term,
                &mut prove,
                |equation| {
                    if !repeating {
                        return Ok(true);
                    }
                    accepts_repeated_rewrite(equation, self.permutative.contains(&position))
                },
            )?;
            if result.is_some() {
                return Ok(result);
            }
        }
        Ok(None)
    }
}

pub(super) fn is_permutative(theorem: &Theorem, bound: &[&Variable], equation: &Term) -> bool {
    let Some((left, right)) = equation.as_equality() else {
        return false;
    };
    let fixed = theorem
        .hypotheses()
        .iter()
        .flat_map(Term::free_variables)
        .filter(|variable| !bound.contains(&variable))
        .collect();
    term_match_with_fixed(left, right, &fixed).is_ok()
        && term_match_with_fixed(right, left, &fixed).is_ok()
}

pub(super) fn accepts_repeated_rewrite(
    equation: &Term,
    permutative: bool,
) -> Result<bool, Box<dyn Error + Send + Sync>> {
    let (left, right) = equation
        .as_equality()
        .ok_or("expected a rewrite equality")?;
    Ok(if permutative {
        left.alpha_cmp(right).is_gt()
    } else {
        !left.alpha_eq(right)
    })
}

fn head_constant(mut term: &Term) -> Option<&Constant> {
    while let TermKind::Application(function, _) = term.kind() {
        term = function;
    }
    match term.kind() {
        TermKind::Constant(constant, _) => Some(constant),
        _ => None,
    }
}
