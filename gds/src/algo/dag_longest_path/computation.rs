//! DagLongestPath Computation
//!
//! **Translation Source**: `org.neo4j.gds.dag.longestPath.DagLongestPath`
//!
//! Finds longest paths in a DAG using parallel topological traversal with Executor-based work-stealing.

use super::spec::{DagLongestPathResult, PathRow};
use super::DagLongestPathStorageRuntime;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::task::concurrency::{virtual_threads::Executor, Concurrency, TerminationFlag};
use crate::types::graph::MappedNodeId;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

pub struct DagLongestPathComputationRuntime {
    storage: DagLongestPathStorageRuntime,
}

impl DagLongestPathComputationRuntime {
    pub fn new(node_count: usize) -> Self {
        Self {
            storage: DagLongestPathStorageRuntime::new(node_count),
        }
    }

    /// Compute longest paths in DAG using parallel topological traversal with Executor
    pub fn compute<Neighbors>(
        &mut self,
        node_count: usize,
        get_neighbors: impl Fn(MappedNodeId) -> Neighbors + Sync,
    ) -> Result<DagLongestPathResult, AlgorithmError>
    where
        Neighbors: IntoIterator<Item = (MappedNodeId, f64)>,
    {
        self.compute_with_concurrency(
            node_count,
            4,
            &TerminationFlag::running_true(),
            get_neighbors,
        )
    }

    pub fn compute_with_concurrency<Neighbors>(
        &mut self,
        node_count: usize,
        concurrency: usize,
        termination: &TerminationFlag,
        get_neighbors: impl Fn(MappedNodeId) -> Neighbors + Sync,
    ) -> Result<DagLongestPathResult, AlgorithmError>
    where
        Neighbors: IntoIterator<Item = (MappedNodeId, f64)>,
    {
        self.storage = DagLongestPathStorageRuntime::new(node_count);

        // Phase 1: Initialize in-degrees
        for node_index in 0..node_count {
            ensure_running(termination)?;
            let node_id = mapped_node_id(node_index);
            for (target, weight) in get_neighbors(node_id) {
                ensure_running(termination)?;
                let target_index = validate_neighbor(node_count, node_id, target)?;
                validate_weight(node_id, target, weight)?;
                self.storage.in_degrees[target_index].fetch_add(1, Ordering::SeqCst);
            }
        }

        // Seed the ready queue with nodes that have no predecessors.
        let mut roots = Vec::new();
        for node_index in 0..node_count {
            ensure_running(termination)?;
            let node_id = mapped_node_id(node_index);
            if self.storage.in_degrees[node_index].load(Ordering::SeqCst) == 0 {
                roots.push(node_id);
                self.storage.set_distance(node_id, 0.0);
                self.storage.set_predecessor(node_id, node_id);
            }
        }

        let ready_nodes = Mutex::new(roots);
        let active_workers = AtomicUsize::new(0);
        let concurrency = concurrency.max(1);
        let executor = Executor::new(Concurrency::of(concurrency));

        executor
            .scope(termination, |scope| {
                scope.spawn_many(concurrency, |_worker_id| {
                    while termination.running() {
                        let node_id = {
                            let mut ready = ready_nodes.lock().unwrap();
                            match ready.pop() {
                                Some(node) => {
                                    // Claim work before another worker can observe an empty queue.
                                    active_workers.fetch_add(1, Ordering::SeqCst);
                                    Some(node)
                                }
                                None if active_workers.load(Ordering::SeqCst) == 0 => return,
                                None => None,
                            }
                        };
                        let Some(node_id) = node_id else {
                            std::thread::yield_now();
                            continue;
                        };

                        let source_distance = self.storage.get_distance(node_id);
                        for (target, weight) in get_neighbors(node_id) {
                            if !termination.running() {
                                break;
                            }

                            self.storage.compare_and_update_distance(
                                target,
                                source_distance + weight,
                                node_id,
                            );

                            let target_index = physical_node_index(target);
                            if self.storage.in_degrees[target_index].fetch_sub(1, Ordering::SeqCst)
                                == 1
                            {
                                ready_nodes.lock().unwrap().push(target);
                            }
                        }
                        active_workers.fetch_sub(1, Ordering::SeqCst);
                    }
                });
            })
            .map_err(|_| terminated())?;
        ensure_running(termination)?;

        // Phase 4: Build path results
        self.build_paths(node_count, termination)
    }

    fn build_paths(
        &self,
        node_count: usize,
        termination: &TerminationFlag,
    ) -> Result<DagLongestPathResult, AlgorithmError> {
        let mut paths = Vec::new();
        let mut path_index = 0u64;

        for target_index in 0..node_count {
            ensure_running(termination)?;
            let target_node = mapped_node_id(target_index);
            let distance = self.storage.get_distance(target_node);

            // Skip unreachable nodes (still have -infinity)
            if distance.is_infinite() && distance.is_sign_negative() {
                continue;
            }

            // Backtrack to build path
            let mut node_ids = Vec::new();
            let mut costs = Vec::new();
            let mut current = target_node;

            // Walk back through predecessors until we reach a source node
            loop {
                ensure_running(termination)?;
                node_ids.push(current);
                costs.push(self.storage.get_distance(current));

                match self.storage.get_predecessor(current) {
                    Some(pred) if pred != current => current = pred,
                    _ => break, // Reached a source node (predecessor == self)
                }
            }

            // Reverse to get path from source to target
            node_ids.reverse();
            costs.reverse();

            let source_node = node_ids[0];

            paths.push(PathRow {
                index: path_index,
                source_node,
                target_node,
                total_cost: distance,
                node_ids,
                costs,
            });

            path_index += 1;
        }

        Ok(DagLongestPathResult { paths })
    }
}

fn terminated() -> AlgorithmError {
    AlgorithmError::Execution("DAG longest path computation terminated".into())
}

fn ensure_running(termination: &TerminationFlag) -> Result<(), AlgorithmError> {
    if !termination.running() {
        return Err(terminated());
    }
    Ok(())
}

fn validate_neighbor(
    node_count: usize,
    source: MappedNodeId,
    target: MappedNodeId,
) -> std::result::Result<usize, AlgorithmError> {
    let target_index = target.to_usize().ok_or_else(|| {
        AlgorithmError::InvalidGraph(format!(
            "edge from node {source} points to target {target} outside physical index space"
        ))
    })?;
    if target_index >= node_count {
        return Err(AlgorithmError::InvalidGraph(format!(
            "edge from node {source} points to out-of-range target {target} for graph with {node_count} nodes"
        )));
    }

    Ok(target_index)
}

fn mapped_node_id(index: usize) -> MappedNodeId {
    MappedNodeId::try_from(index).expect("graph node count must fit mapped ID space")
}

fn physical_node_index(node_id: MappedNodeId) -> usize {
    node_id
        .to_usize()
        .expect("mapped graph node must fit physical index space")
}

fn validate_weight(
    source: MappedNodeId,
    target: MappedNodeId,
    weight: f64,
) -> std::result::Result<(), AlgorithmError> {
    if !weight.is_finite() {
        return Err(AlgorithmError::InvalidGraph(format!(
            "edge from node {source} to {target} has non-finite weight {weight}"
        )));
    }

    Ok(())
}
