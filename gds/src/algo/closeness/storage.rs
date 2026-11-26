//! Closeness Centrality Storage Runtime
//!
//! Storage-first controller for closeness centrality.
//!
//! Responsibilities:
//! - Build an oriented graph view from a `GraphStore`
//! - Provide neighbor access
//! - Own the top-level pipeline (farness -> closeness)

use crate::projection::eval::algorithm::AlgorithmError;
use crate::projection::{Orientation, RelationshipType};
use crate::task::concurrency::{Concurrency, TerminatedException, TerminationFlag};
use crate::types::graph::Graph;
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use std::collections::HashSet;
use std::sync::Arc;

use super::ClosenessCentralityComputationRuntime;

pub struct ClosenessCentralityStorageRuntime<'a, G: GraphStoreRead + ?Sized> {
    graph_store: &'a G,
    graph: Arc<dyn Graph>,
}

impl<'a, G: GraphStoreRead + ?Sized> ClosenessCentralityStorageRuntime<'a, G> {
    pub fn new(graph_store: &'a G, orientation: Orientation) -> Result<Self, AlgorithmError> {
        let rel_types: HashSet<RelationshipType> = graph_store.relationship_types();
        Self::with_relationship_types(graph_store, &rel_types, orientation)
    }

    pub fn with_relationship_types(
        graph_store: &'a G,
        rel_types: &HashSet<RelationshipType>,
        orientation: Orientation,
    ) -> Result<Self, AlgorithmError> {
        let graph = graph_store
            .get_graph_with_types_and_orientation(rel_types, orientation)
            .map_err(|e| AlgorithmError::Graph(e.to_string()))?;

        Ok(Self { graph_store, graph })
    }

    pub fn node_count(&self) -> usize {
        self.graph.node_count()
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

        let fallback = self.graph.default_property_value();
        self.graph
            .stream_relationships(node_id, fallback)
            .map(|cursor| cursor.target_id())
            .filter_map(MappedNodeId::to_usize)
            .collect()
    }

    /// Storage-owned closeness pipeline.
    pub fn compute_parallel(
        &self,
        computation: &ClosenessCentralityComputationRuntime,
        wasserman_faust: bool,
        concurrency: Concurrency,
        termination: &TerminationFlag,
        on_farness_sources_done: Arc<dyn Fn(usize) + Send + Sync>,
        on_closeness_nodes_done: Arc<dyn Fn(usize) + Send + Sync>,
    ) -> Result<Vec<f64>, TerminatedException> {
        let node_count = self.node_count();
        if node_count == 0 {
            return Ok(Vec::new());
        }

        let neighbors = |n: usize| self.neighbors(n);

        let (farness, component) = computation.compute_farness_parallel(
            node_count,
            concurrency.value(),
            termination,
            on_farness_sources_done,
            &neighbors,
        )?;

        computation.compute_closeness_parallel(
            node_count,
            wasserman_faust,
            concurrency.value(),
            termination,
            &farness,
            &component,
            on_closeness_nodes_done,
        )
    }
}
