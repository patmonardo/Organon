//! Spanning Tree Storage Runtime - Graph Data Access and Algorithm Orchestration
//!
//! **Translation Source**: `org.neo4j.gds.spanningtree.Prim` (algorithm orchestration)
//!
//! This module implements the "Gross pole" for spanning tree algorithms,
//! handling persistent data access and orchestrating the Prim's algorithm execution.

use super::{SpanningTree, SpanningTreeComputationRuntime};
use crate::projection::eval::algorithm::AlgorithmError;
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::ProgressTracker;
use crate::types::graph::Graph;
use crate::types::graph::MappedNodeId;

/// Spanning Tree Storage Runtime
///
/// **Translation Source**: `org.neo4j.gds.spanningtree.Prim`
///
/// Implements the "Gross pole" for spanning tree algorithms, handling:
/// - Graph data access and neighbor iteration
/// - Algorithm orchestration and execution
/// - Result construction and validation
pub struct SpanningTreeStorageRuntime {
    /// Start node for the spanning tree
    pub start_node_id: MappedNodeId,

    /// Whether to compute minimum (true) or maximum (false) spanning tree
    pub compute_minimum: bool,

    /// Concurrency level
    pub concurrency: usize,
}

impl SpanningTreeStorageRuntime {
    /// Creates a new SpanningTreeStorageRuntime.
    ///
    /// # Arguments
    ///
    /// * `start_node_id` - Starting node for the spanning tree
    /// * `compute_minimum` - Whether to compute minimum (true) or maximum (false) spanning tree
    /// * `concurrency` - Concurrency level
    ///
    /// # Returns
    ///
    /// A new `SpanningTreeStorageRuntime` instance.
    pub fn new(start_node_id: MappedNodeId, compute_minimum: bool, concurrency: usize) -> Self {
        Self {
            start_node_id,
            compute_minimum,
            concurrency,
        }
    }

    /// Compute the spanning tree using Prim's algorithm.
    ///
    /// **Translation Source**: `org.neo4j.gds.spanningtree.Prim.compute()`
    ///
    /// This method orchestrates the Prim's algorithm, handling graph access and progress tracking,
    /// while delegating all state management to the computation runtime.
    ///
    /// # Arguments
    ///
    /// * `computation` - Mutable reference to the computation runtime for state management
    /// * `graph` - Optional graph interface for neighbor access
    /// * `direction` - Traversal direction (0=outgoing, 1=incoming, 2=undirected)
    /// * `progress_tracker` - Progress tracking interface
    ///
    /// # Returns
    ///
    /// A `Result` containing the `SpanningTree` or an error.
    pub fn compute_spanning_tree(
        &self,
        computation: &mut SpanningTreeComputationRuntime,
        graph: Option<&dyn Graph>,
        direction: u8,
        progress_tracker: &mut dyn ProgressTracker,
    ) -> Result<SpanningTree, AlgorithmError> {
        self.compute_spanning_tree_with_termination(
            computation,
            graph,
            direction,
            progress_tracker,
            &TerminationFlag::running_true(),
        )
    }

