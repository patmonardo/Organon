//! Bridges Storage Runtime
//!
//! Bridges are defined on undirected graphs; this storage layer always builds an undirected
//! graph view from the GraphStore and exposes a neighbor callback.

use crate::projection::eval::algorithm::AlgorithmError;
use crate::projection::{Orientation, RelationshipType};
use crate::task::concurrency::{TerminatedException, TerminationFlag};
use crate::types::graph::Graph;
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use std::collections::HashSet;
use std::sync::Arc;

use super::{Bridge, BridgesComputationResult, BridgesComputationRuntime};

pub struct BridgesStorageRuntime<'a, G: GraphStoreRead + ?Sized> {
    graph_store: &'a G,
    graph: Arc<dyn Graph>,
}

impl<'a, G: GraphStoreRead + ?Sized> BridgesStorageRuntime<'a, G> {
    pub fn new(graph_store: &'a G) -> Result<Self, AlgorithmError> {
        Self::with_relationship_types(graph_store, &HashSet::new())
    }

    pub fn with_relationship_types(
        graph_store: &'a G,
        rel_types: &HashSet<RelationshipType>,
    ) -> Result<Self, AlgorithmError> {
        let graph = graph_store
            .get_graph_with_types_and_orientation(rel_types, Orientation::Undirected)
            .map_err(|e| AlgorithmError::Graph(e.to_string()))?;

        Ok(Self { graph_store, graph })
    }

    pub fn node_count(&self) -> usize {
        self.graph.node_count()
    }

    pub fn relationship_count(&self) -> usize {
        self.graph.relationship_count()
    }

    pub fn graph_store(&self) -> &'a G {
        self.graph_store
    }

    pub fn graph(&self) -> &Arc<dyn Graph> {
        &self.graph
    }

    pub fn neighbors(&self, node_idx: usize) -> Vec<usize> {
        let node_id = match MappedNodeId::try_from(node_idx) {
            Ok(id) => id,
            Err(_) => return Vec::new(),
        };

        self.graph
            .stream_relationships(node_id, 0.0)
            .filter_map(|cursor| cursor.target_id().to_usize())
            .collect()
    }

    /// Storage-owned top-level controller for bridges.
    ///
    /// This method owns:
    /// - iteration over all nodes
    /// - termination checks
    /// - Java-style progress callback semantics
    /// - stack sizing (uses `relationship_count()` for Java parity)
    pub fn compute_parallel(
        &self,
        concurrency: usize,
        termination: &TerminationFlag,
        on_progress: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<Vec<Bridge>, TerminatedException> {
        let _ = concurrency; // Bridges is currently single-threaded.
        let mut computation = BridgesComputationRuntime::new_with_stack_capacity(
            self.node_count(),
            self.relationship_count(),
        );

        self.compute_bridges(&mut computation, termination, on_progress)
            .map(|result| result.bridges)
    }

    /// Compute bridges using the Procedure-First Controller Pattern.
    ///
    /// Storage acts as controller, orchestrating the DFS traversal and delegating
    /// state operations to the computation runtime.
    pub fn compute_bridges(
        &self,
        computation: &mut BridgesComputationRuntime,
        termination: &TerminationFlag,
        on_progress: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<BridgesComputationResult, TerminatedException> {
        let node_count = self.node_count();
        if node_count == 0 {
            return Ok(BridgesComputationResult {
                bridges: Vec::new(),
            });
        }

        computation.reset(node_count);

        let neighbors = |n: usize| self.neighbors(n);
        let mut bridges: Vec<Bridge> = Vec::new();

        for i in 0..node_count {
            if !termination.running() {
                return Err(TerminatedException);
            }

            if !computation.is_visited(i) {
                let progress = Arc::clone(&on_progress);
                computation.dfs_component_with_termination(
                    i,
                    &neighbors,
                    &mut bridges,
                    termination,
                    move || (progress.as_ref())(),
                )?;
            }
        }

        Ok(BridgesComputationResult { bridges })
    }
}
