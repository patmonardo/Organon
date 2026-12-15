//! The Task system's job controller.
//!
//! The daemon is the knowing side of execution. Like a service manager with
//! its units, it keeps a table of the jobs it has been given, each under its
//! id: a job is accepted, runs, and ends succeeded, failed or canceled. While
//! a job runs, its evaluator (such as the Shell) does the work and reports
//! each fact to the job's ledger, which the table shares, so `status` shows a
//! running job's open stage and the calls it has ended. `stop` asks a queued
//! or running job to stop at its evaluator's next check, and the request is
//! itself written to the ledger.
//!
//! `run` executes a job on the calling thread; `spawn` executes it on a
//! thread of its own and returns a handle to wait on. An evaluator that
//! panics fails its job instead of leaving it running. Ended jobs stay in the
//! table for inspection; beyond the retention limit the oldest are dropped.
//! The daemon never performs the work itself.

use std::collections::{HashMap, VecDeque};
use std::fmt;
use std::io;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use parking_lot::Mutex;

use crate::task::concurrency::TerminationFlag;
use crate::task::evaluator::TaskEvaluator;
use crate::task::evaluator::TaskExecutionContext;
use crate::task::job::TaskJob;
use crate::task::job::TaskJobReceipt;
use crate::task::job::TaskJobState;
use crate::task::ledger::{TaskCallRecord, TaskLedger, TaskObservation};
use crate::task::progress::JobId;
use crate::task::spec::TaskSpec;

/// How many ended jobs a daemon keeps by default.
pub const DEFAULT_RETENTION: usize = 1024;

/// The job controller. Clones share one job table.
#[derive(Clone)]
pub struct TaskDaemon {
    inner: Arc<DaemonState>,
}

struct DaemonState {
    retention: usize,
    jobs: Mutex<JobTable>,
}

#[derive(Default)]
struct JobTable {
    /// Job ids in the order the daemon accepted them.
    order: VecDeque<JobId>,
    entries: HashMap<JobId, JobEntry>,
}

struct JobEntry {
    owner: String,
    task_name: String,
    state: TaskJobState,
    error: Option<String>,
    stop_requested: bool,
    accepted: Instant,
    termination: TerminationFlag,
    ledger: Arc<Mutex<TaskLedger>>,
}

impl JobEntry {
    fn finish(&mut self, end: JobEnd) {
        (self.state, self.error) = end.record(&mut self.ledger.lock(), self.accepted.elapsed());
    }

    fn status(&self, job_id: &JobId) -> TaskJobStatus {
        let ledger = self.ledger.lock().clone();
        TaskJobStatus {
            job_id: job_id.clone(),
            owner: self.owner.clone(),
            task_name: self.task_name.clone(),
            state: self.state,
            stop_requested: self.stop_requested,
            error: self.error.clone(),
            stage: (!self.state.is_terminal())
                .then(|| ledger.open_stage().map(str::to_owned))
                .flatten(),
            ledger,
        }
    }
}

/// One outcome determines both the terminal observations and the status.
enum JobEnd {
    Succeeded,
    Canceled,
    Failed(&'static str, String),
}

impl JobEnd {
    fn record(self, ledger: &mut TaskLedger, at: Duration) -> (TaskJobState, Option<String>) {
        let stage = ledger.open_stage().map(str::to_owned);
        let (state, error) = match self {
            Self::Succeeded => (TaskJobState::Succeeded, None),
            Self::Canceled => (TaskJobState::Canceled, None),
            Self::Failed(class, message) => {
                ledger.record(
                    at,
                    stage.clone(),
                    TaskObservation::JobFailed {
                        class: class.to_string(),
                        message: message.clone(),
                    },
                );
                (TaskJobState::Failed, Some(message))
            }
        };
        ledger.record(at, stage, TaskObservation::JobEnded { state });
        (state, error)
    }
}

impl JobTable {
    /// Drop the oldest ended jobs beyond `retention`; jobs not yet ended stay.
    fn prune(&mut self, retention: usize) {
        let JobTable { order, entries } = self;
        let mut ended = order
            .iter()
            .filter(|id| entries[*id].state.is_terminal())
            .count();
        order.retain(|id| {
            if ended > retention && entries[id].state.is_terminal() {
                entries.remove(id);
                ended -= 1;
                false
            } else {
                true
            }
        });
    }
}

/// What the daemon knows about one job, at the moment it was asked.
#[derive(Debug, Clone)]
pub struct TaskJobStatus {
    pub job_id: JobId,
    pub owner: String,
    pub task_name: String,
    pub state: TaskJobState,
    /// Whether someone asked the daemon to stop the job.
    pub stop_requested: bool,
    pub error: Option<String>,
    /// The stage open now, while the job has not ended.
    pub stage: Option<String>,
    /// The job's ledger so far.
    pub ledger: TaskLedger,
}

impl TaskJobStatus {
    /// The calls that have reached an outcome so far.
    pub fn calls(&self) -> Vec<TaskCallRecord> {
        self.ledger.calls()
    }
}

impl fmt::Display for TaskJobStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {} {}",
            self.job_id,
            self.task_name,
            self.state.as_str()
        )?;
        if let Some(stage) = &self.stage {
            write!(f, " in {stage}")?;
        }
        if self.stop_requested {
            write!(f, ", stop requested")?;
        }
        write!(f, ", {} call(s) ended", self.calls().len())
    }
}

