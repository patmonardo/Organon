//! Opt-in inference at the Agent boundary. The caller selects the evidence to
//! send, and the returned text has no graph or Form execution authority.

use std::io::Read;
use std::sync::mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use reqwest::blocking::Client;
use reqwest::{redirect, StatusCode, Url};
use serde::Deserialize;

use crate::task::concurrency::{Concurrency, TerminationFlag};
use crate::task::daemon::TaskDaemon;
use crate::task::evaluator::{TaskEvaluator, TaskExecutionContext};
use crate::task::job::{TaskJob, TaskJobReceipt};
use crate::task::progress::JobId;
use crate::task::runtime::TaskStage;
use crate::task::spec::{
    TaskObjectiveRef, TaskReturnContract, TaskSpec, TaskSpecError, TaskWorkflow,
};

const NAMESPACE: &str = "graphframe::inference";
const QUEUE_CAPACITY: usize = 4;
const MAX_PROMPT_BYTES: usize = 32 * 1024;
const MAX_RESPONSE_BYTES: u64 = 128 * 1024;
const MAX_COMPLETION_TOKENS: u32 = 1024;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// A single configured Chat Completions endpoint and model.
pub struct GraphInferenceConfig {
    endpoint: Url,
    model: String,
    bearer_token: Option<String>,
}

impl GraphInferenceConfig {
    pub fn new(
        endpoint: Url,
        model: impl Into<String>,
        bearer_token: Option<String>,
    ) -> Result<Self, GraphInferenceError> {
        let model = model.into();
        let loopback = endpoint.host_str().is_some_and(|host| {
            host == "localhost"
                || host
                    .trim_matches(['[', ']'])
                    .parse::<std::net::IpAddr>()
                    .is_ok_and(|ip| ip.is_loopback())
        });
        if endpoint.host().is_none()
            || !(endpoint.scheme() == "https" || (endpoint.scheme() == "http" && loopback))
            || !endpoint.username().is_empty()
            || endpoint.password().is_some()
            || model.trim().is_empty()
        {
            return Err(GraphInferenceError::InvalidConfig);
        }
        Ok(Self {
            endpoint,
            model,
            bearer_token,
        })
    }
}

#[derive(Debug)]
pub struct GraphInferenceEvidence {
    pub id: String,
    pub model: String,
    pub finish_reason: String,
    pub text: String,
}

