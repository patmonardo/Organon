//! Execution-instrument inversion for Task-owned lifecycle control.
//!
//! The daemon hands an evaluator a context; the evaluator does the work and
//! reports what it did through `observe`. The context keeps those reports as
//! the job's ledger, which the daemon returns in the receipt.

use std::cell::RefCell;
use std::time::Instant;

use crate::task::concurrency::TerminationFlag;
use crate::task::ledger::TaskLedger;
use crate::task::ledger::TaskObservation;
use crate::task::progress::JobId;
use crate::task::spec::TaskMonitoringLevel;
use crate::task::spec::TaskSpec;

pub struct TaskExecutionContext<'a> {
    job_id: &'a JobId,
    owner: &'a str,
    spec: &'a TaskSpec,
    termination: TerminationFlag,
    started: Instant,
    stage: RefCell<Option<String>>,
    ledger: RefCell<TaskLedger>,
}

impl<'a> TaskExecutionContext<'a> {
    pub(crate) fn new(
        job_id: &'a JobId,
        owner: &'a str,
        spec: &'a TaskSpec,
        termination: TerminationFlag,
    ) -> Self {
        Self {
            job_id,
            owner,
            spec,
            termination,
            started: Instant::now(),
            stage: RefCell::new(None),
            ledger: RefCell::new(TaskLedger::default()),
        }
    }

    pub fn job_id(&self) -> &JobId {
        self.job_id
    }

    pub fn owner(&self) -> &str {
        self.owner
    }

    pub fn spec(&self) -> &TaskSpec {
        self.spec
    }

    pub fn is_running(&self) -> bool {
        self.termination.running()
    }

    pub fn termination_flag(&self) -> &TerminationFlag {
        &self.termination
    }

    /// The stage most recently begun and not yet ended.
    pub fn stage(&self) -> Option<String> {
        self.stage.borrow().clone()
    }

    /// Record a fact about this job.
    ///
    /// `StageBegun` opens a stage and `StageEnded` closes it; observations in
    /// between are recorded under that stage.
    pub fn observe(&self, observation: TaskObservation) {
        let at = self.started.elapsed();
        match &observation {
            TaskObservation::StageBegun { stage } => {
                *self.stage.borrow_mut() = Some(stage.clone());
                self.ledger
                    .borrow_mut()
                    .record(at, Some(stage.clone()), observation);
            }
            TaskObservation::StageEnded { .. } => {
                let stage = self.stage.borrow_mut().take();
                self.ledger.borrow_mut().record(at, stage, observation);
            }
            _ => {
                let stage = self.stage();
                self.ledger.borrow_mut().record(at, stage, observation);
            }
        }
    }

    pub fn note(&self, level: TaskMonitoringLevel, message: impl Into<String>) {
        self.observe(TaskObservation::Note {
            level,
            message: message.into(),
        });
    }

    pub(crate) fn into_ledger(self) -> TaskLedger {
        self.ledger.into_inner()
    }
}

pub trait TaskEvaluator<Program> {
    type Output;
    type Error: std::fmt::Display;

    fn error_classification(&self, _error: &Self::Error) -> &'static str {
        "evaluation"
    }

    fn evaluate(
        &self,
        program: &Program,
        context: &TaskExecutionContext<'_>,
    ) -> Result<Self::Output, Self::Error>;
}
