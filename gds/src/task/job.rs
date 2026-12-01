//! Job identity and evidence-bearing execution receipts.

use serde::{Deserialize, Serialize};

use crate::task::ledger::TaskCallRecord;
use crate::task::ledger::TaskLedger;
use crate::task::progress::JobId;
use crate::task::spec::TaskSpec;

#[derive(Debug, Clone)]
pub struct TaskJob<Program> {
    job_id: JobId,
    owner: String,
    spec: TaskSpec,
    program: Program,
}

impl<Program> TaskJob<Program> {
    pub fn new(owner: impl Into<String>, spec: TaskSpec, program: Program) -> Self {
        Self::with_job_id(JobId::new(), owner, spec, program)
    }

    pub fn with_job_id(
        job_id: JobId,
        owner: impl Into<String>,
        spec: TaskSpec,
        program: Program,
    ) -> Self {
        Self {
            job_id,
            owner: owner.into(),
            spec,
            program,
        }
    }

    pub fn job_id(&self) -> &JobId {
        &self.job_id
    }

    pub fn owner(&self) -> &str {
        &self.owner
    }

    pub fn spec(&self) -> &TaskSpec {
        &self.spec
    }

    pub fn task_name(&self) -> &str {
        self.spec().task_name()
    }

    pub fn program(&self) -> &Program {
        &self.program
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskJobState {
    Accepted,
    Running,
    Succeeded,
    Failed,
    Canceled,
}

impl TaskJobState {
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Succeeded | Self::Failed | Self::Canceled)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Accepted => "accepted",
            Self::Running => "running",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::Canceled => "canceled",
        }
    }
}

/// The terminal record of one job: its state, output or error, and ledger.
#[derive(Debug, Clone)]
pub struct TaskJobReceipt<Output> {
    job_id: JobId,
    owner: String,
    spec: TaskSpec,
    state: TaskJobState,
    output: Option<Output>,
    error: Option<String>,
    ledger: TaskLedger,
}

impl<Output> TaskJobReceipt<Output> {
    pub(crate) fn new(
        job_id: JobId,
        owner: String,
        spec: TaskSpec,
        state: TaskJobState,
        output: Option<Output>,
        error: Option<String>,
        ledger: TaskLedger,
    ) -> Self {
        Self {
            job_id,
            owner,
            spec,
            state,
            output,
            error,
            ledger,
        }
    }

    pub fn job_id(&self) -> &JobId {
        &self.job_id
    }

    pub fn owner(&self) -> &str {
        &self.owner
    }

    pub fn spec(&self) -> &TaskSpec {
        &self.spec
    }

    pub fn task_name(&self) -> &str {
        self.spec().task_name()
    }

    pub fn state(&self) -> TaskJobState {
        self.state
    }

    pub fn output(&self) -> Option<&Output> {
        self.output.as_ref()
    }

    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    pub fn ledger(&self) -> &TaskLedger {
        &self.ledger
    }

    /// The outcome of every call the evaluator reported, including failed,
    /// skipped and canceled calls.
    pub fn calls(&self) -> Vec<TaskCallRecord> {
        self.ledger.calls()
    }

    /// The ledger rendered at the job's monitoring level.
    pub fn trace(&self) -> Vec<String> {
        self.ledger.render(self.spec.monitoring_level())
    }
}
