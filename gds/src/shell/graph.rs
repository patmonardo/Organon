//! The graph of Shell calls in one TaskFrame. Node IDs are the original
//! operator indices. An edge points from a consumer to its prerequisite,
//! following Dataset's Graph convention.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::{OculusPipeline, ShellCall, ShellComponent, ShellPlan};
use crate::collections::dataset::core::graph::{DagError, Graph};
use crate::projection::eval::algorithm::ExecutionMode;

/// Direction of a pipeline operation. Ordinary algorithms carry neither.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PipelineIntension {
    Analytic,
    Synthetic,
}

impl PipelineIntension {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Analytic => "analytic",
            Self::Synthetic => "synthetic",
        }
    }
}

/// Named returns that another call in the same job may require.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum PipelineObject {
    DatasetArtifact(String),
    Model { family: String, name: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PipelineNode {
    pub component: ShellComponent,
    pub inputs: Vec<PipelineObject>,
    pub output: Option<PipelineObject>,
}

impl PipelineNode {
    fn from_call(call: &ShellCall, oculus: Option<&OculusPipeline>) -> Self {
        let mut node = Self {
            component: call.component(),
            inputs: Vec::new(),
            output: None,
        };
        match node.component.intension() {
            Some(PipelineIntension::Analytic) => {
                // A workflow name alone cannot establish a Concept or an
                // artifact dependency. Shell preflight checks the binding.
                if let Some(spec) = call.component().graph_workflow() {
                    node.output = Some(PipelineObject::DatasetArtifact(spec.output.into()));
                } else if let Some(request) = oculus.and_then(|pipeline| pipeline.request_for(call))
                {
                    node.inputs = request
                        .input_artifact_ids
                        .iter()
                        .cloned()
                        .map(PipelineObject::DatasetArtifact)
                        .collect();
                    node.output = request
                        .output_artifact_id
                        .clone()
                        .map(PipelineObject::DatasetArtifact);
                }
            }
            Some(PipelineIntension::Synthetic) => {
                let Some(name) = call
                    .config()
                    .get("modelName")
                    .and_then(|v| v.as_str())
                    .filter(|name| !name.trim().is_empty())
                else {
                    return node;
                };
                let (family, _) = call
                    .component()
                    .name()
                    .split_once('.')
                    .expect("named GML operation");
                let model = PipelineObject::Model {
                    family: family.into(),
                    name: name.into(),
                };
                if call.mode() == ExecutionMode::Train {
                    node.output = Some(model);
                } else if !call.config().contains_key("modelUser") {
                    // Explicitly scoped lookups are external to this job.
                    node.inputs.push(model);
                }
            }
            None => {}
        }
        node
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PipelineGraphError {
    #[error("invalid {component} call: {message}")]
    Workflow {
        component: &'static str,
        message: String,
    },
    #[error("Shell calls {first} and {second} both produce {object:?}")]
    DuplicateProducer {
        object: PipelineObject,
        first: usize,
        second: usize,
    },
    #[error("cyclic Shell dependencies: {0}")]
    Cycle(#[from] DagError<usize>),
}

/// One graph per executable intent. The shared binding contains the typed
/// inputs only. Each run creates its own Dataset for admitted returns.
#[derive(Clone)]
pub struct PipelineGraph {
    nodes: Vec<PipelineNode>,
    dependencies: Graph<usize>,
    order: Vec<usize>,
    pub(super) oculus: Option<Arc<OculusPipeline>>,
}

impl PipelineGraph {
    pub(crate) fn compile(
        plan: &ShellPlan,
        oculus: Option<Arc<OculusPipeline>>,
    ) -> Result<Self, PipelineGraphError> {
        // Reject malformed queries at preview time without reading graph rows.
        for call in plan.calls() {
            if let Some(spec) = call.component().graph_workflow() {
                (spec.prepare)(call.config()).map_err(|message| PipelineGraphError::Workflow {
                    component: spec.name,
                    message,
                })?;
            }
        }
        let nodes: Vec<_> = plan
            .calls()
            .iter()
            .map(|call| PipelineNode::from_call(call, oculus.as_deref()))
            .collect();
        let mut producers = BTreeMap::new();
        let mut dependencies = Graph::new();
        for (index, node) in nodes.iter().enumerate() {
            dependencies.add_node(index);
            if let Some(object) = &node.output {
                if let Some(first) = producers.insert(object, index) {
                    return Err(PipelineGraphError::DuplicateProducer {
                        object: object.clone(),
                        first,
                        second: index,
                    });
                }
            }
        }

        let mut last_mutation = None;
        for (index, node) in nodes.iter().enumerate() {
            for input in &node.inputs {
                if let Some(&source) = producers.get(input) {
                    dependencies.add_edge(index, source)?;
                }
            }
            // Preserve the exact graph version each call was written against.
            // No call may cross a mutation or a persistent write.
            if let Some(previous) = last_mutation {
                dependencies.add_edge(index, previous)?;
            }
            if plan.calls()[index].mode().is_mutating() {
                for prior in last_mutation.map_or(0, |i| i + 1)..index {
                    dependencies.add_edge(index, prior)?;
                }
                last_mutation = Some(index);
            }
        }
        // Equal ranks break ties by the original call index.
        let order = dependencies.order_by(&BTreeMap::new());
        Ok(Self {
            nodes,
            dependencies,
            order,
            oculus,
        })
    }

    pub fn nodes(&self) -> &[PipelineNode] {
        &self.nodes
    }

    pub fn dependencies(&self) -> &Graph<usize> {
        &self.dependencies
    }

    pub fn execution_order(&self) -> &[usize] {
        &self.order
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::projection::eval::algorithm::ExecutionMode::{MutateNodeProperty, Stream, Train};

    fn train() -> ShellCall {
        ShellCall::new("node_classification.train", Train)
            .unwrap()
            .with("pipeline", "clusters")
            .with("modelName", "groups")
    }

    fn predict() -> ShellCall {
        ShellCall::new("node_classification.predict", Stream)
            .unwrap()
            .with("modelName", "groups")
    }

    #[test]
    fn two_predictions_share_one_synthetic_model() {
        let plan = ShellPlan::new()
            .push(predict())
            .push(predict())
            .push(train());
        let graph = PipelineGraph::compile(&plan, None).unwrap();
        assert_eq!(
            graph.nodes()[2].component.intension(),
            Some(PipelineIntension::Synthetic)
        );
        assert_eq!(graph.dependencies().edges(), [(0, 2), (1, 2)]);
        assert_eq!(graph.execution_order(), [2, 0, 1]);
    }

    #[test]
    fn external_models_and_different_families_do_not_create_dependencies() {
        let plan = ShellPlan::new()
            .push(predict().with("modelUser", "another-owner"))
            .push(
                ShellCall::new("node_regression.predict", Stream)
                    .unwrap()
                    .with("modelName", "groups"),
            )
            .push(train());
        let graph = PipelineGraph::compile(&plan, None).unwrap();
        assert!(graph.dependencies().edges().is_empty());
        assert_eq!(graph.execution_order(), [0, 1, 2]);
    }

    #[test]
    fn ambiguous_producers_and_dependencies_across_graph_mutations_are_invalid() {
        let duplicate = ShellPlan::new().push(train()).push(train());
        assert!(matches!(
            PipelineGraph::compile(&duplicate, None),
            Err(PipelineGraphError::DuplicateProducer {
                first: 0,
                second: 1,
                ..
            })
        ));
        let crossing = ShellPlan::new()
            .push(predict())
            .push(ShellCall::new("pagerank", MutateNodeProperty).unwrap())
            .push(train());
        assert!(matches!(
            PipelineGraph::compile(&crossing, None),
            Err(PipelineGraphError::Cycle(_))
        ));
    }
}
