//! Harmonic Centrality Storage Runtime
//!
//! Storage owns graph access, orientation, and concurrency orchestration. Computation
//! remains state-only.

use crate::algo::harmonic::HarmonicComputationRuntime;
use crate::algo::msbfs::{AggregatedNeighborProcessingMsBfs, OMEGA};
use crate::projection::eval::algorithm::AlgorithmError;
use crate::projection::{Orientation, RelationshipType};
use crate::task::concurrency::{
    virtual_threads::{Executor, WorkerContext},
    Concurrency, TerminatedException, TerminationFlag,
};
use crate::types::graph::Graph;
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

pub struct HarmonicStorageRuntime<'a, G: GraphStoreRead + ?Sized> {
    graph_store: &'a G,
    graph: Arc<dyn Graph>,
}

impl<'a, G: GraphStoreRead + ?Sized> HarmonicStorageRuntime<'a, G> {
    pub fn with_orientation(
        graph_store: &'a G,
        orientation: Orientation,
    ) -> Result<Self, AlgorithmError> {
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

    /// Controller entrypoint: orchestrates MSBFS batches, termination, and progress reporting.
    pub fn compute_parallel(
        &self,
        computation: &HarmonicComputationRuntime,
        concurrency: Concurrency,
        termination: &TerminationFlag,
        on_sources_done: Arc<dyn Fn(usize) + Send + Sync>,
    ) -> Result<Vec<f64>, TerminatedException> {
        let node_count = self.node_count();
        if node_count == 0 {
            return Ok(Vec::new());
        }

        debug_assert_eq!(node_count, computation.node_count());

        let neighbors = |n: usize| self.neighbors(n);

        let batch_count = (node_count + OMEGA - 1) / OMEGA;
        let counter = Arc::new(AtomicUsize::new(0));
        let concurrency = concurrency.value().max(1);
        let executor = Executor::new(Concurrency::of(concurrency));
        let worker_states =
            WorkerContext::new(move || AggregatedNeighborProcessingMsBfs::new(node_count));

        executor.scope(termination, |scope| {
            scope.spawn_many(concurrency, |_worker_id| {
                worker_states.with(|msbfs| loop {
                    if !termination.running() {
                        return;
                    }

                    let batch_idx = counter.fetch_add(1, Ordering::Relaxed);
                    if batch_idx >= batch_count {
                        break;
                    }

                    let source_offset = batch_idx * OMEGA;
                    let source_len = (source_offset + OMEGA).min(node_count) - source_offset;

                    computation.run_batch_with_termination(
                        msbfs,
                        source_offset,
                        source_len,
                        termination,
                        &neighbors,
                    );

                    if !termination.running() {
                        return;
                    }

                    (on_sources_done.as_ref())(source_len);
                });
            });
        })?;

        Ok(computation.finalize())
    }
}
