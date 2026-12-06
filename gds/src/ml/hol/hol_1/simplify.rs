//! Bounded contextual simplification over the typed rewrite index.

use super::{
    conversion::{
        align_conversion, convert_children, imp_conv, implication_operands, rewrite_right,
    },
    rewrite::{
        accepts_repeated_rewrite, is_permutative, rewrite_left, try_rewr_conv, RewriteIndex,
    },
    ConvResult, OptionalConvResult,
};
use crate::ml::hol::{
    hol_0::{app_beta_rhs_rule, CoreTheory},
    rule,
    term::{Term, TermKind},
    theorem::Theorem,
};
use std::error::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SimpLimits {
    pub condition_depth: usize,
    pub steps: usize,
}

/// Structured observations from one simplification.
pub enum SimpTrace<'a> {
    EnterConsequent { antecedent: &'a Term },
    LeaveConsequent,
    ConditionAttempt { condition: &'a Term },
    ConditionProved { theorem: &'a Theorem },
    ConditionUnproved { condition: &'a Term },
    Rewritten { equality: &'a Theorem },
}

impl RewriteIndex<'_> {
    /// Simplify bottom-up, revisiting terms introduced by a rewrite.
    /// Conditions use truth, supplied facts, and recursive simplification.
    /// All attempts share the rewrite budget.
    pub fn simplify(
        &self,
        term: &Term,
        facts: &[Theorem],
        condition_depth: usize,
        steps: usize,
    ) -> ConvResult {
        self.simplify_observed(
            term,
            facts,
            SimpLimits {
                condition_depth,
                steps,
            },
            |_| {},
        )
    }

    pub fn simplify_observed(
        &self,
        term: &Term,
        facts: &[Theorem],
        limits: SimpLimits,
        mut trace: impl FnMut(SimpTrace<'_>),
    ) -> ConvResult {
        let mut context = Vec::new();
        for fact in facts {
            extend_facts(self.core, &mut context, fact.clone())?;
        }
        let mut steps = limits.steps;
        self.simplify_with_budget(
            term,
            &context,
            limits.condition_depth,
            &mut steps,
            &mut trace,
        )
    }

    fn simplify_with_budget(
        &self,
        term: &Term,
        facts: &[Theorem],
        condition_depth: usize,
        steps: &mut usize,
        trace: &mut impl FnMut(SimpTrace<'_>),
    ) -> ConvResult {
        match self.simplify_term(term, facts, condition_depth, steps, trace)? {
            Some(proof) => Ok(proof),
            None => Ok(Theorem::refl(term.clone())?),
        }
    }

    fn simplify_term(
        &self,
        term: &Term,
        facts: &[Theorem],
        condition_depth: usize,
        steps: &mut usize,
        trace: &mut impl FnMut(SimpTrace<'_>),
    ) -> OptionalConvResult {
        let mut proof = None;
        loop {
            let current = match &proof {
                Some(proof) => rewrite_right(proof)?,
                None => term,
            };
            if let Some(children) =
                self.simplify_children(current, facts, condition_depth, steps, trace)?
            {
                compose_reduction(&mut proof, &children)?;
            }
            let current = match &proof {
                Some(proof) => rewrite_right(proof)?,
                None => term,
            };
            let indexed = self.rewrite_where(
                current,
                |condition| {
                    trace(SimpTrace::ConditionAttempt { condition });
                    let proof =
                        self.solve_condition(condition, facts, condition_depth, steps, trace)?;
                    match &proof {
                        Some(theorem) => trace(SimpTrace::ConditionProved { theorem }),
                        None => trace(SimpTrace::ConditionUnproved { condition }),
                    }
                    Ok(proof)
                },
                true,
            )?;
            let step = match indexed {
                Some(step) => Some(step),
                None => self.rewrite_from_facts(current, facts)?,
            };
            let Some(step) = step else {
                return Ok(proof);
            };
            *steps = steps
                .checked_sub(1)
                .ok_or("rewrite step budget exhausted")?;
            let step = align_conversion(step, current)?;
            compose_reduction(&mut proof, &step)?;
            trace(SimpTrace::Rewritten { equality: &step });
        }
    }

    fn simplify_children(
        &self,
        term: &Term,
        facts: &[Theorem],
        condition_depth: usize,
        steps: &mut usize,
        trace: &mut impl FnMut(SimpTrace<'_>),
    ) -> OptionalConvResult {
        if let Some((antecedent, consequent)) = implication_operands(self.core, term) {
            let left = self.simplify_term(antecedent, facts, condition_depth, steps, trace)?;
            let rewritten = match &left {
                Some(proof) => rewrite_right(proof)?,
                None => antecedent,
            };
            let mut local_facts = facts.to_vec();
            extend_facts(
                self.core,
                &mut local_facts,
                Theorem::assume(rewritten.clone())?,
            )?;
            trace(SimpTrace::EnterConsequent {
                antecedent: rewritten,
            });
            let right = self.simplify_term(consequent, &local_facts, condition_depth, steps, trace);
            trace(SimpTrace::LeaveConsequent);
            let right = right?;
            if left.is_some() || right.is_some() {
                Ok(Some(imp_conv(
                    self.core,
                    |term| left.map_or_else(|| Ok(Theorem::refl(term.clone())?), Ok),
                    |_, term| right.map_or_else(|| Ok(Theorem::refl(term.clone())?), Ok),
                    term,
                )?))
            } else {
                Ok(None)
            }
        } else {
            convert_children(term, |child| {
                self.simplify_term(child, facts, condition_depth, steps, trace)
            })
        }
    }

    fn solve_condition(
        &self,
        condition: &Term,
        facts: &[Theorem],
        condition_depth: usize,
        steps: &mut usize,
        trace: &mut impl FnMut(SimpTrace<'_>),
    ) -> OptionalConvResult {
        let Some(remaining) = condition_depth.checked_sub(1) else {
            return Ok(None);
        };
        let find_fact = |term: &Term| {
            std::iter::once(self.core.truth())
                .chain(facts)
                .find(|fact| fact.conclusion().alpha_eq(term))
        };
        if let Some(fact) = find_fact(condition) {
            return Ok(Some(fact.clone()));
        }
        let reduction = self.simplify_with_budget(condition, facts, remaining, steps, trace)?;
        let Some(fact) = find_fact(rewrite_right(&reduction)?) else {
            return Ok(None);
        };
        Ok(Some(Theorem::eq_mp(&rule::sym(&reduction)?, fact)?))
    }

    fn rewrite_from_facts(&self, target: &Term, facts: &[Theorem]) -> OptionalConvResult {
        let truth = self.core.truth();
        for fact in facts {
            if let Some(proof) = rewrite_negated_fact(self.core, fact, target)? {
                return Ok(Some(proof));
            }
            let (bound, body) = self.core.universal_rules().strip_forall(fact.conclusion());
            if body.as_equality().is_some() {
                if let Some(proof) = try_rewr_conv(self.core.universal_rules(), fact, target)? {
                    if accepts_repeated_rewrite(
                        proof.conclusion(),
                        is_permutative(fact, &bound, body),
                    )? {
                        return Ok(Some(proof));
                    }
                }
            }
            if fact.conclusion().alpha_eq(target) && !truth.conclusion().alpha_eq(target) {
                let equality = Theorem::deduct_antisym(fact, truth)?;
                return Ok(Some(align_conversion(equality, target)?));
            }
        }
        Ok(None)
    }
}

fn compose_reduction(
    proof: &mut Option<Theorem>,
    next: &Theorem,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    *proof = Some(match proof {
        Some(previous) => rule::trans(previous, next)?,
        None => next.clone(),
    });
    Ok(())
}

fn rewrite_negated_fact(core: &CoreTheory, fact: &Theorem, target: &Term) -> OptionalConvResult {
    let TermKind::Application(operator, proposition) = fact.conclusion().kind() else {
        return Ok(None);
    };
    let negation = core.negation_definition();
    if operator != rewrite_left(negation.conclusion())? {
        return Ok(None);
    }
    let falsity = core.falsity_definition();
    let false_term = rewrite_left(falsity.conclusion())?;
    if target.alpha_eq(false_term) {
        return Ok(None);
    }
    let premise = if proposition.alpha_eq(target) {
        Theorem::assume(target.clone())?
    } else if let Some((left, right)) = target.as_equality() {
        if !Term::equality(right.clone(), left.clone())?.alpha_eq(proposition) {
            return Ok(None);
        }
        rule::sym(&Theorem::assume(target.clone())?)?
    } else {
        return Ok(None);
    };
    let expanded = app_beta_rhs_rule(negation, proposition.clone())?;
    let implication = Theorem::eq_mp(&expanded, fact)?;
    let false_proof = core.implication_rules().mp(&implication, &premise)?;
    let all = Theorem::eq_mp(falsity, &Theorem::assume(false_term.clone())?)?;
    let target_proof = core.universal_rules().spec(target.clone(), &all)?;
    let mut equality = Theorem::deduct_antisym(&target_proof, &false_proof)?;
    for hypothesis in fact.hypotheses() {
        if !equality
            .hypotheses()
            .iter()
            .any(|existing| existing.alpha_eq(hypothesis))
        {
            equality = core
                .implication_rules()
                .add_asm(hypothesis.clone(), &equality)?;
        }
    }
    Ok(Some(align_conversion(equality, target)?))
}

pub(in crate::ml::hol) fn extend_facts(
    core: &CoreTheory,
    facts: &mut Vec<Theorem>,
    fact: Theorem,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let (conjunction, _) = core
        .conjunction_definition()
        .conclusion()
        .as_equality()
        .ok_or("expected a conjunction definition")?;
    let rules = core.conjunction_rules();
    let mut pending = vec![fact];
    while let Some(fact) = pending.pop() {
        if let Some((operator, _, _)) = fact.conclusion().as_binary_application() {
            if operator == conjunction {
                pending.push(rules.conjunct2(&fact)?);
                pending.push(rules.conjunct1(&fact)?);
            }
        }
        facts.push(fact);
    }
    Ok(())
}
