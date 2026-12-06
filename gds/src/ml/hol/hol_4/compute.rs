//! Explicit computation equations for proof-producing term reduction.

use crate::ml::hol::{
    hol_0::CoreTheory,
    hol_1::{convert_children, depth_conv_observed, RewriteIndex},
    hol_2::{equality, CaseResult},
    rule,
    term::{Constant, Term, TermKind},
    theorem::Theorem,
};

use super::feedback::Reduction;

enum OptionApplication<'t> {
    Partial,
    Saturated { branches: &'t Term, input: &'t Term },
}

/// A caller-supplied set of unconditional equations, in rewrite order.
pub struct ComputationSet<'a> {
    rewrites: RewriteIndex<'a>,
    option_cases: Option<&'a [Constant]>,
}

impl<'a> ComputationSet<'a> {
    pub fn new(core: &'a CoreTheory, equations: &'a [Theorem]) -> CaseResult<Self> {
        for theorem in equations {
            check_equation(core, theorem)?;
        }
        Ok(Self {
            rewrites: RewriteIndex::new(core, equations)?,
            option_cases: None,
        })
    }

    pub(super) fn with_option_cases(mut self, option_cases: &'a [Constant]) -> Self {
        self.option_cases = Some(option_cases);
        self
    }

    /// Apply beta and the registered equations within a shared step budget.
    /// Returns an equality even when the input admits no reduction.
    pub fn eval_conv(&self, term: &Term, steps: usize) -> CaseResult<Theorem> {
        self.eval_observed(term, steps, |_, _| {})
    }

    pub(super) fn eval_observed(
        &self,
        term: &Term,
        mut steps: usize,
        mut reduced: impl FnMut(Reduction, &Theorem),
    ) -> CaseResult<Theorem> {
        if self.option_cases.is_some() {
            return match self.eval_selective(term, &mut steps, &mut reduced)? {
                Some(theorem) => Ok(theorem),
                None => Ok(Theorem::refl(term.clone())?),
            };
        }
        depth_conv_observed(
            |term| self.reduce_root(term),
            term,
            steps,
            |theorem| {
                let (left, _) = theorem
                    .conclusion()
                    .as_equality()
                    .expect("a reduction establishes an equality");
                let kind = if is_beta_redex(left) {
                    Reduction::Beta
                } else {
                    Reduction::Equation
                };
                reduced(kind, theorem);
            },
        )
    }

    fn reduce_root(&self, term: &Term) -> CaseResult<Option<Theorem>> {
        if is_beta_redex(term) {
            return Ok(Some(Theorem::beta_conv(term.clone())?));
        }
        let Some(proof) = self.rewrites.rewrite(term, |_| Ok(None))? else {
            return Ok(None);
        };
        Ok((!term.alpha_eq(equality(&proof)?.1)).then_some(proof))
    }

    /// A registered option case first evaluates its scrutinee. The case
    /// equation then exposes the chosen branch as an ordinary term.
    fn eval_selective(
        &self,
        term: &Term,
        steps: &mut usize,
        reduced: &mut impl FnMut(Reduction, &Theorem),
    ) -> CaseResult<Option<Theorem>> {
        let mut proof = None;
        loop {
            let current = match &proof {
                Some(proof) => equality(proof)?.1,
                None => term,
            };
            let children = match self.option_application(current) {
                Some(OptionApplication::Saturated { branches, input }) => self
                    .eval_selective(input, steps, reduced)?
                    .map(|proof| rule::rand(branches.clone(), &proof))
                    .transpose()?,
                Some(OptionApplication::Partial) => None,
                None => {
                    convert_children(current, |child| self.eval_selective(child, steps, reduced))?
                }
            };
            if let Some(children) = children {
                append_reduction(&mut proof, &children)?;
            }
            let current = match &proof {
                Some(proof) => equality(proof)?.1,
                None => term,
            };
            let Some(step) = self.reduce_root(current)? else {
                return Ok(proof);
            };
            *steps = steps
                .checked_sub(1)
                .ok_or("rewrite step budget exhausted")?;
            let kind = if is_beta_redex(current) {
                Reduction::Beta
            } else {
                Reduction::Equation
            };
            append_reduction(&mut proof, &step)?;
            reduced(kind, &step);
        }
    }

    fn option_application<'t>(&self, term: &'t Term) -> Option<OptionApplication<'t>> {
        let TermKind::Application(branches, input) = term.kind() else {
            return None;
        };
        let (operator, args) = term.strip_applications();
        let TermKind::Constant(operator, _) = operator.kind() else {
            return None;
        };
        if !self.option_cases.unwrap_or_default().contains(operator) {
            return None;
        }
        match args.len() {
            1 | 2 => Some(OptionApplication::Partial),
            3 => Some(OptionApplication::Saturated { branches, input }),
            _ => None,
        }
    }
}

fn append_reduction(proof: &mut Option<Theorem>, next: &Theorem) -> CaseResult<()> {
    *proof = Some(match proof {
        Some(previous) => rule::trans(previous, next)?,
        None => next.clone(),
    });
    Ok(())
}

pub(super) fn check_equation(core: &CoreTheory, theorem: &Theorem) -> CaseResult<()> {
    let (_, conclusion) = core.universal_rules().strip_forall(theorem.conclusion());
    if !theorem.hypotheses().is_empty() || conclusion.as_equality().is_none() {
        return Err("computation rules must be unconditional equations".into());
    }
    Ok(())
}

fn is_beta_redex(term: &Term) -> bool {
    matches!(term.kind(), TermKind::Application(operator, _)
        if matches!(operator.kind(), TermKind::Abstraction(..)))
}
