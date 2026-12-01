//! How GraphFrame constitutes graph work as a TaskFrame.
//!
//! Every graph job has a seed stage, which settles the graph view the work
//! runs on, and a compute stage, which runs the Shell plan. A job whose plan
//! mutates or writes also has a persist stage, which puts the resulting graph
//! into a catalog under the intent's output name.

use super::lazy::GraphExecutionIntent;
use crate::task::frame::{TaskFrame, TaskFramePolicy};
use crate::task::runtime::{TaskFrameKind, TaskFrameStorageBackend, TaskStage};
use crate::task::spec::{TaskSpecError, TaskWorkflow};

pub const GRAPH_TASK_NAMESPACE: &str = "graphframe";
pub const SEED_STAGE: &str = "pipeline::GraphFrameSeed";
pub const COMPUTE_STAGE: &str = "pipeline::GraphFrameCompute";
pub const PERSIST_STAGE: &str = "pipeline::GraphFramePersist";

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
    .with_image_kind(TaskFrameKind::GraphAlgorithm)
    .with_storage_backend(TaskFrameStorageBackend::GraphStore)
    .with_inputs(vec!["graphframe.seed".to_string()])
    .with_outputs(vec!["graphframe.compute.result".to_string()]);

    let mut stages = vec![seed, compute];
    if return_contract.requires_persistence() {
        stages.push(
            stage(
                PERSIST_STAGE,
                vec!["graphframe.persist.catalog".to_string()],
                1,
            )
            .with_image_kind(TaskFrameKind::ProcedurePipeline)
            .with_storage_backend(TaskFrameStorageBackend::GraphStore)
            .with_inputs(vec!["graphframe.compute.result".to_string()])
            .with_outputs(return_contract.outputs().to_vec())
            .with_side_effects(vec!["graph.catalog.write".to_string()]),
        );
    }

    Ok(TaskFrame::new(
        GRAPH_TASK_NAMESPACE,
        objective,
        TaskWorkflow::new(stages)?,
        intent,
        return_contract,
    )
    .with_task_name(task_name)
    .with_monitoring_level(policy.monitoring_level()))
}

fn task_name(intent: &GraphExecutionIntent) -> String {
    let plan = intent.program();
    let Some(primary_call) = plan.calls().first() else {
        return "graphframe::shell::noop".to_string();
    };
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
