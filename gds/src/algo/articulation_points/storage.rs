//! Articulation Points Storage Runtime
//!
//! Articulation points are defined on undirected connectivity; this storage layer
//! always projects an undirected graph view and exposes a neighbor callback.

use crate::algo::articulation_points::{
    ArticulationPointsComputationResult, ArticulationPointsComputationRuntime,
};
use crate::projection::eval::algorithm::AlgorithmError;
use crate::projection::{Orientation, RelationshipType};
use crate::task::progress::ProgressTracker;
use crate::types::graph::Graph;
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use std::collections::HashSet;
use std::sync::Arc;

pub struct ArticulationPointsStorageRuntime<'a, G: GraphStoreRead + ?Sized> {
    graph_store: &'a G,
    graph: Arc<dyn Graph>,
}

impl<'a, G: GraphStoreRead + ?Sized> ArticulationPointsStorageRuntime<'a, G> {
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

        let mut seen = HashSet::new();
        self.graph
            .stream_relationships(node_id, 0.0)
            .map(|cursor| cursor.target_id())
            .filter(|target| seen.insert(*target))
            .filter_map(MappedNodeId::to_usize)
            .collect()
    }

    pub fn compute_articulation_points(
        &self,
        computation: &mut ArticulationPointsComputationRuntime,
        progress_tracker: &mut dyn ProgressTracker,
    ) -> Result<ArticulationPointsComputationResult, AlgorithmError> {
        Ok(computation.compute_with_progress(
            self.node_count(),
            0,
            |node| self.neighbors(node),
            || progress_tracker.log_progress(1),
        ))
    }
}
