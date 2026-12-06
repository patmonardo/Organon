//! Checked equality conversions, composition, traversal, and congruence.

use super::{ConvResult, OptionalConvResult};
use crate::ml::hol::{
    hol_0::{alpha_link_conv, CoreTheory},
    rule,
    term::{Term, TermKind},
    theorem::Theorem,
};
use std::error::Error;

/// Compose two successful conversions by transitivity, as in THENC.
pub fn then_conv(
    first: impl FnOnce(&Term) -> ConvResult,
    second: impl FnOnce(&Term) -> ConvResult,
    term: &Term,
) -> ConvResult {
    let first = align_conversion(first(term)?, term)?;
    let (_, middle) = first
        .conclusion()
        .as_equality()
        .ok_or("expected an equality")?;
    let second = align_conversion(second(middle)?, middle)?;
    Ok(rule::trans(&first, &second)?)
}

/// Try the root first, descending on a miss. Both application children can
/// contribute a rewrite, as in HOL Light's ONCE_DEPTH_CONV.
pub fn once_depth_conv(convert: impl Fn(&Term) -> OptionalConvResult, term: &Term) -> ConvResult {
    match once_depth(&convert, term)? {
        Some(proof) => Ok(proof),
        None => Ok(Theorem::refl(term.clone())?),
    }
}

fn once_depth(convert: &impl Fn(&Term) -> OptionalConvResult, term: &Term) -> OptionalConvResult {
    if let Some(proof) = convert(term)? {
        return Ok(Some(align_conversion(proof, term)?));
    }
    convert_children(term, |child| once_depth(convert, child))
}

/// Rewrite children first, then repeat at the root of each visited term.
/// The budget counts successful rewrites across the traversal.
pub fn depth_conv(
    convert: impl Fn(&Term) -> OptionalConvResult,
    term: &Term,
    steps: usize,
) -> ConvResult {
    depth_conv_observed(convert, term, steps, |_| {})
}

pub(in crate::ml::hol) fn depth_conv_observed(
    convert: impl Fn(&Term) -> OptionalConvResult,
    term: &Term,
    mut steps: usize,
    mut reduced: impl FnMut(&Theorem),
) -> ConvResult {
    let proof = depth(&mut |term, _| convert(term), term, &mut steps, &mut reduced)?;
    match proof {
        Some(proof) => Ok(proof),
        None => Ok(Theorem::refl(term.clone())?),
    }
}

fn depth(
    convert: &mut impl FnMut(&Term, &mut usize) -> OptionalConvResult,
    term: &Term,
    steps: &mut usize,
    reduced: &mut impl FnMut(&Theorem),
) -> OptionalConvResult {
    let proof = convert_children(term, |child| depth(convert, child, steps, reduced))?;
    repeat_at_root(convert, term, proof, steps, reduced)
}

fn repeat_at_root(
    convert: &mut impl FnMut(&Term, &mut usize) -> OptionalConvResult,
    term: &Term,
    mut proof: Option<Theorem>,
    steps: &mut usize,
    reduced: &mut impl FnMut(&Theorem),
) -> OptionalConvResult {
    loop {
        let current = match &proof {
            Some(theorem) => {
                theorem
                    .conclusion()
                    .as_equality()
                    .ok_or("expected an equality")?
                    .1
            }
            None => term,
        };
        let Some(next) = convert(current, steps)? else {
            return Ok(proof);
        };
        *steps = steps
            .checked_sub(1)
            .ok_or("rewrite step budget exhausted")?;
        let next = align_conversion(next, current)?;
        proof = Some(match proof {
            Some(previous) => {
                let combined = rule::trans(&previous, &next)?;
                reduced(&next);
                combined
            }
            None => {
                reduced(&next);
                next
            }
        });
    }
}

pub(in crate::ml::hol) fn convert_children(
    term: &Term,
    mut convert: impl FnMut(&Term) -> OptionalConvResult,
) -> OptionalConvResult {
    match term.kind() {
        TermKind::Application(function, argument) => {
            let left = convert(function)?;
            let right = convert(argument)?;
            match (left, right) {
                (Some(left), Some(right)) => Ok(Some(Theorem::app(&left, &right)?)),
                (Some(left), None) => Ok(Some(rule::rator(&left, argument.clone())?)),
                (None, Some(right)) => Ok(Some(rule::rand(function.clone(), &right)?)),
                (None, None) => Ok(None),
            }
        }
        TermKind::Abstraction(binder, body) => match convert(body)? {
            Some(proof) => Ok(Some(Theorem::abs(binder.clone(), &proof)?)),
            None => Ok(None),
        },
        _ => Ok(None),
    }
}

