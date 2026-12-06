//! Common management and feedback for proof and computation.

use crate::ml::hol::{
    hol_0::{conv_rule, CoreTheory},
    hol_1::{simplify::SimpLimits, RewriteIndex},
    hol_2::{CaseResult, GoalRefinement},
    sequent::Sequent,
    term::Term,
    theorem::Theorem,
};

use super::{
    ComputationSet, ComputeEvent, ComputeScope, Feedback, FeedbackEvent, HistoryDirection,
    OperationScope, ProofEvent, ProofOperation, ProofSession, SimpEvent,
};

/// Runs operations against caller-owned proof attempts and computation sets.
/// All operations report through the same feedback sink.
pub struct Manager<F> {
    feedback: F,
}

impl<F: Feedback> Manager<F> {
    pub fn new(feedback: F) -> Self {
        Self { feedback }
    }

    pub fn start_proof<'a>(&mut self, goal: Sequent) -> ProofSession<'a> {
        let session = ProofSession::new(goal);
        self.feedback
            .emit(FeedbackEvent::Proof(ProofEvent::Started {
                goal: session.initial_goal(),
            }));
        session
    }

    pub fn refine<'a>(
        &mut self,
        session: &mut ProofSession<'a>,
        position: usize,
        tactic: &str,
        apply: impl FnOnce(&Sequent) -> CaseResult<GoalRefinement<'a>>,
    ) -> CaseResult<()> {
        let result = session.refine(position, tactic, apply);
        self.report_step(session, ProofOperation::Refine { tactic, position }, result)
    }

    pub fn convert(
        &mut self,
        session: &mut ProofSession<'_>,
        core: &CoreTheory,
        position: usize,
        tactic: &str,
        convert: impl FnOnce(&Term) -> CaseResult<Theorem>,
    ) -> CaseResult<()> {
        let result = session.convert(core, position, tactic, convert);
        self.report_step(
            session,
            ProofOperation::Convert { tactic, position },
            result,
        )
    }

    pub fn close(
        &mut self,
        session: &mut ProofSession<'_>,
        position: usize,
        tactic: &str,
        theorem: Theorem,
    ) -> CaseResult<()> {
        let result = session.close(position, tactic, theorem);
        self.report_step(session, ProofOperation::Close { tactic, position }, result)
    }

    pub fn undo(&mut self, session: &mut ProofSession<'_>) -> bool {
        let moved = session.undo();
        self.report_history(session, HistoryDirection::Undo, moved);
        moved
    }

    pub fn redo(&mut self, session: &mut ProofSession<'_>) -> bool {
        let moved = session.redo();
        self.report_history(session, HistoryDirection::Redo, moved);
        moved
    }

    pub fn finish(&mut self, session: &ProofSession<'_>) -> CaseResult<Theorem> {
        let result = session.finish();
        self.feedback.emit(FeedbackEvent::Proof(match &result {
            Ok(theorem) => ProofEvent::Finished { theorem },
            Err(error) => ProofEvent::Failed {
                operation: ProofOperation::Finish,
                error: error.as_ref(),
            },
        }));
        result
    }

    pub fn evaluate(
        &mut self,
        set: &ComputationSet<'_>,
        term: &Term,
        steps: usize,
    ) -> CaseResult<Theorem> {
        self.evaluate_in(ComputeScope::Standalone, set, term, steps)
    }

    pub fn simplify(
        &mut self,
        index: &RewriteIndex<'_>,
        term: &Term,
        facts: &[Theorem],
        limits: SimpLimits,
    ) -> CaseResult<Theorem> {
        self.simplify_in(OperationScope::Standalone, index, term, facts, limits)
    }

    pub fn simplify_rule(
        &mut self,
        index: &RewriteIndex<'_>,
        theorem: &Theorem,
        limits: SimpLimits,
    ) -> CaseResult<Theorem> {
        let facts = assume_all(theorem.hypotheses())?;
        conv_rule(
            |term| {
                self.simplify_in(
                    OperationScope::TheoremConclusion,
                    index,
                    term,
                    &facts,
                    limits,
                )
            },
            theorem,
        )
    }

    pub fn simplify_goal(
        &mut self,
        session: &mut ProofSession<'_>,
        position: usize,
        index: &RewriteIndex<'_>,
        limits: SimpLimits,
    ) -> CaseResult<()> {
        let tactic = "simp";
        let scope = OperationScope::ProofGoal { tactic, position };
        let result = session.convert_goal(index.core(), position, tactic, |goal| {
            let facts = assume_all(goal.hypotheses())?;
            self.simplify_in(scope, index, goal.conclusion(), &facts, limits)
        });
        self.report_step(
            session,
            ProofOperation::Convert { tactic, position },
            result,
        )
    }

    fn simplify_in(
        &mut self,
        scope: OperationScope<'_>,
        index: &RewriteIndex<'_>,
        term: &Term,
        facts: &[Theorem],
        limits: SimpLimits,
    ) -> CaseResult<Theorem> {
        self.feedback.emit(FeedbackEvent::Simplify {
            scope,
            event: SimpEvent::Started {
                input: term,
                limits,
            },
        });
        let result = index.simplify_observed(term, facts, limits, |trace| {
            self.feedback.emit(FeedbackEvent::Simplify {
                scope,
                event: SimpEvent::Trace(trace),
            });
        });
        self.feedback.emit(FeedbackEvent::Simplify {
            scope,
            event: match &result {
                Ok(equality) => SimpEvent::Finished { equality },
                Err(error) => SimpEvent::Failed {
                    input: term,
                    error: error.as_ref(),
                },
            },
        });
        result
    }

    /// Evaluate a theorem's conclusion while preserving its hypotheses.
    pub fn evaluate_rule(
        &mut self,
        set: &ComputationSet<'_>,
        theorem: &Theorem,
        steps: usize,
    ) -> CaseResult<Theorem> {
        conv_rule(
            |term| self.evaluate_in(ComputeScope::TheoremConclusion, set, term, steps),
            theorem,
        )
    }

    /// Evaluate a goal's conclusion and use the equality to refine that goal.
    pub fn compute_goal(
        &mut self,
        session: &mut ProofSession<'_>,
        core: &CoreTheory,
        position: usize,
        tactic: &str,
        set: &ComputationSet<'_>,
        steps: usize,
    ) -> CaseResult<()> {
        let scope = ComputeScope::ProofGoal { tactic, position };
        let result = session.convert(core, position, tactic, |term| {
            self.evaluate_in(scope, set, term, steps)
        });
        self.report_step(
            session,
            ProofOperation::Convert { tactic, position },
            result,
        )
    }

    fn evaluate_in(
        &mut self,
        scope: ComputeScope<'_>,
        set: &ComputationSet<'_>,
        term: &Term,
        steps: usize,
    ) -> CaseResult<Theorem> {
        self.feedback.emit(FeedbackEvent::Compute {
            scope,
            event: ComputeEvent::Started {
                input: term,
                step_budget: steps,
            },
        });
        let result = set.eval_observed(term, steps, |kind, equality| {
            self.feedback.emit(FeedbackEvent::Compute {
                scope,
                event: ComputeEvent::Reduced { kind, equality },
            });
        });
        self.feedback.emit(FeedbackEvent::Compute {
            scope,
            event: match &result {
                Ok(equality) => ComputeEvent::Finished { equality },
                Err(error) => ComputeEvent::Failed {
                    input: term,
                    error: error.as_ref(),
                },
            },
        });
        result
    }

    fn report_step(
        &mut self,
        session: &ProofSession<'_>,
        operation: ProofOperation<'_>,
        result: CaseResult<()>,
    ) -> CaseResult<()> {
        let goals;
        let event = match &result {
            Ok(()) => {
                goals = session.open_goals();
                ProofEvent::Applied {
                    step: session
                        .steps()
                        .last()
                        .expect("successful tactic recorded a step"),
                    open_goals: &goals,
                }
            }
            Err(error) => ProofEvent::Failed {
                operation,
                error: error.as_ref(),
            },
        };
        self.feedback.emit(FeedbackEvent::Proof(event));
        result
    }

    fn report_history(
        &mut self,
        session: &ProofSession<'_>,
        direction: HistoryDirection,
        moved: bool,
    ) {
        self.feedback
            .emit(FeedbackEvent::Proof(ProofEvent::History {
                direction,
                moved,
                active_steps: session.steps().len(),
                open_goals: &session.open_goals(),
            }));
    }
}

fn assume_all(terms: &[Term]) -> CaseResult<Vec<Theorem>> {
    Ok(terms
        .iter()
        .cloned()
        .map(Theorem::assume)
        .collect::<Result<_, _>>()?)
}