/// Why the daemon refused a control request.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TaskControlError {
    #[error("the daemon has no job {0}")]
    UnknownJob(JobId),

    #[error("job {job_id} has already ended {}", state.as_str())]
    AlreadyEnded { job_id: JobId, state: TaskJobState },
}

/// A job running on a thread of its own.
pub struct TaskJobHandle<Output> {
    job_id: JobId,
    thread: JoinHandle<TaskJobReceipt<Output>>,
}

impl<Output> TaskJobHandle<Output> {
    pub fn job_id(&self) -> &JobId {
        &self.job_id
    }

    pub fn is_finished(&self) -> bool {
        self.thread.is_finished()
    }

    /// Wait for the job to end and take its receipt.
    pub fn wait(self) -> TaskJobReceipt<Output> {
        // The daemon catches an evaluator's panic, so the thread returns.
        self.thread
            .join()
            .unwrap_or_else(|payload| std::panic::resume_unwind(payload))
    }
}

impl Default for TaskDaemon {
    fn default() -> Self {
        Self::with_retention(DEFAULT_RETENTION)
    }
}

impl fmt::Debug for TaskDaemon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TaskDaemon")
            .field("retention", &self.inner.retention)
            .field("jobs", &self.inner.jobs.lock().order.len())
            .finish()
    }
}

impl TaskDaemon {
    pub fn new() -> Self {
        Self::default()
    }

    /// A daemon that keeps at most `retention` ended jobs.
    pub fn with_retention(retention: usize) -> Self {
        Self {
            inner: Arc::new(DaemonState {
                retention,
                jobs: Mutex::new(JobTable::default()),
            }),
        }
    }

    pub fn submit<Program>(
        &self,
        owner: impl Into<String>,
        spec: TaskSpec,
        program: Program,
    ) -> TaskJob<Program> {
        TaskJob::new(owner, spec, program)
    }

    /// Run a job on the calling thread and return its receipt.
    /// A duplicate live id returns a failed receipt without starting the evaluator
    /// or changing the original job's status. An ended id can be reused.
    pub fn run<Program, Evaluator>(
        &self,
        job: TaskJob<Program>,
        evaluator: &Evaluator,
        termination: TerminationFlag,
    ) -> TaskJobReceipt<Evaluator::Output>
    where
        Evaluator: TaskEvaluator<Program>,
    {
        let (accepted, ledger) = match self.accept(&job, &termination) {
            Ok(accepted) => accepted,
            Err(error) => {
                let mut ledger = TaskLedger::default();
                let (state, error) = JobEnd::Failed("admission", error.to_string())
                    .record(&mut ledger, Duration::ZERO);
                return TaskJobReceipt::new(
                    job.job_id().clone(),
                    job.owner().to_string(),
                    job.spec().clone(),
                    state,
                    None,
                    error,
                    ledger,
                );
            }
        };
        self.execute(job, evaluator, termination, accepted, ledger)
    }