/// Apply a conversion to the function in an application.
pub fn rator_conv(convert: impl FnOnce(&Term) -> ConvResult, term: &Term) -> ConvResult {
    let TermKind::Application(function, argument) = term.kind() else {
        return Err("expected an application".into());
    };
    let proof = align_conversion(convert(function)?, function)?;
    Ok(rule::rator(&proof, argument.clone())?)
}

/// Apply a conversion to the argument in an application.
pub fn rand_conv(convert: impl FnOnce(&Term) -> ConvResult, term: &Term) -> ConvResult {
    let TermKind::Application(function, argument) = term.kind() else {
        return Err("expected an application".into());
    };
    let proof = align_conversion(convert(argument)?, argument)?;
    Ok(rule::rand(function.clone(), &proof)?)
}

/// Apply a conversion under a binder using kernel abstraction.
pub fn abs_conv(convert: impl FnOnce(&Term) -> ConvResult, term: &Term) -> ConvResult {
    let TermKind::Abstraction(binder, body) = term.kind() else {
        return Err("expected an abstraction".into());
    };
    let proof = align_conversion(convert(body)?, body)?;
    Ok(Theorem::abs(binder.clone(), &proof)?)
}

/// Rewrite an implication, making the rewritten antecedent available
/// as a local assumption while converting the consequent.
pub fn imp_conv(
    core: &CoreTheory,
    convert_antecedent: impl FnOnce(&Term) -> ConvResult,
    convert_consequent: impl FnOnce(&Theorem, &Term) -> ConvResult,
    term: &Term,
) -> ConvResult {
    let (antecedent, consequent) =
        implication_operands(core, term).ok_or("expected an implication")?;
    let (operator, _) = core
        .implication_definition()
        .conclusion()
        .as_equality()
        .ok_or("expected an implication definition")?;

    let left = align_conversion(convert_antecedent(antecedent)?, antecedent)?;
    let rewritten_antecedent = rewrite_right(&left)?;
    let local = Theorem::assume(rewritten_antecedent.clone())?;
    let right = align_conversion(convert_consequent(&local, consequent)?, consequent)?;
    let rewritten = Term::apply_many(
        operator.clone(),
        [rewritten_antecedent.clone(), rewrite_right(&right)?.clone()],
    )?;
    let rules = core.implication_rules();

    let original_antecedent = Theorem::eq_mp(&rule::sym(&left)?, &local)?;
    let original_consequent = rules.mp(&Theorem::assume(term.clone())?, &original_antecedent)?;
    let forward = rules.disch(
        rewritten_antecedent.clone(),
        &Theorem::eq_mp(&right, &original_consequent)?,
    )?;

    let new_antecedent = Theorem::eq_mp(&left, &Theorem::assume(antecedent.clone())?)?;
    let new_consequent = rules.mp(&Theorem::assume(rewritten)?, &new_antecedent)?;
    let reverse_equality = rule::prove_hyp(&new_antecedent, &rule::sym(&right)?)?;
    let reverse = rules.disch(
        antecedent.clone(),
        &Theorem::eq_mp(&reverse_equality, &new_consequent)?,
    )?;

    let mut result = Theorem::deduct_antisym(&reverse, &forward)?;
    let external = left.hypotheses().iter().chain(
        right
            .hypotheses()
            .iter()
            .filter(|hyp| !hyp.alpha_eq(rewritten_antecedent)),
    );
    for hypothesis in external {
        if !result
            .hypotheses()
            .iter()
            .any(|existing| existing.alpha_eq(hypothesis))
        {
            result = rules.add_asm(hypothesis.clone(), &result)?;
        }
    }
    Ok(result)
}

pub(in crate::ml::hol) fn implication_operands<'a>(
    core: &CoreTheory,
    term: &'a Term,
) -> Option<(&'a Term, &'a Term)> {
    let (operator, antecedent, consequent) = term.as_binary_application()?;
    let (implication, _) = core.implication_definition().conclusion().as_equality()?;
    (operator == implication).then_some((antecedent, consequent))
}

pub(super) fn rewrite_right(proof: &Theorem) -> Result<&Term, Box<dyn Error + Send + Sync>> {
    proof
        .conclusion()
        .as_equality()
        .map(|(_, right)| right)
        .ok_or_else(|| "expected a conversion equality".into())
}

pub(in crate::ml::hol) fn align_conversion(proof: Theorem, term: &Term) -> ConvResult {
    let (left, _) = proof
        .conclusion()
        .as_equality()
        .ok_or("expected a conversion equality")?;
    if left == term {
        return Ok(proof);
    }
    Ok(rule::trans(
        &alpha_link_conv(left.clone(), term.clone())?,
        &proof,
    )?)
}
