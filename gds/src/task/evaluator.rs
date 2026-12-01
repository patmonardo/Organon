//! Execution-instrument inversion for Task-owned lifecycle control.
//!
//! The daemon hands an evaluator a context; the evaluator does the work and
//! reports what it did through `observe`. The context writes those reports to
//! the job's ledger, which the daemon's job table shares while the job runs
//! and returns in the receipt when it ends.

use std::sync::Arc;
use std::time::Instant;

use parking_lot::Mutex;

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
    accepted: Instant,
    stage: Mutex<Option<String>>,
    ledger: Arc<Mutex<TaskLedger>>,
}

impl<'a> TaskExecutionContext<'a> {
    pub(crate) fn new(
        job_id: &'a JobId,
        owner: &'a str,
        spec: &'a TaskSpec,
        termination: TerminationFlag,
        accepted: Instant,
        ledger: Arc<Mutex<TaskLedger>>,
    ) -> Self {
        Self {
            job_id,
            owner,
            spec,
            termination,
            accepted,
            stage: Mutex::new(None),
            ledger,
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
        self.stage.lock().clone()
    }

    /// Record a fact about this job.
    ///
    /// `StageBegun` opens a stage and `StageEnded` closes it; observations in
    /// between are recorded under that stage.
    pub fn observe(&self, observation: TaskObservation) {
        let at = self.accepted.elapsed();
        let stage = match &observation {
            TaskObservation::StageBegun { stage } => {
                *self.stage.lock() = Some(stage.clone());
                Some(stage.clone())
            }
            TaskObservation::StageEnded { .. } => self.stage.lock().take(),
            _ => self.stage(),
        };
        self.ledger.lock().record(at, stage, observation);
    }

    pub fn note(&self, level: TaskMonitoringLevel, message: impl Into<String>) {
        self.observe(TaskObservation::Note {
            level,
            message: message.into(),
        });
    }

    pub(crate) fn into_ledger(self) -> TaskLedger {
        self.ledger.lock().clone()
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