    /// Run a job on a thread of its own. The job is in the table, accepted,
    /// before this returns. A duplicate live id returns [`io::ErrorKind::AlreadyExists`].
    pub fn spawn<Program, Evaluator>(
        &self,
        job: TaskJob<Program>,
        evaluator: Evaluator,
        termination: TerminationFlag,
    ) -> std::io::Result<TaskJobHandle<Evaluator::Output>>
    where
        Program: Send + 'static,
        Evaluator: TaskEvaluator<Program> + Send + 'static,
        Evaluator::Output: Send + 'static,
    {
        let job_id = job.job_id().clone();
        let (accepted, ledger) = self.accept(&job, &termination)?;
        let daemon = self.clone();
        let spawned = thread::Builder::new()
            .name(format!("task-{job_id}"))
            .spawn(move || daemon.execute(job, &evaluator, termination, accepted, ledger));
        match spawned {
            Ok(thread) => Ok(TaskJobHandle { job_id, thread }),
            Err(error) => {
                let mut jobs = self.inner.jobs.lock();
                let failure =
                    JobEnd::Failed("spawn", format!("the job's thread did not start: {error}"));
                jobs.entries
                    .get_mut(&job_id)
                    .expect("accepted job")
                    .finish(failure);
                jobs.prune(self.inner.retention);
                Err(error)
            }
        }
    }

    /// What the daemon knows about a job now.
    pub fn status(&self, job_id: &JobId) -> Option<TaskJobStatus> {
        let jobs = self.inner.jobs.lock();
        jobs.entries.get(job_id).map(|entry| entry.status(job_id))
    }

    /// Every job in the table, in the order the daemon accepted them.
    pub fn jobs(&self) -> Vec<TaskJobStatus> {
        let jobs = self.inner.jobs.lock();
        jobs.order
            .iter()
            .map(|job_id| jobs.entries[job_id].status(job_id))
            .collect()
    }

    /// Ask a job that has not ended to stop. The job stops at its evaluator's
    /// next check; a job not yet begun ends canceled without running.
    ///
    /// Returns the state the job was in when the request was made.
    pub fn stop(&self, job_id: &JobId) -> Result<TaskJobState, TaskControlError> {
        let mut jobs = self.inner.jobs.lock();
        let entry = jobs
            .entries
            .get_mut(job_id)
            .ok_or_else(|| TaskControlError::UnknownJob(job_id.clone()))?;
        if entry.state.is_terminal() {
            return Err(TaskControlError::AlreadyEnded {
                job_id: job_id.clone(),
                state: entry.state,
            });
        }
        if !entry.stop_requested {
            entry.stop_requested = true;
            entry.termination.request_termination();
            let mut ledger = entry.ledger.lock();
            let stage = ledger.open_stage().map(str::to_owned);
            ledger.record(
                entry.accepted.elapsed(),
                stage,
                TaskObservation::StopRequested,
            );
        }
        Ok(entry.state)
    }

