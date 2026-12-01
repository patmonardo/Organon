//! Agent-facing TaskFrame controller.
//!
//! A TaskFrame is the Agent's commitment: an objective, a validated workflow of
//! stages, the program those stages run, and the return the work must produce.
//! It knows nothing of where its program came from; GraphFrame constitutes the
//! TaskFrames for graph work.

use crate::task::concurrency::Concurrency;
use crate::task::job::TaskJob;
use crate::task::spec::TaskMonitoringLevel;
use crate::task::spec::TaskSpec;
use crate::task::spec::TaskSpecError;
use crate::task::spec::TaskWorkflow;

pub use crate::task::spec::TaskObjectiveRef;
pub use crate::task::spec::TaskReturnContract;
pub use crate::task::spec::TaskReturnPolicy;

/// Agent policy used when constituting an objective intent as a TaskFrame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskFramePolicy {
    concurrency: Concurrency,
    monitoring_level: TaskMonitoringLevel,
}

impl TaskFramePolicy {
    pub fn new(concurrency: usize) -> Self {
        Self {
            concurrency: Concurrency::of(concurrency.max(1)),
            monitoring_level: TaskMonitoringLevel::Detailed,
        }
    }

    pub fn concurrency(&self) -> Concurrency {
        self.concurrency
    }

    pub fn monitoring_level(&self) -> TaskMonitoringLevel {
        self.monitoring_level
    }

    pub fn with_monitoring_level(mut self, monitoring_level: TaskMonitoringLevel) -> Self {
        self.monitoring_level = monitoring_level;
        self
    }
}

/// Agent-facing controller that constitutes objective intent as a Task workflow.
#[derive(Debug, Clone)]
pub struct TaskFrame<Program> {
    namespace: String,
    task_name: Option<String>,
    monitoring_level: Option<TaskMonitoringLevel>,
    objective: TaskObjectiveRef,
    workflow: TaskWorkflow,
    program: Program,
    return_contract: TaskReturnContract,
}

impl<Program> TaskFrame<Program> {
    pub fn new(
        namespace: impl Into<String>,
        objective: TaskObjectiveRef,
        workflow: TaskWorkflow,
        program: Program,
        return_contract: TaskReturnContract,
    ) -> Self {
        Self {
            namespace: namespace.into(),
            task_name: None,
            monitoring_level: None,
            objective,
            workflow,
            program,
            return_contract,
        }
    }

    pub fn namespace(&self) -> &str {
        &self.namespace
    }

    pub fn objective(&self) -> &TaskObjectiveRef {
        &self.objective
    }

    pub fn task_name(&self) -> Option<&str> {
        self.task_name.as_deref()
    }

    pub fn workflow(&self) -> &TaskWorkflow {
        &self.workflow
    }

    pub fn program(&self) -> &Program {
        &self.program
    }

    pub fn return_contract(&self) -> &TaskReturnContract {
        &self.return_contract
    }

    pub fn with_task_name(mut self, task_name: impl Into<String>) -> Self {
        self.task_name = Some(task_name.into());
        self
    }

    pub fn with_monitoring_level(mut self, monitoring_level: TaskMonitoringLevel) -> Self {
        self.monitoring_level = Some(monitoring_level);
        self
    }

    pub fn validate(&self) -> Result<(), TaskSpecError> {
        let spec = if let Some(task_name) = self.task_name.clone() {
            TaskSpec::with_named_control_contract(
                self.namespace.clone(),
                task_name,
                self.workflow.clone(),
                self.objective.clone(),
                self.return_contract.clone(),
            )
        } else {
            TaskSpec::with_control_contract(
                self.namespace.clone(),
                self.workflow.clone(),
                self.objective.clone(),
                self.return_contract.clone(),
            )
        }?;

        let _spec = if let Some(monitoring_level) = self.monitoring_level {
            spec.with_monitoring_level(monitoring_level)
        } else {
            spec
        };

        Ok(())
    }

    pub fn into_spec(self) -> Result<TaskSpec, TaskSpecError> {
        let Self {
            namespace,
            task_name,
            monitoring_level,
            objective,
            workflow,
            program: _,
            return_contract,
        } = self;

        let spec = if let Some(task_name) = task_name {
            TaskSpec::with_named_control_contract(
                namespace,
                task_name,
                workflow,
                objective,
                return_contract,
            )
        } else {
            TaskSpec::with_control_contract(namespace, workflow, objective, return_contract)
        }?;

        Ok(if let Some(monitoring_level) = monitoring_level {
            spec.with_monitoring_level(monitoring_level)
        } else {
            spec
        })
    }

    pub fn into_job(self, owner: impl Into<String>) -> Result<TaskJob<Program>, TaskSpecError> {
        let Self {
            namespace,
            task_name,
            monitoring_level,
            objective,
            workflow,
            program,
            return_contract,
        } = self;
        let spec = if let Some(task_name) = task_name {
            TaskSpec::with_named_control_contract(
                namespace,
                task_name,
                workflow,
                objective,
                return_contract,
            )?
        } else {
            TaskSpec::with_control_contract(namespace, workflow, objective, return_contract)?
        };
        let spec = if let Some(monitoring_level) = monitoring_level {
            spec.with_monitoring_level(monitoring_level)
        } else {
            spec
        };
        Ok(TaskJob::new(owner, spec, program))
    }
}

