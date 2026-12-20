//! The root of application execution. Its input is a graph program. Its
//! output is the determined intent or the task that carries that intent.
//! The enclosing server owns the request, lifecycle and return judgment.

use crate::collections::graphframe::{GraphExecutionIntent, GraphFrame, GraphProcedureExpr};
use crate::shell::OculusPipeline;
use crate::task::frame::TaskFrame;
use crate::types::catalog::GraphCatalog;

/// Typed instructions for graph work in one application.
/// Only a ConstituteTask instruction supplies a task concurrency.
pub(super) struct GraphProgram {
    pub name: String,
    pub procedures: Vec<GraphProcedureExpr>,
    pub output: Option<String>,
    pub task_concurrency: Option<usize>,
    pub oculus: Option<OculusPipeline>,
}

/// Execution Intent has exactly one owner. Graph-only work retains the
/// intent directly. For a workflow the intent is the TaskFrame's program.
enum GraphWork {
    Intent(GraphExecutionIntent),
    Task(TaskFrame<GraphExecutionIntent>),
}

/// The server can also execute an application without any graph work.
pub struct AppFrame {
    graph: Option<(String, GraphWork)>,
}

impl AppFrame {
    /// Resolve a graph once, even when several instructions refer to it.
    pub(super) fn from_program(
        graph: Option<GraphProgram>,
        catalog: &dyn GraphCatalog,
    ) -> Result<Self, String> {
        let Some(graph) = graph else {
            return Ok(Self { graph: None });
        };
        let store = catalog
            .get(&graph.name)
            .ok_or_else(|| format!("graph `{}` was not found for FormVM", graph.name))?;
        let mut plan = GraphFrame::from_store(store)
            .map_err(|error| format!("GraphFrame determination failed: {error}"))?
            .plan();
        if let Some(pipeline) = graph.oculus {
            plan = plan.with_oculus(pipeline);
        }
        for procedure in graph.procedures {
            plan = plan.procedure(procedure);
        }
        if let Some(name) = graph.output {
            plan = plan.persist_as(name);
        }

        let intent = plan
            .compile_execution_intent()
            .map_err(|error| format!("GraphFrame plan compilation failed: {error}"))?;
        let work = match graph.task_concurrency {
            None => GraphWork::Intent(intent),
            Some(concurrency) => GraphWork::Task(
                intent
                    .into_task_frame(concurrency)
                    .map_err(|error| format!("GraphFrame task constitution failed: {error}"))?,
            ),
        };
        Ok(Self {
            graph: Some((graph.name, work)),
        })
    }

    pub fn graph_name(&self) -> Option<&str> {
        self.graph.as_ref().map(|(name, _)| name.as_str())
    }

    /// The exact snapshot and Shell plan which will be used for execution.
    pub fn graph_intent(&self) -> Option<&GraphExecutionIntent> {
        let (_, work) = self.graph.as_ref()?;
        match work {
            GraphWork::Intent(intent) => Some(intent),
            GraphWork::Task(task) => Some(task.program()),
        }
    }

    pub fn task_frame(&self) -> Option<&TaskFrame<GraphExecutionIntent>> {
        let (_, work) = self.graph.as_ref()?;
        match work {
            GraphWork::Intent(_) => None,
            GraphWork::Task(task) => Some(task),
        }
    }

    /// Release the inspected workflow for submission exactly once.
    pub(super) fn take_task(&mut self) -> Option<TaskFrame<GraphExecutionIntent>> {
        match self.graph.take()? {
            (_, GraphWork::Task(task)) => Some(task),
            graph => {
                self.graph = Some(graph);
                None
            }
        }
    }
}