    /// Compute the spanning tree using Prim's algorithm with request termination support.
    pub fn compute_spanning_tree_with_termination(
        &self,
        computation: &mut SpanningTreeComputationRuntime,
        graph: Option<&dyn Graph>,
        direction: u8,
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<SpanningTree, AlgorithmError> {
        let node_count = graph.map(|g| g.node_count()).unwrap_or(0);
        let progress_volume = graph.map(|g| g.relationship_count()).unwrap_or(node_count);

        progress_tracker.begin_subtask_with_volume(progress_volume);

        let result = self.compute_spanning_tree_with_context(
            computation,
            graph,
            direction,
            progress_tracker,
            termination,
        );

        match result {
            Ok(result) => {
                progress_tracker.end_subtask();
                Ok(result)
            }
            Err(e) => {
                progress_tracker.end_subtask_with_failure();
                Err(e)
            }
        }
    }

    /// Compute the spanning tree within a caller-owned progress lifecycle.
    pub fn compute_spanning_tree_with_context(
        &self,
        computation: &mut SpanningTreeComputationRuntime,
        graph: Option<&dyn Graph>,
        direction: u8,
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<SpanningTree, AlgorithmError> {
        Self::ensure_running(termination)?;
        let node_count = graph.map(|graph| graph.node_count()).unwrap_or(0);
        if node_count == 0 {
            return Ok(computation.build_result(0));
        }

        self.validate(node_count)?;
        computation.initialize(self.start_node_id);

        while !computation.is_queue_empty() {
            Self::ensure_running(termination)?;
            let (current_node, current_cost) = match computation.pop_from_queue() {
                Some(entry) => entry,
                None => break,
            };

            if computation.is_visited(current_node) {
                continue;
            }

            computation.mark_visited(current_node, current_cost);

            if let Some(graph) = graph {
                let neighbors =
                    self.get_neighbors_from_graph(graph, current_node, direction, termination)?;
                progress_tracker.log_progress(neighbors.len());
                for (neighbor, weight) in neighbors {
                    Self::ensure_running(termination)?;
                    Self::validate_node_in_graph(neighbor, node_count, "neighbor")?;
                    Self::validate_edge_weight(current_node, neighbor, weight)?;

                    if computation.is_visited(neighbor) {
                        continue;
                    }

                    let transformed_weight = computation.transform_weight(weight);
                    let current_parent = computation.parent(neighbor);
                    let current_cost_to_parent = computation.cost_to_parent(neighbor);

                    if current_parent.is_none() {
                        computation.add_to_queue(neighbor, transformed_weight, current_node);
                    } else if transformed_weight < current_cost_to_parent {
                        computation.update_cost(neighbor, transformed_weight, current_node);
                    }
                }
            }
        }

        Self::ensure_running(termination)?;
        Ok(computation.build_result(node_count))
    }

    /// Compute the spanning tree using a bound Graph (neighbor streaming via relationship cursors).
    pub fn compute_spanning_tree_with_graph(
        &self,
        graph: &dyn Graph,
        direction: u8,
        progress_tracker: &mut dyn ProgressTracker,
    ) -> Result<SpanningTree, AlgorithmError> {
        self.compute_spanning_tree_with_graph_and_termination(
            graph,
            direction,
            progress_tracker,
            &TerminationFlag::running_true(),
        )
    }

    /// Compute the spanning tree using a bound Graph and request termination support.
    pub fn compute_spanning_tree_with_graph_and_termination(
        &self,
        graph: &dyn Graph,
        direction: u8,
        progress_tracker: &mut dyn ProgressTracker,
        termination: &TerminationFlag,
    ) -> Result<SpanningTree, AlgorithmError> {
        let node_count = graph.node_count();

        // Create computation runtime for this operation
        let mut computation = SpanningTreeComputationRuntime::new(
            self.start_node_id,
            self.compute_minimum,
            node_count,
            self.concurrency,
        );

        self.compute_spanning_tree_with_termination(
            &mut computation,
            Some(graph),
            direction,
            progress_tracker,
            termination,
        )
    }

    /// Neighbor retrieval backed by Graph::stream_relationships (outgoing edges), with numeric fallback.
    fn get_neighbors_from_graph(
        &self,
        graph: &dyn Graph,
        node_id: MappedNodeId,
        direction: u8,
        termination: &TerminationFlag,
    ) -> Result<Vec<(MappedNodeId, f64)>, AlgorithmError> {
        let fallback: f64 = 1.0;
        let mut out = Vec::new();

        match direction {
            1 => {
                for cursor in graph.stream_inverse_relationships_weighted(node_id, fallback) {
                    Self::ensure_running(termination)?;
                    out.push((cursor.source_id(), cursor.weight()));
                }
            }
            2 => {
                for cursor in graph.stream_relationships_weighted(node_id, fallback) {
                    Self::ensure_running(termination)?;
                    out.push((cursor.target_id(), cursor.weight()));
                }
                for cursor in graph.stream_inverse_relationships_weighted(node_id, fallback) {
                    Self::ensure_running(termination)?;
                    out.push((cursor.source_id(), cursor.weight()));
                }
            }
            _ => {
                for cursor in graph.stream_relationships_weighted(node_id, fallback) {
                    Self::ensure_running(termination)?;
                    out.push((cursor.target_id(), cursor.weight()));
                }
            }
        }

        Ok(out)
    }

    /// Get neighbors of a node (mock implementation for testing).
    ///
    /// # Arguments
    ///
    /// * `node_id` - Node ID to get neighbors for
    ///
    /// # Returns
    ///
    /// A vector of (neighbor_id, weight) pairs.
    pub fn get_neighbors(&self, node_id: MappedNodeId) -> Vec<(MappedNodeId, f64)> {
        // Mock implementation for testing
        // In a real implementation, this would access the graph store
        let neighbors = match node_id.get() {
            0 => vec![(1, 1.0), (2, 2.0), (3, 1.5)],
            1 => vec![(0, 1.0), (2, 1.5), (3, 2.5)],
            2 => vec![(0, 2.0), (1, 1.5), (3, 1.0)],
            3 => vec![(0, 1.5), (1, 2.5), (2, 1.0)],
            _ => vec![],
        };
        neighbors
            .into_iter()
            .map(|(id, weight)| (MappedNodeId::new(id), weight))
            .collect()
    }

    /// Compute spanning tree with mock graph data.
    ///
    /// # Arguments
    ///
    /// * `node_count` - Total number of nodes in the graph
    ///
    /// # Returns
    ///
    /// A `Result` containing the `SpanningTree` or an error.
    /// Compute spanning tree with mock graph data (for testing).
    ///
    /// # Arguments
    ///
    /// * `node_count` - Total number of nodes in the graph
    ///
    /// # Returns
    ///
    /// A `Result` containing the `SpanningTree` or an error.
    pub fn compute_spanning_tree_mock(
        &self,
        node_count: usize,
        progress_tracker: &mut dyn ProgressTracker,
    ) -> Result<SpanningTree, AlgorithmError> {
        progress_tracker.begin_subtask_with_volume(node_count);

        let result = (|| {
            if node_count == 0 {
                return Ok(SpanningTree::new(
                    self.start_node_id,
                    0,
                    0,
                    Vec::new(),
                    Vec::new(),
                    0.0,
                ));
            }

            self.validate(node_count)?;

            let mut computation = SpanningTreeComputationRuntime::new(
                self.start_node_id,
                self.compute_minimum,
                node_count,
                self.concurrency,
            );
            computation.initialize(self.start_node_id);

            while !computation.is_queue_empty() {
                let (current_node, current_cost) = match computation.pop_from_queue() {
                    Some(entry) => entry,
                    None => break,
                };

                if computation.is_visited(current_node) {
                    continue;
                }

                computation.mark_visited(current_node, current_cost);
                progress_tracker.log_progress(1);

                for (neighbor, weight) in self.get_neighbors(current_node) {
                    if neighbor.to_usize().is_none_or(|index| index >= node_count) {
                        continue;
                    }
                    Self::validate_node_in_graph(neighbor, node_count, "neighbor")?;
                    Self::validate_edge_weight(current_node, neighbor, weight)?;

                    if computation.is_visited(neighbor) {
                        continue;
                    }

                    let transformed_weight = computation.transform_weight(weight);
                    let current_parent = computation.parent(neighbor);
                    let current_cost_to_parent = computation.cost_to_parent(neighbor);

                    if current_parent.is_none() {
                        computation.add_to_queue(neighbor, transformed_weight, current_node);
                    } else if transformed_weight < current_cost_to_parent {
                        computation.update_cost(neighbor, transformed_weight, current_node);
                    }
                }
            }

            Ok(computation.build_result(node_count))
        })();

        match result {
            Ok(value) => {
                progress_tracker.end_subtask();
                Ok(value)
            }
            Err(error) => {
                progress_tracker.end_subtask_with_failure();
                Err(error)
            }
        }
    }

    fn validate(&self, node_count: usize) -> Result<(), AlgorithmError> {
        if self.concurrency == 0 {
            return Err(AlgorithmError::InvalidGraph(
                "Spanning tree requires concurrency > 0".to_string(),
            ));
        }
        Self::validate_node_in_graph(self.start_node_id, node_count, "start")
    }

    fn validate_node_in_graph(
        node_id: MappedNodeId,
        node_count: usize,
        role: &str,
    ) -> Result<(), AlgorithmError> {
        if node_id.to_usize().is_none_or(|index| index >= node_count) {
            return Err(AlgorithmError::InvalidGraph(format!(
                "{role} node id out of range: {node_id} (node_count={node_count})"
            )));
        }
        Ok(())
    }

    fn validate_edge_weight(
        source_node: MappedNodeId,
        target_node: MappedNodeId,
        weight: f64,
    ) -> Result<(), AlgorithmError> {
        if !weight.is_finite() {
            return Err(AlgorithmError::InvalidGraph(format!(
                "Spanning tree requires finite edge weights; edge {source_node}->{target_node} has weight {weight}"
            )));
        }
        Ok(())
    }

    fn ensure_running(termination: &TerminationFlag) -> Result<(), AlgorithmError> {
        if !termination.running() {
            return Err(AlgorithmError::Execution(
                "Spanning tree computation terminated".to_string(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mapped(id: u64) -> MappedNodeId {
        MappedNodeId::new(id)
    }
    use crate::task::progress::{NoopProgressTracker, TaskProgressTracker, Tasks};

    #[test]
    fn context_computation_honors_pre_terminated_request() {
        let runtime = SpanningTreeStorageRuntime::new(mapped(0), true, 1);
        let mut computation = SpanningTreeComputationRuntime::new(mapped(0), true, 0, 1);
        let mut progress_tracker = NoopProgressTracker;
        let termination = TerminationFlag::stop_running();

        let error = runtime
            .compute_spanning_tree_with_context(
                &mut computation,
                None,
                2,
                &mut progress_tracker,
                &termination,
            )
            .unwrap_err();

        assert!(error.to_string().contains("terminated"));
    }

    #[test]
    fn test_storage_runtime_creation() {
        let runtime = SpanningTreeStorageRuntime::new(mapped(0), true, 1);

        assert_eq!(runtime.start_node_id, mapped(0));
        assert!(runtime.compute_minimum);
        assert_eq!(runtime.concurrency, 1);
    }

    #[test]
    fn test_storage_runtime_minimum_spanning_tree() {
        let runtime = SpanningTreeStorageRuntime::new(mapped(0), true, 1);
        let mut progress_tracker =
            TaskProgressTracker::new(Tasks::leaf_with_volume("spanning_tree".to_string(), 0));
        let result = runtime
            .compute_spanning_tree_mock(4, &mut progress_tracker)
            .unwrap();

        // Verify basic properties
        assert_eq!(result.head(mapped(0)), mapped(0));
        assert_eq!(result.effective_node_count(), 4);
        assert_eq!(result.total_weight(), 3.5);

        // Verify tree structure (all nodes should be connected)
        assert_eq!(result.parent(mapped(0)), None); // Root has no parent
        assert!(result.parent(mapped(1)).is_some()); // Other nodes have parents
        assert!(result.parent(mapped(2)).is_some());
        assert!(result.parent(mapped(3)).is_some());
    }

    #[test]
    fn test_storage_runtime_maximum_spanning_tree() {
        let runtime = SpanningTreeStorageRuntime::new(mapped(0), false, 1);
        let mut progress_tracker =
            TaskProgressTracker::new(Tasks::leaf_with_volume("spanning_tree".to_string(), 0));
        let result = runtime
            .compute_spanning_tree_mock(4, &mut progress_tracker)
            .unwrap();

        // Verify basic properties
        assert_eq!(result.head(mapped(0)), mapped(0));
        assert_eq!(result.effective_node_count(), 4);
        assert_eq!(result.total_weight(), 6.0);

        // Verify tree structure
        assert_eq!(result.parent(mapped(0)), None); // Root has no parent
        assert!(result.parent(mapped(1)).is_some()); // Other nodes have parents
        assert!(result.parent(mapped(2)).is_some());
        assert!(result.parent(mapped(3)).is_some());
    }

    #[test]
    fn test_storage_runtime_different_start_nodes() {
        let runtime1 = SpanningTreeStorageRuntime::new(mapped(0), true, 1);
        let runtime2 = SpanningTreeStorageRuntime::new(mapped(1), true, 1);

        let mut progress_tracker1 =
            TaskProgressTracker::new(Tasks::leaf_with_volume("spanning_tree".to_string(), 0));
        let mut progress_tracker2 =
            TaskProgressTracker::new(Tasks::leaf_with_volume("spanning_tree".to_string(), 0));
        let result1 = runtime1
            .compute_spanning_tree_mock(4, &mut progress_tracker1)
            .unwrap();
        let result2 = runtime2
            .compute_spanning_tree_mock(4, &mut progress_tracker2)
            .unwrap();

        // Both should produce valid spanning trees
        assert_eq!(result1.effective_node_count(), 4);
        assert_eq!(result2.effective_node_count(), 4);

        // Different start nodes should produce different trees
        assert_eq!(result1.head(mapped(0)), mapped(0));
        assert_eq!(result2.head(mapped(1)), mapped(1));
    }

    #[test]
    fn test_storage_runtime_edge_iteration() {
        let runtime = SpanningTreeStorageRuntime::new(mapped(0), true, 1);
        let mut progress_tracker =
            TaskProgressTracker::new(Tasks::leaf_with_volume("spanning_tree".to_string(), 0));
        let result = runtime
            .compute_spanning_tree_mock(4, &mut progress_tracker)
            .unwrap();

        let mut edges = Vec::new();
        result.for_each_edge(|source, target, cost| {
            edges.push((source, target, cost));
            true
        });

        // Should have exactly 3 edges for a 4-node spanning tree
        assert_eq!(edges.len(), 3);

        // All edges should have positive costs
        for (_, _, cost) in &edges {
            assert!(*cost > 0.0);
        }
    }

    #[test]
    fn test_storage_runtime_empty_graph() {
        let runtime = SpanningTreeStorageRuntime::new(mapped(0), true, 1);

        // Mock empty graph
        let mut progress_tracker =
            TaskProgressTracker::new(Tasks::leaf_with_volume("spanning_tree".to_string(), 0));
        let result = runtime
            .compute_spanning_tree_mock(0, &mut progress_tracker)
            .unwrap();

        assert_eq!(result.effective_node_count(), 0);
        assert_eq!(result.total_weight(), 0.0);
    }

    #[test]
    fn test_storage_runtime_single_node() {
        let runtime = SpanningTreeStorageRuntime::new(mapped(0), true, 1);

        // Mock single node graph
        let mut progress_tracker =
            TaskProgressTracker::new(Tasks::leaf_with_volume("spanning_tree".to_string(), 0));
        let result = runtime
            .compute_spanning_tree_mock(1, &mut progress_tracker)
            .unwrap();

        assert_eq!(result.effective_node_count(), 1);
        assert_eq!(result.total_weight(), 0.0);
        assert_eq!(result.parent(mapped(0)), None); // Root has no parent
    }

    #[test]
    fn test_storage_rejects_invalid_contracts() {
        assert!(matches!(
            SpanningTreeStorageRuntime::new(mapped(4), true, 1).validate(4),
            Err(AlgorithmError::InvalidGraph(_))
        ));
        assert!(matches!(
            SpanningTreeStorageRuntime::new(mapped(0), true, 0).validate(4),
            Err(AlgorithmError::InvalidGraph(_))
        ));
        assert!(
            SpanningTreeStorageRuntime::validate_edge_weight(mapped(0), mapped(1), 1.0).is_ok()
        );
        assert!(
            SpanningTreeStorageRuntime::validate_edge_weight(mapped(0), mapped(1), -1.0).is_ok()
        );
        assert!(
            SpanningTreeStorageRuntime::validate_edge_weight(mapped(0), mapped(1), f64::NAN)
                .is_err()
        );
        assert!(SpanningTreeStorageRuntime::validate_edge_weight(
            mapped(0),
            mapped(1),
            f64::INFINITY
        )
        .is_err());
    }
}