#[derive(Debug, thiserror::Error)]
pub enum GraphInferenceError {
    #[error("inference requires a model and an HTTPS or loopback HTTP endpoint without userinfo")]
    InvalidConfig,
    #[error("could not start the GraphDaemon inference thread")]
    Thread(#[source] std::io::Error),
    #[error("could not initialize the inference HTTP client")]
    Client,
    #[error("the inference prompt must be nonempty and at most {MAX_PROMPT_BYTES} bytes")]
    InvalidPrompt,
    #[error("the inference queue is full")]
    QueueFull,
    #[error("the inference worker has stopped")]
    WorkerStopped,
    #[error("the inference provider request failed")]
    Request,
    #[error("the inference provider returned HTTP {0}")]
    Status(StatusCode),
    #[error("the inference provider response exceeded {MAX_RESPONSE_BYTES} bytes")]
    ResponseTooLarge,
    #[error("the inference provider did not return a text completion")]
    InvalidResponse,
    #[error(transparent)]
    TaskSpec(#[from] TaskSpecError),
}

/// Owns one worker thread. Dropping the worker closes submissions and lets
/// accepted jobs finish. Use shutdown to wait for that drain explicitly.
pub struct GraphInferenceWorker {
    sender: SyncSender<PendingInference>,
    thread: JoinHandle<()>,
    daemon: TaskDaemon,
}

struct PendingInference {
    job: TaskJob<String>,
    termination: TerminationFlag,
    reply: SyncSender<TaskJobReceipt<GraphInferenceEvidence>>,
}

pub struct GraphInferenceJob {
    id: JobId,
    receipt: Receiver<TaskJobReceipt<GraphInferenceEvidence>>,
}

impl GraphInferenceJob {
    pub fn id(&self) -> &JobId {
        &self.id
    }

    /// Takes the terminal receipt if available, without blocking the caller.
    pub fn try_receipt(
        &self,
    ) -> Result<Option<TaskJobReceipt<GraphInferenceEvidence>>, GraphInferenceError> {
        match self.receipt.try_recv() {
            Ok(receipt) => Ok(Some(receipt)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(GraphInferenceError::WorkerStopped),
        }
    }

    /// Waits for a terminal TaskDaemon receipt on a blocking caller.
    pub fn wait(self) -> Result<TaskJobReceipt<GraphInferenceEvidence>, GraphInferenceError> {
        self.receipt
            .recv()
            .map_err(|_| GraphInferenceError::WorkerStopped)
    }
}

impl GraphInferenceWorker {
    /// Starts an opt-in in-process inference worker on `daemon`.
    pub fn start(
        daemon: TaskDaemon,
        config: GraphInferenceConfig,
    ) -> Result<Self, GraphInferenceError> {
        Self::spawn(daemon, QUEUE_CAPACITY, move || {
            let client = Client::builder()
                .redirect(redirect::Policy::none())
                .retry(reqwest::retry::never())
                .no_proxy()
                .build()
                .map_err(|_| GraphInferenceError::Client)?;
            Ok(move |prompt: &str| complete(&client, &config, prompt))
        })
    }

    fn spawn<Evaluator>(
        daemon: TaskDaemon,
        queue_capacity: usize,
        initialize: impl FnOnce() -> Result<Evaluator, GraphInferenceError> + Send + 'static,
    ) -> Result<Self, GraphInferenceError>
    where
        Evaluator: Fn(&str) -> Result<GraphInferenceEvidence, GraphInferenceError> + 'static,
    {
        let (sender, receiver) = mpsc::sync_channel::<PendingInference>(queue_capacity);
        let (ready, startup) = mpsc::sync_channel(1);
        let worker_daemon = daemon.clone();
        let thread = thread::Builder::new()
            .name("graphframe-inference".into())
            .spawn(move || match initialize() {
                Ok(evaluator) => {
                    if ready.send(Ok(())).is_err() {
                        return;
                    }
                    let evaluator = InferenceEvaluator(evaluator);
                    for pending in receiver {
                        let receipt =
                            worker_daemon.run(pending.job, &evaluator, pending.termination);
                        let _ = pending.reply.send(receipt);
                    }
                }
                Err(error) => {
                    let _ = ready.send(Err(error));
                }
            })
            .map_err(GraphInferenceError::Thread)?;
        startup
            .recv()
            .map_err(|_| GraphInferenceError::WorkerStopped)??;
        Ok(Self {
            sender,
            thread,
            daemon,
        })
    }

    /// Submits explicitly selected text without blocking on queue capacity.
    /// The objective is local receipt metadata. A canceled queued job sends
    /// no request. Cancellation during HTTP discards a reply after HTTP returns.
    /// An HTTP error still produces a failed receipt.
    pub fn submit(
        &self,
        owner: impl Into<String>,
        objective: TaskObjectiveRef,
        prompt: String,
        termination: TerminationFlag,
    ) -> Result<GraphInferenceJob, GraphInferenceError> {
        if prompt.len() > MAX_PROMPT_BYTES || prompt.trim().is_empty() {
            return Err(GraphInferenceError::InvalidPrompt);
        }
        let stage = TaskStage::new(
            NAMESPACE.into(),
            "complete".into(),
            vec!["complete".into()],
            1,
            Concurrency::of(1),
        )
        .with_inputs(vec!["prompt".into()])
        .with_outputs(vec!["model_evidence".into()])
        .with_side_effects(vec!["configured inference provider request".into()]);
        let spec = TaskSpec::with_named_control_contract(
            NAMESPACE,
            "graphframe::inference::complete",
            TaskWorkflow::new(vec![stage])?,
            objective,
            TaskReturnContract::ephemeral(vec!["model_evidence".into()]),
        )?;
        let job = self.daemon.submit(owner, spec, prompt);
        let id = job.job_id().clone();
        let (reply, receipt) = mpsc::sync_channel(1);
        let pending = PendingInference {
            job,
            termination,
            reply,
        };
        self.sender.try_send(pending).map_err(|error| match error {
            TrySendError::Full(_) => GraphInferenceError::QueueFull,
            TrySendError::Disconnected(_) => GraphInferenceError::WorkerStopped,
        })?;
        Ok(GraphInferenceJob { id, receipt })
    }

    pub fn shutdown(self) -> Result<(), GraphInferenceError> {
        drop(self.sender);
        self.thread
            .join()
            .map_err(|_| GraphInferenceError::WorkerStopped)
    }
}

struct InferenceEvaluator<F>(F);

impl<F> TaskEvaluator<String> for InferenceEvaluator<F>
where
    F: Fn(&str) -> Result<GraphInferenceEvidence, GraphInferenceError>,
{
    type Output = GraphInferenceEvidence;
    type Error = GraphInferenceError;

    fn error_classification(&self, _: &Self::Error) -> &'static str {
        "inference_provider"
    }

    fn evaluate(
        &self,
        prompt: &String,
        _context: &TaskExecutionContext<'_>,
    ) -> Result<Self::Output, Self::Error> {
        (self.0)(prompt)
    }
}

fn complete(
    client: &Client,
    config: &GraphInferenceConfig,
    prompt: &str,
) -> Result<GraphInferenceEvidence, GraphInferenceError> {
    let body = serde_json::json!({
        "model": config.model,
        "messages": [{ "role": "user", "content": prompt }],
        "max_completion_tokens": MAX_COMPLETION_TOKENS,
        "store": false,
    });
    let mut request = client
        .post(config.endpoint.clone())
        .timeout(REQUEST_TIMEOUT)
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .body(body.to_string());
    if let Some(token) = &config.bearer_token {
        request = request.bearer_auth(token);
    }
    let response = request.send().map_err(|_| GraphInferenceError::Request)?;
    if !response.status().is_success() {
        return Err(GraphInferenceError::Status(response.status()));
    }
    decode_response(response)
}

fn decode_response(body: impl Read) -> Result<GraphInferenceEvidence, GraphInferenceError> {
    #[derive(Deserialize)]
    struct Completion {
        id: String,
        model: String,
        choices: Vec<Choice>,
    }

    #[derive(Deserialize)]
    struct Choice {
        finish_reason: String,
        message: Message,
    }

    #[derive(Deserialize)]
    struct Message {
        content: Option<String>,
    }

    let mut bytes = Vec::new();
    body.take(MAX_RESPONSE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| GraphInferenceError::Request)?;
    if bytes.len() as u64 > MAX_RESPONSE_BYTES {
        return Err(GraphInferenceError::ResponseTooLarge);
    }
    let completion: Completion =
        serde_json::from_slice(&bytes).map_err(|_| GraphInferenceError::InvalidResponse)?;
    let choice = completion
        .choices
        .into_iter()
        .next()
        .ok_or(GraphInferenceError::InvalidResponse)?;
    let text = choice
        .message
        .content
        .filter(|text| !text.trim().is_empty())
        .ok_or(GraphInferenceError::InvalidResponse)?;
    Ok(GraphInferenceEvidence {
        id: completion.id,
        model: completion.model,
        finish_reason: choice.finish_reason,
        text,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::task::concurrency::TerminationMonitor;
    use crate::task::job::TaskJobState;
    use std::sync::{Arc, Barrier};

    struct Canceled;

    impl TerminationMonitor for Canceled {
        fn is_terminated(&self) -> bool {
            true
        }
    }

    #[test]
    fn bounded_queue_returns_evidence_and_respects_queued_cancellation() {
        let gate = Arc::new(Barrier::new(2));
        let evaluator_gate = gate.clone();
        let (started, running) = mpsc::channel();
        let worker = GraphInferenceWorker::spawn(TaskDaemon::new(), 1, move || {
            Ok(move |prompt: &str| {
                assert_eq!(prompt, "selected evidence");
                started.send(()).unwrap();
                evaluator_gate.wait();
                decode_response(
                    &br#"{
                    "id":"reply-1", "model":"test",
                    "choices":[{"finish_reason":"stop","message":{"content":"Observation"}}]
                }"#[..],
                )
            })
        })
        .unwrap();
        let objective = TaskObjectiveRef::new("graph", "test-graph");
        let first = worker
            .submit(
                "owner",
                objective.clone(),
                "selected evidence".into(),
                TerminationFlag::running_true(),
            )
            .unwrap();
        running.recv_timeout(Duration::from_secs(5)).unwrap();
        let canceled = worker.submit(
            "owner",
            objective.clone(),
            "canceled evidence".into(),
            TerminationFlag::new(Canceled),
        );
        let excess = worker.submit(
            "owner",
            objective.clone(),
            "excess evidence".into(),
            TerminationFlag::running_true(),
        );
        gate.wait();

        assert!(matches!(excess, Err(GraphInferenceError::QueueFull)));
        let id = first.id().clone();
        let receipt = first.wait().unwrap();
        assert_eq!(receipt.job_id(), &id);
        assert_eq!(receipt.spec().objective(), &objective);
        assert_eq!(receipt.state(), TaskJobState::Succeeded);
        assert_eq!(receipt.output().unwrap().text, "Observation");
        assert_eq!(
            canceled.unwrap().wait().unwrap().state(),
            TaskJobState::Canceled
        );
        worker.shutdown().unwrap();
    }

    #[test]
    fn rejects_oversized_provider_body() {
        let bytes = vec![b' '; MAX_RESPONSE_BYTES as usize + 1];
        assert!(matches!(
            decode_response(bytes.as_slice()),
            Err(GraphInferenceError::ResponseTooLarge)
        ));
    }

    #[test]
    fn daemon_worker_starts_with_explicit_configuration() {
        let endpoint = Url::parse("https://example.invalid/v1/chat/completions").unwrap();
        let config = GraphInferenceConfig::new(endpoint, "test-model", None).unwrap();
        let worker = GraphInferenceWorker::start(TaskDaemon::default(), config).unwrap();
        let receipt = worker
            .submit(
                "owner",
                TaskObjectiveRef::new("graph", "local graph"),
                "selected evidence".into(),
                TerminationFlag::new(Canceled),
            )
            .unwrap()
            .wait()
            .unwrap();
        assert_eq!(receipt.state(), TaskJobState::Canceled);
        worker.shutdown().unwrap();
    }
}