#[cfg(test)]
mod tests {
    use crate::task::concurrency::Concurrency;
    use crate::task::runtime::TaskStage;
    use crate::task::spec::TaskMonitoringLevel;
    use crate::task::spec::TaskSpecError;
    use crate::task::spec::TaskWorkflow;

    use super::TaskFrame;
    use super::TaskObjectiveRef;
    use super::TaskReturnContract;

    fn workflow(namespace: &str) -> TaskWorkflow {
        TaskWorkflow::new(vec![
            TaskStage::new(
                namespace.to_string(),
                "seed".to_string(),
                vec!["graphframe.view.compile".to_string()],
                1,
                Concurrency::of(1),
            )
            .with_inputs(vec!["graphstore".to_string()])
            .with_outputs(vec!["graphframe.seed".to_string()]),
            TaskStage::new(
                namespace.to_string(),
                "compute".to_string(),
                vec!["graphframe.procedure.pagerank".to_string()],
                1,
                Concurrency::of(1),
            )
            .with_inputs(vec!["graphframe.seed".to_string()])
            .with_outputs(vec!["pagerank.rows".to_string()]),
        ])
        .expect("workflow should be continuous")
    }

    #[test]
    fn controller_preserves_objective_workflow_program_and_return_contract() {
        let frame = TaskFrame::new(
            "graphframe",
            TaskObjectiveRef::new("graphstore", "social::selected-view"),
            workflow("graphframe"),
            "pagerank-program",
            TaskReturnContract::ephemeral(vec!["pagerank.rows".to_string()]),
        );

        assert_eq!(frame.namespace(), "graphframe");
        assert_eq!(frame.objective().source(), "graphstore");
        assert_eq!(frame.objective().identity(), "social::selected-view");
        assert_eq!(frame.workflow().len(), 2);
        assert_eq!(frame.program(), &"pagerank-program");
        assert_eq!(frame.return_contract().outputs(), &["pagerank.rows"]);
        assert!(!frame.return_contract().requires_persistence());
        assert!(frame.validate().is_ok());
    }

    #[test]
    fn controller_into_job_preserves_validated_spec_and_program() {
        let frame = TaskFrame::new(
            "graphframe",
            TaskObjectiveRef::new("graphstore", "social::selected-view"),
            workflow("graphframe"),
            "pagerank-program",
            TaskReturnContract::ephemeral(vec!["pagerank.rows".to_string()]),
        );

        let job = frame
            .into_job("organon")
            .expect("controller should validate");

        assert_eq!(job.owner(), "organon");
        assert_eq!(job.spec().namespace(), "graphframe");
        assert_eq!(job.spec().workflow().len(), 2);
        assert_eq!(job.spec().objective().identity(), "social::selected-view");
        assert_eq!(job.spec().return_contract().outputs(), &["pagerank.rows"]);
        assert_eq!(job.program(), &"pagerank-program");
        assert_eq!(job.spec().monitoring_level(), TaskMonitoringLevel::Basic);
    }

    #[test]
    fn controller_preserves_custom_task_name_in_job_spec() {
        let frame = TaskFrame::new(
            "graphframe",
            TaskObjectiveRef::new("graphstore", "social::selected-view"),
            workflow("graphframe"),
            "pagerank-program",
            TaskReturnContract::ephemeral(vec!["pagerank.rows".to_string()]),
        )
        .with_task_name("graphframe::shell::pagerank::stats");

        let job = frame
            .into_job("organon")
            .expect("controller should validate");

        assert_eq!(job.task_name(), "graphframe::shell::pagerank::stats");
    }

    #[test]
    fn controller_preserves_custom_monitoring_level_in_job_spec() {
        let frame = TaskFrame::new(
            "graphframe",
            TaskObjectiveRef::new("graphstore", "social::selected-view"),
            workflow("graphframe"),
            "pagerank-program",
            TaskReturnContract::ephemeral(vec!["pagerank.rows".to_string()]),
        )
        .with_monitoring_level(TaskMonitoringLevel::Detailed);

        let job = frame
            .into_job("organon")
            .expect("controller should validate");

        assert_eq!(job.spec().monitoring_level(), TaskMonitoringLevel::Detailed);
    }

    #[test]
    fn controller_rejects_a_workflow_from_another_namespace() {
        let frame = TaskFrame::new(
            "graphframe",
            TaskObjectiveRef::new("graphstore", "social::selected-view"),
            workflow("shell"),
            "pagerank-program",
            TaskReturnContract::ephemeral(vec!["pagerank.rows".to_string()]),
        );

        assert!(matches!(
            frame.validate(),
            Err(TaskSpecError::NamespaceMismatch { .. })
        ));
    }
}
