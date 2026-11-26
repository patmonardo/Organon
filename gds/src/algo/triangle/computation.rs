use super::intersect::{
    AdjacencyProvider, GraphIntersect, RelationshipIntersect, RelationshipIntersectConfig,
};
use super::spec::{TriangleResult, EXCLUDED_NODE_TRIANGLE_COUNT};
use crate::task::concurrency::{install_with_concurrency, Concurrency, TerminationFlag};
use crate::task::progress::{NoopProgressTracker, ProgressTracker};
use rayon::prelude::*;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Duration;

pub struct TriangleComputationRuntime {}

impl TriangleComputationRuntime {
    pub fn new() -> Self {
        Self {}
    }

    /// Counts triangles using neighbor-set intersections.
    ///
    /// Contract:
    /// - `get_neighbors(i)` returns neighbor indices in the range `0..node_count`.
    /// - The graph is assumed to be undirected (i.e. if `u` lists `v`, then `v` lists `u`).
    ///
    /// Counting rule:
    /// - Each triangle is counted once in the intersection's canonical order.
    pub fn compute(
        &mut self,
        node_count: usize,
        get_neighbors: impl Fn(usize) -> Vec<usize>,
    ) -> TriangleResult {
        self.compute_with_max_degree(node_count, get_neighbors, u64::MAX)
    }

    pub fn compute_with_max_degree(
        &mut self,
        node_count: usize,
        get_neighbors: impl Fn(usize) -> Vec<usize>,
        max_degree: u64,
    ) -> TriangleResult {
        let mut progress_tracker = NoopProgressTracker;
        let termination_flag = TerminationFlag::default();
        self.compute_with_controls(
            node_count,
            get_neighbors,
            max_degree,
            1,
            &mut progress_tracker,
            &termination_flag,
        )
        .expect("default triangle computation should not terminate")
    }

    pub fn compute_with_controls(
        &mut self,
        node_count: usize,
        get_neighbors: impl Fn(usize) -> Vec<usize>,
        max_degree: u64,
        concurrency: usize,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<TriangleResult, String> {
        let adjacency = (0..node_count)
            .map(|node| {
                check_running(termination_flag)?;
                Ok(get_neighbors(node))
            })
            .collect::<Result<_, String>>()?;
        self.compute_adjacency(
            adjacency,
            max_degree,
            concurrency,
            progress_tracker,
            termination_flag,
        )
    }

    pub(crate) fn compute_adjacency(
        &mut self,
        mut adjacency: Vec<Vec<usize>>,
        max_degree: u64,
        concurrency: usize,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<TriangleResult, String> {
        check_running(termination_flag)?;
        let node_count = adjacency.len();
        if node_count == 0 {
            return Ok(TriangleResult {
                local_triangles: Vec::new(),
                global_triangles: 0,
                node_count: 0,
                execution_time: Duration::default(),
            });
        }

        let max_degree_index = usize::try_from(max_degree).unwrap_or(usize::MAX);
        let mut local = Vec::with_capacity(node_count);
        for (node, neighbors) in adjacency.iter_mut().enumerate() {
            check_running(termination_flag)?;
            neighbors.sort_unstable();
            neighbors.dedup();
            if let Some(&target) = neighbors.last().filter(|&&target| target >= node_count) {
                return Err(format!(
                    "relationship {node}->{target} is outside node count {node_count}"
                ));
            }
            let initial = if neighbors.len() > max_degree_index {
                EXCLUDED_NODE_TRIANGLE_COUNT
            } else {
                0
            };
            local.push(AtomicI64::new(initial));
        }

        struct CacheProvider<'a> {
            adj: &'a [Vec<usize>],
        }

        impl<'a> AdjacencyProvider for CacheProvider<'a> {
            fn degree(&self, node: usize) -> usize {
                self.adj[node].len()
            }

            fn neighbors(&self, node: usize) -> &[usize] {
                &self.adj[node]
            }
        }

        let provider = CacheProvider { adj: &adjacency };
        let concurrency = Concurrency::from_usize(concurrency.max(1));
        let chunk_count = concurrency.value().saturating_mul(8).max(1).min(node_count);
        let chunk_size = node_count.div_ceil(chunk_count);

        // Each triangle touches three counters, shared across all chunks.
        let global = install_with_concurrency(concurrency, || {
            (0..node_count.div_ceil(chunk_size))
                .into_par_iter()
                .map(|chunk| {
                    let start = chunk * chunk_size;
                    let end = start.saturating_add(chunk_size).min(node_count);
                    let mut global_delta = 0u64;
                    let mut intersect =
                        GraphIntersect::new(&provider, RelationshipIntersectConfig { max_degree });

                    for node in start..end {
                        check_running(termination_flag)?;
                        intersect.intersect_all(node, &mut |c: usize, b: usize, a: usize| {
                            for member in [a, b, c] {
                                local[member].fetch_add(1, Ordering::Relaxed);
                            }
                            global_delta += 1;
                        });
                    }

                    Ok::<_, String>(global_delta)
                })
                .try_reduce(|| 0, |left, right| Ok(u64::saturating_add(left, right)))
        })?;
        check_running(termination_flag)?;
        progress_tracker.log_progress(node_count);

        Ok(TriangleResult {
            local_triangles: local.into_iter().map(AtomicI64::into_inner).collect(),
            global_triangles: global,
            node_count,
            execution_time: Duration::default(),
        })
    }
}

pub(crate) fn check_running(termination: &TerminationFlag) -> Result<(), String> {
    if termination.running() {
        Ok(())
    } else {
        Err("triangle count terminated".into())
    }
}

impl Default for TriangleComputationRuntime {
    fn default() -> Self {
        Self::new()
    }
}
