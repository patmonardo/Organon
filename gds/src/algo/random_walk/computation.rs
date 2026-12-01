//! RandomWalk Computation
//!
//! **Translation Source**: `org.neo4j.gds.traversal.RandomWalk`
//!
//! Implements node2vec-style biased random walks with return and in-out factors.

use crate::projection::eval::algorithm::AlgorithmError;
use crate::task::concurrency::{Concurrency, Executor, TerminatedException, TerminationFlag};
use crate::types::graph::MappedNodeId;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use serde::{Deserialize, Serialize};

/// Walks in the input graph's mapped node domain, ordered by starting-node request.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RandomWalkResult {
    pub walks: Vec<Vec<MappedNodeId>>,
}

pub struct RandomWalkComputationRuntime {
    walks_per_node: usize,
    walk_length: usize,
    return_factor: f64,
    in_out_factor: f64,
    source_nodes: Vec<MappedNodeId>,
    random_seed: u64,
}

impl RandomWalkComputationRuntime {
    pub fn new(
        walks_per_node: usize,
        walk_length: usize,
        return_factor: f64,
        in_out_factor: f64,
        source_nodes: Vec<MappedNodeId>,
        random_seed: u64,
    ) -> Self {
        Self {
            walks_per_node,
            walk_length,
            return_factor,
            in_out_factor,
            source_nodes,
            random_seed,
        }
    }

    pub fn compute(
        &self,
        node_count: usize,
        get_neighbors: impl Fn(MappedNodeId) -> Vec<MappedNodeId> + Sync,
    ) -> Result<RandomWalkResult, AlgorithmError> {
        let sources = self.walk_sources(node_count)?;
        let running = TerminationFlag::running_true();
        let mut walks = Vec::new();
        for source in sources {
            walks.extend(
                self.walks_from(source, &get_neighbors, &running)
                    .map_err(Self::terminated)?,
            );
        }
        Ok(RandomWalkResult { walks })
    }

    pub fn compute_with_concurrency(
        &self,
        node_count: usize,
        concurrency: usize,
        termination: &TerminationFlag,
        get_neighbors: impl Fn(MappedNodeId) -> Vec<MappedNodeId> + Sync,
    ) -> Result<RandomWalkResult, AlgorithmError> {
        let sources = self.walk_sources(node_count)?;
        let executor = Executor::new(Concurrency::of(concurrency.max(1)));
        let batches = executor
            .parallel_map(0, sources.len(), termination, |index| {
                self.walks_from(sources[index], &get_neighbors, termination)
            })
            .map_err(Self::terminated)?;
        let mut walks = Vec::new();
        for batch in batches {
            walks.extend(batch.map_err(Self::terminated)?);
        }
        Self::ensure_running(termination).map_err(Self::terminated)?;
        Ok(RandomWalkResult { walks })
    }

    fn walk_sources(&self, node_count: usize) -> Result<Vec<MappedNodeId>, AlgorithmError> {
        if self.source_nodes.is_empty() {
            return (0..node_count)
                .map(|index| {
                    MappedNodeId::try_from(index).map_err(|_| {
                        AlgorithmError::InvalidGraph(
                            "Random walk node count exceeds mapped ID space".into(),
                        )
                    })
                })
                .collect();
        }
        for &source in &self.source_nodes {
            if source.to_usize().is_none_or(|index| index >= node_count) {
                return Err(AlgorithmError::InvalidGraph(format!(
                    "Random walk source node {source} out of range (node_count={node_count})"
                )));
            }
        }
        Ok(self.source_nodes.clone())
    }

    fn walks_from(
        &self,
        source: MappedNodeId,
        get_neighbors: &impl Fn(MappedNodeId) -> Vec<MappedNodeId>,
        termination: &TerminationFlag,
    ) -> Result<Vec<Vec<MappedNodeId>>, TerminatedException> {
        let mut rng = StdRng::seed_from_u64(self.random_seed.wrapping_add(source.get()));
        (0..self.walks_per_node)
            .map(|_| self.perform_walk_with_context(source, get_neighbors, &mut rng, termination))
            .collect()
    }

    fn terminated(error: TerminatedException) -> AlgorithmError {
        AlgorithmError::Execution(format!("Random walk terminated: {error}"))
    }

    fn perform_walk_with_context(
        &self,
        start_node: MappedNodeId,
        get_neighbors: &impl Fn(MappedNodeId) -> Vec<MappedNodeId>,
        rng: &mut StdRng,
        termination: &TerminationFlag,
    ) -> Result<Vec<MappedNodeId>, TerminatedException> {
        Self::ensure_running(termination)?;
        let mut walk = Vec::with_capacity(self.walk_length);
        walk.push(start_node);

        let mut current = start_node;
        let mut previous: Option<MappedNodeId> = None;

        for _ in 1..self.walk_length {
            Self::ensure_running(termination)?;
            let neighbors = get_neighbors(current);

            if neighbors.is_empty() {
                break;
            }

            let next = self.sample_next_node(previous, &neighbors, rng, termination)?;

            walk.push(next);
            previous = Some(current);
            current = next;
        }

        Ok(walk)
    }

    fn sample_next_node(
        &self,
        previous: Option<MappedNodeId>,
        neighbors: &[MappedNodeId],
        rng: &mut StdRng,
        termination: &TerminationFlag,
    ) -> Result<MappedNodeId, TerminatedException> {
        Self::ensure_running(termination)?;
        if neighbors.len() == 1 {
            return Ok(neighbors[0]);
        }

        let mut weights = Vec::with_capacity(neighbors.len());
        for &neighbor in neighbors {
            Self::ensure_running(termination)?;
            weights.push(if let Some(prev) = previous {
                if neighbor == prev {
                    1.0 / self.return_factor
                } else {
                    1.0 / self.in_out_factor
                }
            } else {
                1.0
            });
        }

        let total_weight: f64 = weights.iter().sum();
        let mut threshold = rng.gen::<f64>() * total_weight;

        for (i, &weight) in weights.iter().enumerate() {
            Self::ensure_running(termination)?;
            threshold -= weight;
            if threshold <= 0.0 {
                return Ok(neighbors[i]);
            }
        }

        Ok(neighbors[neighbors.len() - 1])
    }

    fn ensure_running(termination: &TerminationFlag) -> Result<(), TerminatedException> {
        if !termination.running() {
            return Err(TerminatedException);
        }
        Ok(())
    }
}
