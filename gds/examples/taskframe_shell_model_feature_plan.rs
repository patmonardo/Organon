//! What do Model, Feature, and Plan contribute to a GraphFrame task?
//!
//! Name the graph model, declare a scalar graph density feature, and compile
//! an ordered Shell plan that computes PageRank and traverses the same
//! graph. Inspect the processing contract before submitting it, then
//! compare the declared outputs with the actual job receipt.
//!
//! Run with `cargo run -p gds --example taskframe_shell_model_feature_plan`.

#[path = "support/taskframe.rs"]
mod lesson;

use gds::collections::graphframe::{
    validate_graph_feature_grammar, GraphAutomationProfile, GraphFeatureCardinality,
    GraphFeatureGrammarExpr, GraphFeatureGrammarForm, GraphFeatureRule, GraphFeatureStratum,
    GraphFeatureValueType, GraphFrame, GraphModelExpr, GraphPlanExpr, GraphTaskDaemon,
    GraphTaskDaemonRoute, GraphTaskRuntimeProfile,
};
use gds::shell::{ShellComponentMode, ShellProcedureResult};
use gds::task::{concurrency::TerminationFlag, job::TaskJobState};

fn main() -> lesson::ExampleResult {
    let projected = lesson::chain()?;
    let source = projected
        .mapped_node_id("seed")
        .ok_or("missing traversal source")?;
    let store = projected.store();
    let plan = GraphFrame::from_store(store.clone())?
        .plan()
        .push_expr(GraphModelExpr::new("chain-model"))
        .push_expr(GraphFeatureGrammarExpr::new("chain-features").with_version("v1"))
        .push_expr(GraphPlanExpr::new("rank-and-traverse"))
        .call("pagerank", ShellComponentMode::Stream)
        .procedure(lesson::bfs(source));
    let grammar = validate_graph_feature_grammar(
        GraphFeatureGrammarForm::new("chain-features", "v1").with_feature_rule(
            GraphFeatureRule::new(
                GraphFeatureStratum::Graph,
                "density",
                GraphFeatureValueType::Scalar,
                true,
                GraphFeatureCardinality::One,
            ),
        ),
    )?;
    let contract = plan.compile_agent_processing_contract(
        &grammar,
        GraphAutomationProfile::AgentAnalytics,
        1,
    )?;
    assert_eq!(contract.daemon_route(), GraphTaskDaemonRoute::Algorithm);
    let task = contract.task_frame();
    let calls: Vec<_> = task
        .program()
        .program()
        .calls()
        .iter()
        .map(|call| call.component.as_str())
        .collect();
    assert_eq!(
        calls,
        [
            "gds.algorithms.centrality.pagerank",
            "gds.algorithms.pathfinding.bfs"
        ]
    );
    let mut summary = format!(
        "Model: chain-model\nFeature grammar: chain-features v1, scalar Graph.density\nPlan: rank-and-traverse\nShell calls: {}\nTask return contract: {:?}\n",
        calls.join(" → "), task.return_contract().outputs()
    );
    let profile = GraphTaskRuntimeProfile::Analytics;
    let runtime = profile.runtime_bundle(store);
    let job = GraphTaskDaemon::new().run_with_runtime_profile(
        contract.into_task_daemon_submission(lesson::OWNER),
        &runtime,
        profile,
        TerminationFlag::running_true(),
    )?;
    assert_eq!(job.state(), TaskJobState::Succeeded, "{:?}", job.error());
    let output = job.output().ok_or("missing Task output")?;
    let [ranking, traversal] = output.invocations() else {
        return Err("expected two Shell results".into());
    };
    let (ShellProcedureResult::PageRankStream(ranks), ShellProcedureResult::BfsStream(paths)) =
        (ranking.result(), traversal.result())
    else {
        return Err("expected PageRank and BFS streams".into());
    };
    assert_eq!(ranks.len(), 3);
    assert_eq!(paths.len(), 3);
    assert_eq!(paths.last().ok_or("missing final BFS row")?.cost, 2.0);
    summary.push_str(&format!(
        "Task outcome: {:?}\nObserved return: {} PageRank scores and {} BFS rows\n",
        job.state(),
        ranks.len(),
        paths.len()
    ));
    print!("{summary}");
    let folder = "task/workbench/taskframe_shell_model_feature_plan";
    lesson::fixture(folder, "00-frame-summary.txt", &summary)?;
    lesson::fixture(folder, "README.txt", "Run taskframe_shell_model_feature_plan to inspect the GraphFrame Model, Feature grammar, and Plan and compare its return contract with the PageRank and BFS rows returned by TaskDaemon.\n")
}
