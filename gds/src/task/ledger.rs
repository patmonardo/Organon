//! What the Task system knows about one job's execution.
//!
//! An evaluator such as the Shell reports what it does as typed observations.
//! The daemon keeps them in order as the job's ledger and returns the ledger
//! in the receipt whatever the job's terminal state. The ledger is the
//! knowledge of an execution; the rendered trace is one view of it.

use std::fmt;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::task::job::TaskJobState;
use crate::task::spec::TaskMonitoringLevel;

/// What happened to one call in a stage, as reported by its evaluator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskCallOutcome {
    Completed,
    Failed,
    /// An earlier call failed, so this call never ran.
    Skipped,
    /// The job was canceled before this call ran.
    Canceled,
}

impl TaskCallOutcome {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Skipped => "skipped",
            Self::Canceled => "canceled",
        }
    }
}

/// One planned operation in execution order. Indices refer to the original
/// declarations, including in the list of prerequisites. No call arguments.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskComponent {
    pub index: usize,
    pub component: String,
    pub mode: String,
    pub intension: Option<String>,
    pub requires: Vec<usize>,
}

/// One fact reported during a job.
///
/// Component and mode are plain names so the Task system stays independent of
/// any one evaluator's vocabulary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "event")]
pub enum TaskObservation {
    JobBegun,
    ComponentPlan {
        components: Vec<TaskComponent>,
    },
    GraphStore {
        output: bool,
        nodes: u64,
        relationships: u64,
        estimated_bytes: u64,
    },
    JobFailed {
        class: String,
        message: String,
    },
    JobEnded {
        state: TaskJobState,
    },
    StageBegun {
        stage: String,
    },
    StageEnded {
        stage: String,
    },
    CallBegun {
        index: usize,
        component: String,
        mode: String,
    },
    CallEnded {
        index: usize,
        component: String,
        mode: String,
        outcome: TaskCallOutcome,
        detail: Option<String>,
    },
    Evidence {
        kind: String,
        reference: String,
    },
    /// Someone asked the daemon to stop the job.
    StopRequested,
    Note {
        level: TaskMonitoringLevel,
        message: String,
    },
}

impl TaskObservation {
    /// The monitoring level at which this observation appears in a trace.
    pub fn level(&self) -> TaskMonitoringLevel {
        match self {
            Self::Note { level, .. } => *level,
            Self::CallBegun { .. } | Self::ComponentPlan { .. } | Self::GraphStore { .. } => {
                TaskMonitoringLevel::Detailed
            }
            _ => TaskMonitoringLevel::Basic,
        }
    }
}

impl fmt::Display for TaskObservation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ComponentPlan { components } => write!(f, "{} components planned", components.len()),
            Self::GraphStore { output, nodes, relationships, estimated_bytes } => write!(f,
                "{} graph: {nodes} nodes, {relationships} relationships, estimated {estimated_bytes} bytes",
                if *output { "output" } else { "input" }),
            Self::JobBegun => write!(f, "job begun"),
            Self::JobFailed { class, message } => write!(f, "job failed ({class}): {message}"),
            Self::JobEnded { state } => write!(f, "job ended {}", state.as_str()),
            Self::StageBegun { stage } => write!(f, "stage {stage} begun"),
            Self::StageEnded { stage } => write!(f, "stage {stage} ended"),
            Self::CallBegun {
                index,
                component,
                mode,
            } => write!(f, "call {index} {component} {mode} begun"),
            Self::CallEnded {
                index,
                component,
                mode,
                outcome,
                detail,
            } => {
                write!(f, "call {index} {component} {mode} {}", outcome.as_str())?;
                match detail {
                    Some(detail) => write!(f, ": {detail}"),
                    None => Ok(()),
                }
            }
            Self::Evidence { kind, reference } => write!(f, "evidence {kind} {reference}"),
            Self::StopRequested => write!(f, "stop requested"),
            Self::Note { message, .. } => f.write_str(message),
        }
    }
}

/// An observation with its place in the job.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskLedgerEntry {
    pub sequence: u64,
    /// Time since the daemon accepted the job.
    pub at: Duration,
    /// The stage that was open when the observation was made.
    pub stage: Option<String>,
    pub observation: TaskObservation,
}

impl fmt::Display for TaskLedgerEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{} {}", self.sequence, self.observation)
    }
}

/// The final word on one call: the outcome its evaluator reported.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskCallRecord {
    pub stage: Option<String>,
    pub index: usize,
    pub component: String,
    pub mode: String,
    pub outcome: TaskCallOutcome,
    pub detail: Option<String>,
    /// Time from the call's beginning to its end, when it began at all.
    pub duration: Option<Duration>,
}

/// The ordered observations of one job.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskLedger {
    entries: Vec<TaskLedgerEntry>,
}

impl TaskLedger {
    pub(crate) fn record(
        &mut self,
        at: Duration,
        stage: Option<String>,
        observation: TaskObservation,
    ) {
        let sequence = self.entries.len() as u64;
        self.entries.push(TaskLedgerEntry {
            sequence,
            at,
            stage,
            observation,
        });
    }

    pub fn entries(&self) -> &[TaskLedgerEntry] {
        &self.entries
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Every call that reached an outcome, in call order within each stage.
    pub fn calls(&self) -> Vec<TaskCallRecord> {
        let mut calls = Vec::new();
        for entry in &self.entries {
            let TaskObservation::CallEnded {
                index,
                component,
                mode,
                outcome,
                detail,
            } = &entry.observation
            else {
                continue;
            };
            let began = self
                .entries
                .iter()
                .find_map(|candidate| match &candidate.observation {
                    TaskObservation::CallBegun { index: begun, .. }
                        if begun == index && candidate.stage == entry.stage =>
                    {
                        Some(candidate.at)
                    }
                    _ => None,
                });
            calls.push(TaskCallRecord {
                stage: entry.stage.clone(),
                index: *index,
                component: component.clone(),
                mode: mode.clone(),
                outcome: *outcome,
                detail: detail.clone(),
                duration: began.map(|began| entry.at.saturating_sub(began)),
            });
        }
        calls
    }

    /// The stage begun most recently and not yet ended.
    pub fn open_stage(&self) -> Option<&str> {
        let entry = self.entries.iter().rev().find(|entry| {
            matches!(
                entry.observation,
                TaskObservation::StageBegun { .. } | TaskObservation::StageEnded { .. }
            )
        })?;
        match &entry.observation {
            TaskObservation::StageBegun { stage } => Some(stage),
            _ => None,
        }
    }

    /// Entries visible at a monitoring level, rendered one per line.
    pub fn render(&self, level: TaskMonitoringLevel) -> Vec<String> {
        self.entries
            .iter()
            .filter(|entry| entry.observation.level() <= level)
            .map(ToString::to_string)
            .collect()
    }
}
