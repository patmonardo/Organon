//! How GraphFrame constitutes graph work as a TaskFrame.
//!
//! Every graph job has a seed stage, which settles the graph view the work
//! runs on, and a compute stage, which runs the Shell plan. The job returns
//! the resulting graph. When the plan names an output graph, its return
//! contract is persisted: the Form Server, taking the return back, writes the
//! graph to its catalog. Persisting is not a stage of the job.

use super::lazy::GraphExecutionIntent;
use crate::shell::ShellComponentKind;
use crate::task::frame::{TaskFrame, TaskFramePolicy};
use crate::task::runtime::{TaskFrameKind, TaskFrameStorageBackend, TaskStage};
use crate::task::spec::{TaskSpecError, TaskWorkflow};

pub const GRAPH_TASK_NAMESPACE: &str = "graphframe";
pub const SEED_STAGE: &str = "pipeline::GraphFrameSeed";
pub const COMPUTE_STAGE: &str = "pipeline::GraphFrameCompute";

pub(crate) fn constitute(
    intent: GraphExecutionIntent,
    policy: TaskFramePolicy,
) -> Result<TaskFrame<GraphExecutionIntent>, TaskSpecError> {
    let concurrency = policy.concurrency();
    let task_name = task_name(&intent);
    let objective = intent.objective().clone();
    let return_contract = intent.return_contract().clone();
    let stage = |pipeline: &str, steps: Vec<String>, volume: usize| {
        TaskStage::new(
            GRAPH_TASK_NAMESPACE.to_string(),
            pipeline.to_string(),
            steps,
            volume,
            concurrency,
        )
    };

    let seed = stage(SEED_STAGE, vec!["graphframe.view.compile".to_string()], 1)
        .with_image_kind(TaskFrameKind::ShellProgram)
        .with_storage_backend(TaskFrameStorageBackend::GraphStore)
        .with_inputs(vec!["graphstore.view_spec".to_string()])
        .with_outputs(vec![
            "graphframe.seed".to_string(),
            format!(
                "graphframe.relationship_types.{}",
                intent.view_spec().relationship_types().len()
            ),
        ]);
    let compute = stage(
        COMPUTE_STAGE,
        intent.compute_steps().to_vec(),
        intent.estimated_volume(),
    )
    .with_image_kind(if intent.program().has_kind(ShellComponentKind::Pipeline) {
        TaskFrameKind::MachineLearning
    } else {
        TaskFrameKind::GraphAlgorithm
    })
    .with_storage_backend(TaskFrameStorageBackend::GraphStore)
    .with_inputs(vec!["graphframe.seed".to_string()])
    .with_outputs(vec!["graphframe.compute.result".to_string()]);

    Ok(TaskFrame::new(
        GRAPH_TASK_NAMESPACE,
        objective,
        TaskWorkflow::new(vec![seed, compute])?,
        intent,
        return_contract,
    )
    .with_task_name(task_name)
    .with_monitoring_level(policy.monitoring_level()))
}

fn task_name(intent: &GraphExecutionIntent) -> String {
    let plan = intent.program();
    let Some(&first) = intent.pipeline_graph().execution_order().first() else {
        return "graphframe::shell::noop".to_string();
    };
    let primary_call = &plan.calls()[first];
    let suffix = if plan.len() > 1 {
        format!("+{}", plan.len() - 1)
    } else {
        String::new()
    };

    format!(
        "graphframe::shell::{}::{}{}",
        primary_call.component().name(),
        primary_call.mode().as_str(),
        suffix
    )
}
