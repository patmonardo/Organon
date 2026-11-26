//! Grow a connected, k-limited tree from a mapped root.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use super::spec::KSpanningTreeResult;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::task::concurrency::TerminationFlag;
use crate::types::graph::MappedNodeId;

#[derive(Debug)]
struct EdgeCandidate {
    node: MappedNodeId,
    parent: Option<MappedNodeId>,
    cost: f64,
    priority: f64,
}

impl Ord for EdgeCandidate {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .priority
            .total_cmp(&self.priority)
            .then_with(|| other.node.cmp(&self.node))
            .then_with(|| other.parent.cmp(&self.parent))
    }
}

impl PartialOrd for EdgeCandidate {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for EdgeCandidate {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for EdgeCandidate {}

pub struct KSpanningTreeComputationRuntime {
    node_count: usize,
}

impl KSpanningTreeComputationRuntime {
    pub fn new(node_count: usize) -> Self {
        Self { node_count }
    }

    /// Visit up to k nodes, always extending the current tree from its frontier.
    pub fn compute<Neighbors>(
        &self,
        root: MappedNodeId,
        k: usize,
        is_min: bool,
        get_neighbors: impl Fn(MappedNodeId) -> Neighbors,
        termination: &TerminationFlag,
    ) -> Result<KSpanningTreeResult, AlgorithmError>
    where
        Neighbors: IntoIterator<Item = (MappedNodeId, f64)>,
    {
        let mut result = KSpanningTreeResult {
            parent: vec![None; self.node_count],
            cost_to_parent: vec![-1.0; self.node_count],
            total_cost: 0.0,
            root,
            node_count: 0,
        };
        if self.node_count == 0 || k == 0 {
            return Ok(result);
        }

        let mut included = vec![false; self.node_count];
        let mut frontier = BinaryHeap::from([EdgeCandidate {
            node: root,
            parent: None,
            cost: 0.0,
            priority: 0.0,
        }]);
        while let Some(edge) = frontier.pop() {
            if !termination.running() {
                return Err(AlgorithmError::Execution(
                    "K-spanning tree computation terminated".into(),
                ));
            }
            let index = edge
                .node
                .to_usize()
                .filter(|&index| index < self.node_count)
                .ok_or_else(|| {
                    AlgorithmError::InvalidGraph(format!(
                        "K-spanning tree node {} out of range",
                        edge.node
                    ))
                })?;
            if included[index] {
                continue;
            }
            included[index] = true;
            result.parent[index] = edge.parent;
            result.cost_to_parent[index] = edge.cost;
            result.total_cost += edge.cost;
            result.node_count += 1;
            if result.node_count == k {
                break;
            }

            for (node, cost) in get_neighbors(edge.node) {
                frontier.push(EdgeCandidate {
                    node,
                    parent: Some(edge.node),
                    cost,
                    priority: if is_min { cost } else { -cost },
                });
            }
        }
        Ok(result)
    }
}
