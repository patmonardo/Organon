//! Structured observations independent of any renderer.

use std::error::Error;

use crate::ml::hol::{
    hol_1::simplify::{SimpLimits, SimpTrace},
    sequent::Sequent,
    term::Term,
    theorem::Theorem,
};

use super::ProofStep;

/// Receives observations synchronously. Callers can inspect the borrowed
/// values or copy the fields they need for a longer-lived record.
pub trait Feedback {
    fn emit(&mut self, event: FeedbackEvent<'_>);
}

impl<F> Feedback for F
where
    F: for<'a> FnMut(FeedbackEvent<'a>),
{
    fn emit(&mut self, event: FeedbackEvent<'_>) {
        self(event);
    }
}

pub enum FeedbackEvent<'a> {
    Proof(ProofEvent<'a>),
    Compute {
        scope: ComputeScope<'a>,
        event: ComputeEvent<'a>,
    },
    Simplify {
        scope: OperationScope<'a>,
        event: SimpEvent<'a>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProofOperation<'a> {
    Refine { tactic: &'a str, position: usize },
    Convert { tactic: &'a str, position: usize },
    Close { tactic: &'a str, position: usize },
    Finish,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HistoryDirection {
    Undo,
    Redo,
}

pub enum ProofEvent<'a> {
    Started {
        goal: &'a Sequent,
    },
    Applied {
        step: &'a ProofStep<'a>,
        open_goals: &'a [&'a Sequent],
    },
    History {
        direction: HistoryDirection,
        moved: bool,
        active_steps: usize,
        open_goals: &'a [&'a Sequent],
    },
    Finished {
        theorem: &'a Theorem,
    },
    Failed {
        operation: ProofOperation<'a>,
        error: &'a (dyn Error + Send + Sync + 'static),
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperationScope<'a> {
    Standalone,
    TheoremConclusion,
    ProofGoal { tactic: &'a str, position: usize },
}

pub type ComputeScope<'a> = OperationScope<'a>;

pub enum SimpEvent<'a> {
    Started {
        input: &'a Term,
        limits: SimpLimits,
    },
    Trace(SimpTrace<'a>),
    Finished {
        equality: &'a Theorem,
    },
    Failed {
        input: &'a Term,
        error: &'a (dyn Error + Send + Sync + 'static),
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reduction {
    Beta,
    Equation,
}

pub enum ComputeEvent<'a> {
    Started {
        input: &'a Term,
        step_budget: usize,
    },
    /// A reduction accepted within the budget. A later step can still fail.
    Reduced {
        kind: Reduction,
        equality: &'a Theorem,
    },
    Finished {
        equality: &'a Theorem,
    },
    Failed {
        input: &'a Term,
        error: &'a (dyn Error + Send + Sync + 'static),
    },
}
