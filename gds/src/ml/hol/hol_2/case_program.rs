//! Checked ordered clauses, first-match evaluation, and selection proofs.

use super::{Binding, CaseResult, Pattern};
use crate::ml::hol::{
    hol_0::{boolean, list_app_beta_rhs_rule, CoreTheory, PairRules},
    hol_1::conditional::ConditionalRules,
    rule,
    term::Term,
    theorem::Theorem,
    types::Type,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
pub struct Clause {
    pub pattern: Pattern,
    pub guard: Option<Term>,
    pub body: Term,
}

#[derive(Debug)]
pub enum ClauseOutcome {
    PatternMiss,
    GuardFalse {
        bindings: Vec<Binding>,
        proof: Theorem,
    },
    Selected {
        bindings: Vec<Binding>,
        guard: Option<Theorem>,
        body: Theorem,
    },
}

#[derive(Debug)]
pub struct CaseEvaluation {
    /// Outcomes in source order, ending at the selected clause when one applies.
    pub outcomes: Vec<ClauseOutcome>,
}

impl CaseEvaluation {
    /// Return the zero-based clause index and its instantiated body.
    pub fn selected(&self) -> Option<(usize, &Term)> {
        let ClauseOutcome::Selected { body, .. } = self.outcomes.last()? else {
            return None;
        };
        Some((self.outcomes.len() - 1, body.conclusion().as_equality()?.1))
    }
}

/// A checked ordered case expression over constructor values.
pub struct CaseProgram<'a> {
    pairs: &'a PairRules,
    pub(in crate::ml::hol) input: Type,
    pub(in crate::ml::hol) result: Type,
    clauses: Vec<Clause>,
}

impl<'a> CaseProgram<'a> {
    pub fn new(
        pairs: &'a PairRules,
        input: Type,
        result: Type,
        clauses: Vec<Clause>,
    ) -> CaseResult<Self> {
        for clause in &clauses {
            let mut variables = BTreeSet::new();
            if clause.pattern.check(pairs, &mut variables)? != input {
                return Err("pattern type differs from case input type".into());
            }
            if clause.guard.as_ref().is_some_and(|guard| !guard.is_bool()) {
                return Err("case guard must have Boolean type".into());
            }
            if clause.body.ty() != &result {
                return Err("clause body type differs from case result type".into());
            }
            for expression in clause.guard.iter().chain([&clause.body]) {
                if !expression.free_variables().is_subset(&variables) {
                    return Err("case expression uses a variable outside its pattern".into());
                }
            }
        }
        Ok(Self {
            pairs,
            input,
            result,
            clauses,
        })
    }

    pub fn clauses(&self) -> &[Clause] {
        &self.clauses
    }

    /// Select the first matching clause whose guard is proved equal to truth.
    /// The guard conversion must prove a closed equality to truth or falsity.
    pub fn evaluate(
        &self,
        core: &CoreTheory,
        input: &Term,
        mut decide: impl FnMut(&Term) -> CaseResult<Theorem>,
    ) -> CaseResult<CaseEvaluation> {
        if input.ty() != &self.input || !input.free_variables().is_empty() {
            return Err("expected a closed case input of the declared type".into());
        }
        let truth = boolean(core, true)?;
        let falsity = boolean(core, false)?;
        let mut outcomes = Vec::new();
        for clause in &self.clauses {
            let mut bindings = Vec::new();
            if !clause.pattern.bind(self.pairs, input, &mut bindings) {
                outcomes.push(ClauseOutcome::PatternMiss);
                continue;
            }
            let guard = if let Some(guard) = &clause.guard {
                let instantiation = instantiate(guard, &bindings)?;
                let (_, guard) = equality(&instantiation)?;
                let decision = decide(guard)?;
                let (source, value) = equality(&decision)?;
                if !decision.hypotheses().is_empty() || !source.alpha_eq(guard) {
                    return Err("guard decision must prove an equality for the instantiated guard without hypotheses".into());
                }
                let passes = if value == &truth {
                    true
                } else if value == &falsity {
                    false
                } else {
                    return Err("guard decision must conclude truth or falsity".into());
                };
                let proof = rule::trans(&instantiation, &decision)?;
                if !passes {
                    outcomes.push(ClauseOutcome::GuardFalse { bindings, proof });
                    continue;
                }
                Some(proof)
            } else {
                None
            };
            let body = instantiate(&clause.body, &bindings)?;
            outcomes.push(ClauseOutcome::Selected {
                bindings,
                guard,
                body,
            });
            break;
        }
        Ok(CaseEvaluation { outcomes })
    }

    /// Prove the result of a closed case with a matching unconditional fallback.
    /// Structural matches determine the residual conditional expression.
    pub fn prove_selection(
        &self,
        core: &CoreTheory,
        conditionals: &ConditionalRules,
        input: &Term,
        decide: impl FnMut(&Term) -> CaseResult<Theorem>,
    ) -> CaseResult<Theorem> {
        let evaluation = self.evaluate(core, input, decide)?;
        let Some((selected, ClauseOutcome::Selected { guard, body, .. })) =
            evaluation.outcomes.iter().enumerate().next_back()
        else {
            return Err("expected a selected case clause".into());
        };

        let mut guarded = Vec::new();
        let mut fallback = None;
        for (index, clause) in self.clauses.iter().enumerate() {
            let mut bindings = Vec::new();
            if !clause.pattern.bind(self.pairs, input, &mut bindings) {
                continue;
            }
            let body = equality(&instantiate(&clause.body, &bindings)?)?.0.clone();
            if let Some(guard) = &clause.guard {
                let guard = equality(&instantiate(guard, &bindings)?)?.0.clone();
                guarded.push((index, guard, body));
            } else {
                fallback = Some(body);
                break;
            }
        }
        let mut tail = fallback.ok_or("expected a matching unconditional fallback")?;
        let mut conditionals_by_clause = BTreeMap::new();
        for (index, guard, body) in guarded.into_iter().rev() {
            let term = conditionals.term(guard, body, tail)?;
            conditionals_by_clause.insert(index, term.clone());
            tail = term;
        }

        let mut proof = body.clone();
        if let Some(guard) = guard {
            proof = rule::trans(
                &conditionals.reduce(
                    core,
                    conditionals_by_clause
                        .get(&selected)
                        .ok_or("missing selected conditional")?,
                    guard,
                )?,
                &proof,
            )?;
        }
        for (index, outcome) in evaluation.outcomes[..selected].iter().enumerate().rev() {
            if let ClauseOutcome::GuardFalse { proof: guard, .. } = outcome {
                proof = rule::trans(
                    &conditionals.reduce(
                        core,
                        conditionals_by_clause
                            .get(&index)
                            .ok_or("missing skipped conditional")?,
                        guard,
                    )?,
                    &proof,
                )?;
            }
        }
        Ok(proof)
    }
}

pub(in crate::ml::hol) fn instantiate(term: &Term, bindings: &[Binding]) -> CaseResult<Theorem> {
    let abstraction = Term::abstract_many(
        bindings.iter().map(|(variable, _)| variable.clone()),
        term.clone(),
    );
    list_app_beta_rhs_rule(
        &Theorem::refl(abstraction)?,
        bindings.iter().map(|(_, value)| value.clone()),
    )
}

pub(in crate::ml::hol) fn equality(proof: &Theorem) -> CaseResult<(&Term, &Term)> {
    proof
        .conclusion()
        .as_equality()
        .ok_or_else(|| "expected an equality theorem".into())
}
