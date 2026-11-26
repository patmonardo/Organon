//! Degree Centrality storage runtime
//!
//! Storage owns top-level control:
//! - graph projection (orientation + optional weight selector)
//! - concurrency and partitioning
//! - termination checks
//! - progress callbacks

use crate::algo::degree_centrality::DegreeCentralityComputationRuntime;
use crate::collections::HugeAtomicDoubleArray;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::projection::{Orientation as ProjectionOrientation, RelationshipType};
use crate::task::concurrency::virtual_threads::Executor;
use crate::task::concurrency::{Concurrency, TerminatedException, TerminationFlag};
use crate::types::graph::Graph;
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Orientation {
    Natural,
    Reverse,
    Undirected,
}

impl Default for Orientation {
    fn default() -> Self {
        Self::Natural
    }
}

impl Orientation {
    fn to_projection(self) -> ProjectionOrientation {
        match self {
            Orientation::Natural => ProjectionOrientation::Natural,
            Orientation::Reverse => ProjectionOrientation::Reverse,
            Orientation::Undirected => ProjectionOrientation::Undirected,
        }
    }
}

pub struct DegreeCentralityStorageRuntime<'a, G: GraphStoreRead + ?Sized> {
    graph_store: &'a G,
    graph: Arc<dyn Graph>,
    weighted: bool,
}

impl<'a, G: GraphStoreRead + ?Sized> DegreeCentralityStorageRuntime<'a, G> {
    pub fn with_settings(
        graph_store: &'a G,
        orientation: Orientation,
        weighted: bool,
    ) -> Result<Self, AlgorithmError> {
        Self::with_relationship_weight_property(
            graph_store,
            orientation,
            weighted.then_some("weight"),
        )
    }

    pub fn with_relationship_weight_property(
        graph_store: &'a G,
        orientation: Orientation,
        relationship_weight_property: Option<&str>,
    ) -> Result<Self, AlgorithmError> {
        Self::with_relationship_types(
            graph_store,
            &HashSet::new(),
            orientation,
            relationship_weight_property,
        )
    }

    pub fn with_relationship_types(
        graph_store: &'a G,
        rel_types: &HashSet<RelationshipType>,
        orientation: Orientation,
        relationship_weight_property: Option<&str>,
    ) -> Result<Self, AlgorithmError> {
        let all_types;
        let rel_types = if rel_types.is_empty() {
            all_types = graph_store.relationship_types();
            &all_types
        } else {
            rel_types
        };

        let graph = if let Some(weight_property) = relationship_weight_property {
            let selectors: HashMap<RelationshipType, String> = rel_types
                .iter()
                .map(|t| (t.clone(), weight_property.to_string()))
                .collect();

            graph_store
                .get_graph_with_types_selectors_and_orientation(
                    rel_types,
                    &selectors,
                    orientation.to_projection(),
                )
                .map_err(|e| AlgorithmError::Graph(e.to_string()))?
        } else {
            graph_store
                .get_graph_with_types_and_orientation(rel_types, orientation.to_projection())
                .map_err(|e| AlgorithmError::Graph(e.to_string()))?
        };

        Ok(Self {
            graph_store,
            graph,
            weighted: relationship_weight_property.is_some(),
        })
    }

    pub fn node_count(&self) -> usize {
        self.graph.node_count()
    }

    pub fn graph_store(&self) -> &'a G {
        self.graph_store
    }

    pub fn weighted(&self) -> bool {
        self.weighted
    }

    fn degree(&self, node_index: usize) -> f64 {
        let node =
            MappedNodeId::try_from(node_index).expect("graph node count must fit mapped ID space");
        if self.weighted {
            positive_weight_sum(self.graph.stream_relationships(node, 0.0))
        } else {
            self.graph.degree(node) as f64
        }
    }

    pub fn compute_parallel(
        &self,
        computation: &DegreeCentralityComputationRuntime,
        concurrency: Concurrency,
        termination: &TerminationFlag,
        on_nodes_done: Arc<dyn Fn(usize) + Send + Sync>,
    ) -> Result<Vec<f64>, TerminatedException> {
        let node_count = self.node_count();
        if node_count == 0 {
            return Ok(Vec::new());
        }

        let concurrency = concurrency.value();
        let out = HugeAtomicDoubleArray::new(node_count);

        let target_batches = concurrency * 8;
        let batch_size = ((node_count + target_batches - 1) / target_batches).max(1);
        let batch_count = (node_count + batch_size - 1) / batch_size;

        let executor = Executor::new(Concurrency::of(concurrency));

        let degree = |node| self.degree(node);
        executor.parallel_for(0, batch_count, termination, |batch_idx| {
            if !termination.running() {
                return;
            }

            let start = batch_idx * batch_size;
            let end = (start + batch_size).min(node_count);

            computation.compute_range(start, end, termination, &out, &degree);

            (on_nodes_done.as_ref())(end - start);
        })?;

        let mut result = vec![0.0f64; node_count];
        for i in 0..node_count {
            result[i] = out.get(i);
        }

        Ok(result)
    }
}

fn positive_weight_sum(
    relationships: crate::types::properties::relationship::RelationshipStream<'_>,
) -> f64 {
    relationships
        .map(|cursor| cursor.property())
        .filter(|weight| weight.is_finite() && *weight > 0.0)
        .sum::<f64>()
}