    fn accept<Program>(
        &self,
        job: &TaskJob<Program>,
        termination: &TerminationFlag,
    ) -> io::Result<(Instant, Arc<Mutex<TaskLedger>>)> {
        let job_id = job.job_id().clone();
        let mut jobs = self.inner.jobs.lock();
        if let Some(entry) = jobs.entries.get(&job_id) {
            if !entry.state.is_terminal() {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    format!("job {job_id} is already {}", entry.state.as_str()),
                ));
            }
            jobs.order.retain(|id| id != &job_id);
        }
        let accepted = Instant::now();
        let ledger = Arc::new(Mutex::new(TaskLedger::default()));
        jobs.order.push_back(job_id.clone());
        jobs.entries.insert(
            job_id,
            JobEntry {
                owner: job.owner().to_string(),
                task_name: job.task_name().to_string(),
                state: TaskJobState::Accepted,
                error: None,
                stop_requested: false,
                accepted,
                termination: termination.clone(),
                ledger: Arc::clone(&ledger),
            },
        );
        Ok((accepted, ledger))
    }

    fn begin(&self, job_id: &JobId) -> bool {
        let mut jobs = self.inner.jobs.lock();
        let entry = jobs.entries.get_mut(job_id).expect("accepted job");
        if entry.stop_requested {
            return false;
        }
        entry.state = TaskJobState::Running;
        true
    }

    fn execute<Program, Evaluator>(
        &self,
        job: TaskJob<Program>,
        evaluator: &Evaluator,
        termination: TerminationFlag,
        accepted: Instant,
        ledger: Arc<Mutex<TaskLedger>>,
    ) -> TaskJobReceipt<Evaluator::Output>
    where
        Evaluator: TaskEvaluator<Program>,
    {
        let context = TaskExecutionContext::new(
            job.job_id(),
            job.owner(),
            job.spec(),
            termination,
            accepted,
            ledger,
        );
        context.observe(TaskObservation::JobBegun);

        // Monitors, evaluation and error reporting are all user code. Keep
        // them outside the table lock and inside the same panic boundary.
        let mut output = None;
        let evaluated = catch_unwind(AssertUnwindSafe(|| {
            if !context.is_running() || !self.begin(job.job_id()) {
                return JobEnd::Canceled;
            }
            let result = evaluator.evaluate(job.program(), &context);
            if !context.is_running() {
                return JobEnd::Canceled;
            }
            match result {
                Ok(value) => {
                    output = Some(value);
                    JobEnd::Succeeded
                }
                Err(error) => {
                    JobEnd::Failed(evaluator.error_classification(&error), error.to_string())
                }
            }
        }));

        // Serialize the last stop check and both terminal records with stop()
        // and status(). A panic remains a failure even during cancellation.
        let (state, error) = {
            let mut jobs = self.inner.jobs.lock();
            let entry = jobs.entries.get_mut(job.job_id()).expect("accepted job");
            entry.finish(match evaluated {
                Err(ref payload) => JobEnd::Failed("panic", panic_message(payload.as_ref())),
                Ok(_) if entry.stop_requested => JobEnd::Canceled,
                Ok(end) => end,
            });
            let terminal = (entry.state, entry.error.clone());
            jobs.prune(self.inner.retention);
            terminal
        };
        if state != TaskJobState::Succeeded {
            output = None;
        }
        let ledger = context.into_ledger();
        TaskJobReceipt::new(
            job.job_id().clone(),
            job.owner().to_string(),
            job.spec().clone(),
            state,
            output,
            error,
            ledger,
        )
    }
}

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|message| (*message).to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "the evaluator panicked".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::task::concurrency::Concurrency;
    use crate::task::evaluator::TaskExecutionContext;
    use crate::task::job::TaskJobState;
    use crate::task::runtime::TaskStage;
    use crate::task::spec::TaskMonitoringLevel;
    use crate::task::spec::TaskWorkflow;

    struct TestEvaluator {
        fail: bool,
    }

    impl TaskEvaluator<String> for TestEvaluator {
        type Output = String;
        type Error = &'static str;

        fn evaluate(
            &self,
            program: &String,
            context: &TaskExecutionContext<'_>,
        ) -> Result<Self::Output, Self::Error> {
            assert_eq!(context.owner(), "organon");
            if self.fail {
                Err("evaluation failed")
            } else {
                Ok(format!("{}:{}", context.spec().namespace(), program))
            }
        }
    }

    fn spec() -> TaskSpec {
        let frame = TaskStage::new(
            "task".to_string(),
            "pipeline::Test".to_string(),
            vec!["evaluate".to_string()],
            1,
            Concurrency::of(1),
        );
        TaskSpec::new("task", TaskWorkflow::new(vec![frame]).unwrap()).unwrap()
    }

    #[test]
    fn task_daemon_records_evaluator_trace_in_receipt() {
        let daemon = TaskDaemon::new();
        let job = daemon.submit("organon", spec(), "program".to_string());

        let receipt = daemon.run(
            job,
            &TestEvaluator { fail: false },
            TerminationFlag::running_true(),
        );

        assert_eq!(receipt.state(), TaskJobState::Succeeded);
        assert_eq!(
            receipt.trace(),
            vec!["#0 job begun", "#1 job ended succeeded"]
        );
    }

    #[test]
    fn task_daemon_receipt_exposes_task_name() {
        let daemon = TaskDaemon::new();
        let job = daemon.submit("organon", spec(), "program".to_string());

        let receipt = daemon.run(
            job,
            &TestEvaluator { fail: false },
            TerminationFlag::running_true(),
        );

        assert_eq!(receipt.task_name(), "task::pipeline::Test");
    }

    #[test]
    fn task_daemon_returns_success_receipt() {
        let daemon = TaskDaemon::new();
        let job = daemon.submit("organon", spec(), "program".to_string());
        let job_id = job.job_id().clone();

        let receipt = daemon.run(
            job,
            &TestEvaluator { fail: false },
            TerminationFlag::running_true(),
        );

        assert_eq!(receipt.job_id(), &job_id);
        assert_eq!(receipt.state(), TaskJobState::Succeeded);
        assert_eq!(receipt.output().map(String::as_str), Some("task:program"));
        assert_eq!(receipt.spec().namespace(), "task");
        assert_eq!(receipt.spec().workflow().len(), 1);
        assert_eq!(receipt.spec().objective().source(), "task");
    }

    #[test]
    fn task_daemon_records_evaluator_failure() {
        let daemon = TaskDaemon::new();
        let job = daemon.submit("organon", spec(), "program".to_string());

        let receipt = daemon.run(
            job,
            &TestEvaluator { fail: true },
            TerminationFlag::running_true(),
        );

        assert_eq!(receipt.state(), TaskJobState::Failed);
        assert_eq!(receipt.error(), Some("evaluation failed"));
        assert!(receipt
            .trace()
            .contains(&"#1 job failed (evaluation): evaluation failed".to_string()));
        assert_eq!(
            receipt.spec().workflow().frames()[0].pipeline(),
            "pipeline::Test"
        );
    }

    #[test]
    fn task_daemon_honors_cancellation_before_evaluation() {
        let daemon = TaskDaemon::new();
        let job = daemon.submit("organon", spec(), "program".to_string());

        let receipt = daemon.run(
            job,
            &TestEvaluator { fail: false },
            TerminationFlag::stop_running(),
        );

        assert_eq!(receipt.state(), TaskJobState::Canceled);
        assert!(receipt.output().is_none());
        assert!(receipt.spec().return_contract().outputs().is_empty());
    }

    #[test]
    fn task_daemon_can_disable_trace_collection() {
        let daemon = TaskDaemon::new();
        let job = daemon.submit(
            "organon",
            spec().with_monitoring_level(TaskMonitoringLevel::Off),
            "program".to_string(),
        );

        let receipt = daemon.run(
            job,
            &TestEvaluator { fail: false },
            TerminationFlag::running_true(),
        );

        assert_eq!(receipt.state(), TaskJobState::Succeeded);
        assert!(receipt.trace().is_empty());
        assert_eq!(receipt.ledger().len(), 2);
    }

    /// Begins a stage, then waits until released or stopped.
    struct Gate {
        entered: std::sync::mpsc::SyncSender<()>,
        release: Mutex<std::sync::mpsc::Receiver<()>>,
    }

    impl TaskEvaluator<String> for Gate {
        type Output = String;
        type Error = &'static str;

        fn evaluate(
            &self,
            program: &String,
            context: &TaskExecutionContext<'_>,
        ) -> Result<Self::Output, Self::Error> {
            context.observe(TaskObservation::StageBegun {
                stage: "pipeline::Test".to_string(),
            });
            self.entered.send(()).unwrap();
            while context.is_running() {
                match self
                    .release
                    .lock()
                    .recv_timeout(std::time::Duration::from_millis(5))
                {
                    Ok(()) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                }
            }
            context.observe(TaskObservation::StageEnded {
                stage: "pipeline::Test".to_string(),
            });
            Ok(program.clone())
        }
    }

    fn gate() -> (
        Gate,
        std::sync::mpsc::Receiver<()>,
        std::sync::mpsc::SyncSender<()>,
    ) {
        let (entered, on_entered) = std::sync::mpsc::sync_channel(1);
        let (release, on_release) = std::sync::mpsc::sync_channel(1);
        (
            Gate {
                entered,
                release: Mutex::new(on_release),
            },
            on_entered,
            release,
        )
    }

    #[test]
    fn the_daemon_knows_a_running_job_and_keeps_it_after_it_ends() {
        let daemon = TaskDaemon::new();
        let (gate, entered, release) = gate();
        let job = daemon.submit("organon", spec(), "program".to_string());
        let job_id = job.job_id().clone();

        let handle = daemon
            .spawn(job, gate, TerminationFlag::running_true())
            .unwrap();
        entered.recv().unwrap();

        let running = daemon.status(&job_id).expect("the daemon knows the job");
        assert_eq!(running.state, TaskJobState::Running);
        assert_eq!(running.stage.as_deref(), Some("pipeline::Test"));
        assert_eq!(running.owner, "organon");
        assert_eq!(
            running.ledger.render(TaskMonitoringLevel::Basic),
            vec!["#0 job begun", "#1 stage pipeline::Test begun"]
        );

        release.send(()).unwrap();
        let receipt = handle.wait();
        assert_eq!(receipt.state(), TaskJobState::Succeeded);
        let ended = daemon.status(&job_id).unwrap();
        assert_eq!(ended.state, TaskJobState::Succeeded);
        assert!(ended.stage.is_none());
        assert_eq!(ended.ledger, *receipt.ledger());
        assert_eq!(daemon.jobs().len(), 1);
    }

    #[test]
    fn a_live_job_keeps_its_id_until_it_ends() {
        let daemon = TaskDaemon::new();
        let (gate, entered, _release) = gate();
        let job = daemon.submit("organon", spec(), "original".to_string());
        let id = job.job_id().clone();
        let handle = daemon
            .spawn(job.clone(), gate, TerminationFlag::running_true())
            .unwrap();
        entered.recv().unwrap();
        let before = daemon.status(&id).unwrap();

        let duplicate = daemon.clone().run(
            job.clone(),
            &TestEvaluator { fail: false },
            TerminationFlag::running_true(),
        );
        assert_eq!(duplicate.state(), TaskJobState::Failed);
        assert!(duplicate.error().unwrap().contains(&id.to_string()));
        assert!(duplicate.output().is_none());
        let spawned = daemon.spawn(
            job.clone(),
            TestEvaluator { fail: false },
            TerminationFlag::running_true(),
        );
        assert!(matches!(spawned, Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists));
        assert_eq!(daemon.jobs().len(), 1);
        assert_eq!(daemon.status(&id).unwrap().ledger, before.ledger);
        assert_eq!(daemon.stop(&id), Ok(TaskJobState::Running));
        assert_eq!(handle.wait().state(), TaskJobState::Canceled);

        let retry = daemon.run(
            job,
            &TestEvaluator { fail: false },
            TerminationFlag::running_true(),
        );
        assert_eq!(retry.state(), TaskJobState::Succeeded);
        assert_eq!(daemon.jobs().len(), 1);
        assert_eq!(daemon.status(&id).unwrap().ledger, *retry.ledger());
    }

    #[test]
    fn a_stopped_job_ends_canceled_and_its_ledger_records_the_request() {
        let daemon = TaskDaemon::new();
        let (gate, entered, _release) = gate();
        let job = daemon.submit("organon", spec(), "program".to_string());
        let job_id = job.job_id().clone();

        let handle = daemon
            .spawn(job, gate, TerminationFlag::running_true())
            .unwrap();
        entered.recv().unwrap();

        assert_eq!(daemon.stop(&job_id), Ok(TaskJobState::Running));
        assert!(daemon.status(&job_id).unwrap().stop_requested);
        let receipt = handle.wait();

        assert_eq!(receipt.state(), TaskJobState::Canceled);
        assert!(receipt.output().is_none());
        assert_eq!(
            receipt.trace(),
            vec![
                "#0 job begun",
                "#1 stage pipeline::Test begun",
                "#2 stop requested",
                "#3 stage pipeline::Test ended",
                "#4 job ended canceled",
            ]
        );
        assert_eq!(
            daemon.stop(&job_id),
            Err(TaskControlError::AlreadyEnded {
                job_id: job_id.clone(),
                state: TaskJobState::Canceled,
            })
        );
        let stranger = JobId::new();
        assert_eq!(
            daemon.stop(&stranger),
            Err(TaskControlError::UnknownJob(stranger.clone()))
        );
    }

    struct Panics;

    impl TaskEvaluator<String> for Panics {
        type Output = String;
        type Error = &'static str;

        fn evaluate(
            &self,
            _program: &String,
            _context: &TaskExecutionContext<'_>,
        ) -> Result<Self::Output, Self::Error> {
            panic!("the evaluator lost its footing")
        }
    }

    #[test]
    fn an_evaluator_that_panics_fails_its_job() {
        let daemon = TaskDaemon::new();
        let job = daemon.submit("organon", spec(), "program".to_string());
        let job_id = job.job_id().clone();

        let receipt = daemon
            .spawn(job, Panics, TerminationFlag::running_true())
            .unwrap()
            .wait();

        assert_eq!(receipt.state(), TaskJobState::Failed);
        assert_eq!(receipt.error(), Some("the evaluator lost its footing"));
        assert!(receipt
            .trace()
            .contains(&"#1 job failed (panic): the evaluator lost its footing".to_string()));
        assert_eq!(daemon.status(&job_id).unwrap().state, TaskJobState::Failed);
    }

    struct Classifier<F>(F);

    impl<F: Fn()> TaskEvaluator<String> for Classifier<F> {
        type Output = ();
        type Error = &'static str;

        fn evaluate(&self, _: &String, _: &TaskExecutionContext<'_>) -> Result<(), Self::Error> {
            Err("evaluation failed")
        }

        fn error_classification(&self, _: &Self::Error) -> &'static str {
            (self.0)();
            "evaluation"
        }
    }

    #[test]
    fn a_panic_while_classifying_an_error_does_not_strand_a_running_job() {
        let daemon = TaskDaemon::new();
        let job = daemon.submit("organon", spec(), "program".to_string());
        let evaluator = Classifier(|| panic!("classification failed"));
        let receipt = daemon.run(job, &evaluator, TerminationFlag::running_true());
        let status = daemon.status(receipt.job_id()).unwrap();
        assert_eq!(status.state, TaskJobState::Failed);
        assert_eq!(status.ledger, *receipt.ledger());
        assert_eq!(receipt.error(), Some("classification failed"));
    }

    #[test]
    fn a_stop_accepted_during_error_reporting_precedes_the_terminal_record() {
        let daemon = TaskDaemon::new();
        let job = daemon.submit("organon", spec(), "program".to_string());
        let id = job.job_id().clone();
        let evaluator = Classifier(|| {
            assert_eq!(daemon.stop(&id), Ok(TaskJobState::Running));
        });
        let receipt = daemon.run(job, &evaluator, TerminationFlag::running_true());
        assert_eq!(receipt.state(), TaskJobState::Canceled);
        assert_eq!(
            receipt.trace(),
            ["#0 job begun", "#1 stop requested", "#2 job ended canceled"]
        );
        assert_eq!(daemon.status(&id).unwrap().ledger, *receipt.ledger());
    }

    #[test]
    fn the_table_keeps_jobs_in_order_and_drops_the_oldest_ended_beyond_retention() {
        let daemon = TaskDaemon::with_retention(2);
        let ids: Vec<JobId> = (0..3)
            .map(|index| {
                let job = daemon.submit("organon", spec(), format!("program-{index}"));
                let job_id = job.job_id().clone();
                daemon.run(
                    job,
                    &TestEvaluator { fail: false },
                    TerminationFlag::running_true(),
                );
                job_id
            })
            .collect();

        let kept: Vec<JobId> = daemon.jobs().into_iter().map(|job| job.job_id).collect();
        assert_eq!(kept, ids[1..].to_vec());
        assert!(daemon.status(&ids[0]).is_none());
    }

    #[test]
    fn clones_of_a_daemon_share_its_table() {
        let daemon = TaskDaemon::new();
        let job = daemon.submit("organon", spec(), "program".to_string());
        let job_id = job.job_id().clone();

        daemon.clone().run(
            job,
            &TestEvaluator { fail: true },
            TerminationFlag::running_true(),
        );

        let status = daemon.status(&job_id).unwrap();
        assert_eq!(status.state, TaskJobState::Failed);
        assert_eq!(status.error.as_deref(), Some("evaluation failed"));
        assert_eq!(
            status.to_string(),
            format!("{job_id} task::pipeline::Test failed, 0 call(s) ended")
        );
    }

    /// Returns an error as soon as it notices it was asked to stop.
    struct ErrsWhenStopped(Gate);

    impl TaskEvaluator<String> for ErrsWhenStopped {
        type Output = String;
        type Error = &'static str;

        fn evaluate(
            &self,
            program: &String,
            context: &TaskExecutionContext<'_>,
        ) -> Result<Self::Output, Self::Error> {
            self.0.evaluate(program, context)?;
            if context.is_running() {
                Ok(program.clone())
            } else {
                Err("canceled")
            }
        }
    }

    #[test]
    fn an_evaluator_error_after_a_stop_request_ends_the_job_canceled() {
        let daemon = TaskDaemon::new();
        let (gate, entered, _release) = gate();
        let job = daemon.submit("organon", spec(), "program".to_string());
        let job_id = job.job_id().clone();

        let handle = daemon
            .spawn(job, ErrsWhenStopped(gate), TerminationFlag::running_true())
            .unwrap();
        entered.recv().unwrap();
        daemon.stop(&job_id).unwrap();
        let receipt = handle.wait();

        assert_eq!(receipt.state(), TaskJobState::Canceled);
        assert!(receipt.error().is_none());
        assert!(!receipt
            .trace()
            .iter()
            .any(|line| line.contains("job failed")));
    }
}
