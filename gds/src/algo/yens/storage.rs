//! **Yen's Storage Runtime**
//!
//! **Translation Source**: `org.neo4j.gds.paths.yens.Yens`
//!
//! This module implements the "Gross pole" for Yen's algorithm - persistent data access
//! and algorithm orchestration.

use super::candidate_queue::CandidatePathsPriorityQueue;
use super::mutable_path_result::MutablePathResult;
use super::spec::{YensPathResult, YensResult};
use super::YensComputationRuntime;
use crate::algo::dijkstra::targets::create_targets;
use crate::algo::dijkstra::{DijkstraComputationRuntime, DijkstraStorageRuntime};
use crate::projection::eval::algorithm::AlgorithmError;
use crate::task::concurrency::virtual_threads::Executor;
use crate::task::concurrency::{Concurrency, TerminationFlag};
use crate::task::progress::{NoopProgressTracker, ProgressTracker};
use crate::types::graph::Graph;
use crate::types::graph::MappedNodeId;
use crate::types::graph::RelationshipIndex;
use std::collections::HashSet;

/// Yen's Storage Runtime - handles persistent data access and algorithm orchestration
///
/// Translation of: `Yens.java` (lines 40-182)
/// This implements the "Gross pole" for accessing graph data
pub struct YensStorageRuntime {
    /// Source node for path finding
    pub source_node: MappedNodeId,
    /// Target node for path finding
    pub target_node: MappedNodeId,
    /// Number of shortest paths to find (K)
    pub k: usize,
    /// Whether to track relationships
    pub track_relationships: bool,
    /// Concurrency level
    pub concurrency: usize,
    /// Whether relationship weights are read from the graph. When false,
    /// every relationship costs 1.0.
    pub weighted: bool,
}

impl YensStorageRuntime {
    /// Create new Yen's storage runtime
    pub fn new(
        source_node: MappedNodeId,
        target_node: MappedNodeId,
        k: usize,
        track_relationships: bool,
        concurrency: usize,
    ) -> Self {
        Self {
            source_node,
            target_node,
            k,
            track_relationships,
            concurrency,
            weighted: true,
        }
    }

    /// Read relationship weights from the graph, or cost every relationship
    /// 1.0.
    pub fn with_weighted(mut self, weighted: bool) -> Self {
        self.weighted = weighted;
        self
    }

    /// Compute Yen's K-shortest paths
    ///
    /// Translation of: `Yens.compute()` (lines 82-129)
    /// This orchestrates the main Yen's algorithm loop
    pub fn compute_yens(
        &self,
        computation: &mut YensComputationRuntime,
        graph: Option<&dyn Graph>,
        direction: u8,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<YensResult, AlgorithmError> {
        let start_time = std::time::Instant::now();

        (|| {
            Self::ensure_running(termination_flag)?;
            let node_count = graph.map(|g| g.node_count()).unwrap_or(100);
            self.validate(node_count)?;

            // Initialize computation runtime
            computation.initialize(
                self.source_node,
                self.target_node,
                self.k,
                self.track_relationships,
            );

            // Find first shortest path using Dijkstra
            Self::ensure_running(termination_flag)?;
            let first_path = self.find_first_path(graph, direction, termination_flag)?;
            if first_path.is_none() {
                return Ok(YensResult {
                    paths: Vec::new(),
                    path_count: 0,
                    computation_time_ms: start_time.elapsed().as_millis() as u64,
                    spur_searches: 0,
                    candidates_generated: 0,
                });
            }

            let mut k_shortest_paths = vec![first_path.unwrap()];
            computation.record_path_found();
            progress_tracker.log_progress(1);

            let candidate_queue = CandidatePathsPriorityQueue::new();

            // Main Yen's algorithm loop
            for solution_index in 1..self.k {
                Self::ensure_running(termination_flag)?;
                if let Some(prev_path) = k_shortest_paths.get(solution_index - 1) {
                    // Generate candidate paths from previous path
                    let candidates = self.generate_candidates(
                        computation,
                        prev_path,
                        &k_shortest_paths,
                        graph,
                        direction,
                        termination_flag,
                    )?;

                    for candidate in candidates {
                        candidate_queue.add_path(candidate);
                    }
                }

                if candidate_queue.is_empty() {
                    break;
                }

                // Add best candidate to results
                if let Some(best_candidate) = candidate_queue.pop() {
                    k_shortest_paths.push(best_candidate);
                    computation.record_path_found();
                    // 1 unit of progress per path found.
                    progress_tracker.log_progress(1);
                }
            }

            let computation_time = start_time.elapsed().as_millis() as u64;

            // Convert to result format
            let paths: Vec<YensPathResult> = k_shortest_paths
                .into_iter()
                .enumerate()
                .map(|(index, path)| {
                    let total_cost = path.total_cost();
                    YensPathResult {
                        index: index as u32,
                        source_node: path.source_node,
                        target_node: path.target_node,
                        node_ids: path.node_ids,
                        relationship_ids: path.relationship_ids,
                        costs: path.costs,
                        total_cost,
                    }
                })
                .collect();

            Ok(YensResult {
                path_count: paths.len(),
                paths,
                computation_time_ms: computation_time,
                spur_searches: computation.spur_search_count() as u64,
                candidates_generated: computation.candidates_generated_count() as u64,
            })
        })()
    }

    fn validate(&self, node_count: usize) -> Result<(), AlgorithmError> {
        if self.k == 0 {
            return Err(AlgorithmError::InvalidGraph(
                "Yen's algorithm requires k > 0".to_string(),
            ));
        }
        if self.concurrency == 0 {
            return Err(AlgorithmError::InvalidGraph(
                "Yen's algorithm requires concurrency > 0".to_string(),
            ));
        }
        if self.source_node == self.target_node {
            return Err(AlgorithmError::InvalidGraph(
                "Yen's algorithm requires distinct source and target nodes".to_string(),
            ));
        }
        Self::validate_node_in_graph(self.source_node, node_count, "source")?;
        Self::validate_node_in_graph(self.target_node, node_count, "target")?;
        Ok(())
    }

    fn ensure_running(termination_flag: &TerminationFlag) -> Result<(), AlgorithmError> {
        if termination_flag.running() {
            Ok(())
        } else {
            Err(AlgorithmError::Execution(
                "Yen's computation terminated".to_string(),
            ))
        }
    }

    fn validate_node_in_graph(
        node_id: MappedNodeId,
        node_count: usize,
        role: &str,
    ) -> Result<(), AlgorithmError> {
        let node_index = usize::try_from(node_id).map_err(|_| {
            AlgorithmError::InvalidGraph(format!("Invalid {role} node id: {node_id}"))
        })?;
        if node_index >= node_count {
            return Err(AlgorithmError::InvalidGraph(format!(
                "{role} node id out of range: {node_id} (node_count={node_count})"
            )));
        }
        Ok(())
    }

    /// Find the first shortest path using Dijkstra
    fn find_first_path(
        &self,
        graph: Option<&dyn Graph>,
        direction: u8,
        termination_flag: &TerminationFlag,
    ) -> Result<Option<MutablePathResult>, AlgorithmError> {
        self.shortest_path(
            self.source_node,
            self.target_node,
            graph,
            direction,
            None,
            termination_flag,
        )
    }

    #[allow(clippy::type_complexity)]
    fn shortest_path(
        &self,
        source: MappedNodeId,
        target: MappedNodeId,
        graph: Option<&dyn Graph>,
        direction: u8,
        extra_filter: Option<
            Box<dyn Fn(MappedNodeId, MappedNodeId, RelationshipIndex) -> bool + Send + Sync>,
        >,
        termination_flag: &TerminationFlag,
    ) -> Result<Option<MutablePathResult>, AlgorithmError> {
        let targets = create_targets(vec![target]);

        let mut storage =
            DijkstraStorageRuntime::new(source, self.track_relationships, self.concurrency, false)
                .with_weighted(self.weighted);

        if let Some(filter) = extra_filter {
            storage = storage.with_relationship_filter(filter);
        }

        let mut computation = DijkstraComputationRuntime::new(
            source,
            self.track_relationships,
            self.concurrency,
            false,
        );

        let mut progress_tracker = NoopProgressTracker;

        let result = storage.compute_dijkstra_with_context(
            &mut computation,
            targets,
            graph,
            direction,
            &mut progress_tracker,
            termination_flag,
        )?;
        let first = result.path_finding_result.paths().next().cloned();

        let Some(path) = first else {
            return Ok(None);
        };

        let relationship_ids = if self.track_relationships {
            path.relationship_ids
        } else {
            Vec::new()
        };

        Ok(Some(MutablePathResult::new(
            0,
            path.source_node,
            path.target_node,
            path.node_ids,
            relationship_ids,
            path.costs,
        )))
    }

    /// Generate candidate paths from a previous path
    fn generate_candidates(
        &self,
        computation: &mut YensComputationRuntime,
        prev_path: &MutablePathResult,
        k_shortest_paths: &[MutablePathResult],
        graph: Option<&dyn Graph>,
        direction: u8,
        termination_flag: &TerminationFlag,
    ) -> Result<Vec<MutablePathResult>, AlgorithmError> {
        let mut candidates = Vec::new();

        if prev_path.node_ids.len() < 2 {
            return Ok(candidates);
        }

        // Standard Yen plus Lawler's modification: selected candidate paths carry
        // the spur index where their next expansion may begin.
        let start_spur_index = prev_path.index as usize;
        let end_spur_index = prev_path.node_ids.len() - 1;
        if self.concurrency > 1 && end_spur_index.saturating_sub(start_spur_index) > 1 {
            return self.generate_candidates_parallel(
                computation,
                prev_path,
                k_shortest_paths,
                graph,
                direction,
                start_spur_index,
                end_spur_index,
                termination_flag,
            );
        }

        for spur_index in start_spur_index..end_spur_index {
            Self::ensure_running(termination_flag)?;
            computation.record_spur_search();
            if let Some(candidate) = self.generate_candidate_at_spur(
                computation,
                prev_path,
                k_shortest_paths,
                graph,
                direction,
                spur_index,
                termination_flag,
            )? {
                computation.record_candidate_generated();
                candidates.push(candidate);
            }
        }

        Ok(candidates)
    }

    fn generate_candidates_parallel(
        &self,
        computation: &mut YensComputationRuntime,
        prev_path: &MutablePathResult,
        k_shortest_paths: &[MutablePathResult],
        graph: Option<&dyn Graph>,
        direction: u8,
        start_spur_index: usize,
        end_spur_index: usize,
        termination_flag: &TerminationFlag,
    ) -> Result<Vec<MutablePathResult>, AlgorithmError> {
        let executor = Executor::new(Concurrency::of(self.concurrency));
        let results = executor
            .parallel_map(
                start_spur_index,
                end_spur_index,
                termination_flag,
                |spur_index| {
                    let mut local_computation = YensComputationRuntime::new(
                        self.source_node,
                        self.target_node,
                        self.k,
                        self.track_relationships,
                        1,
                    );

                    self.generate_candidate_at_spur(
                        &mut local_computation,
                        prev_path,
                        k_shortest_paths,
                        graph,
                        direction,
                        spur_index,
                        termination_flag,
                    )
                },
            )
            .map_err(|_| {
                AlgorithmError::Execution("Yen's spur expansion terminated".to_string())
            })?;

        let mut candidates = Vec::new();
        for result in results {
            computation.record_spur_search();
            if let Some(candidate) = result? {
                computation.record_candidate_generated();
                candidates.push(candidate);
            }
        }

        Ok(candidates)
    }

    fn generate_candidate_at_spur(
        &self,
        computation: &mut YensComputationRuntime,
        prev_path: &MutablePathResult,
        k_shortest_paths: &[MutablePathResult],
        graph: Option<&dyn Graph>,
        direction: u8,
        spur_index: usize,
        termination_flag: &TerminationFlag,
    ) -> Result<Option<MutablePathResult>, AlgorithmError> {
        let spur_node = prev_path.node_ids[spur_index];

        // Root path = prefix up to and including the spur node.
        let mut root_path = prev_path.sub_path(spur_index + 1);

        // Remove nodes in the root path (except spur node) to prevent loops.
        let removed_nodes: HashSet<MappedNodeId> = root_path
            .node_ids
            .iter()
            .copied()
            .take(root_path.node_ids.len().saturating_sub(1))
            .collect();

        let relationship_filterer = computation.prepare_relationship_filter(
            spur_node,
            prev_path,
            k_shortest_paths,
            spur_index,
        );

        let filter_removed_nodes = removed_nodes.clone();

        let filter: Box<
            dyn Fn(MappedNodeId, MappedNodeId, RelationshipIndex) -> bool + Send + Sync,
        > = Box::new(move |source, target, relationship_id| {
            if filter_removed_nodes.contains(&source) || filter_removed_nodes.contains(&target) {
                return false;
            }

            relationship_filterer.valid_relationship(source, target, relationship_id)
        });

        let spur_path = self.shortest_path(
            spur_node,
            self.target_node,
            graph,
            direction,
            Some(filter),
            termination_flag,
        )?;
        let Some(spur_path) = spur_path else {
            return Ok(None);
        };

        if self.track_relationships {
            root_path.append(&spur_path);
        } else {
            root_path.append_without_relationship_ids(&spur_path);
        }

        root_path.index = spur_index as u32;

        // Ensure the path is still source->target.
        root_path.source_node = self.source_node;
        root_path.target_node = self.target_node;

        Ok(Some(root_path))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::task::progress::{TaskProgressTracker, Tasks};
    use crate::types::prelude::DefaultGraphStore;
    use crate::types::random::{RandomGraphConfig, RandomRelationshipConfig};
    use std::sync::Arc;

    fn node(value: u64) -> MappedNodeId {
        MappedNodeId::new(value)
    }

    fn relationship(value: u64) -> RelationshipIndex {
        RelationshipIndex::new(value)
    }

    #[test]
    fn test_yens_storage_runtime_creation() {
        let storage = YensStorageRuntime::new(node(0), node(3), 5, true, 4);
        assert_eq!(storage.source_node, node(0));
        assert_eq!(storage.target_node, node(3));
        assert_eq!(storage.k, 5);
        assert!(storage.track_relationships);
        assert_eq!(storage.concurrency, 4);
    }

    #[test]
    fn test_yens_path_computation() {
        let config = RandomGraphConfig {
            seed: Some(42),
            node_count: 12,
            relationships: vec![RandomRelationshipConfig::new("REL", 0.8)],
            ..RandomGraphConfig::default()
        };

        let store = Arc::new(DefaultGraphStore::random(&config).unwrap());
        let graph = store.graph();

        let storage = YensStorageRuntime::new(node(0), node(5), 3, true, 1);
        let mut computation = YensComputationRuntime::new(node(0), node(5), 3, true, 1);

        let mut progress_tracker = TaskProgressTracker::with_concurrency(
            Tasks::leaf_with_volume("yens".to_string(), 3),
            1,
        );
        let termination_flag = TerminationFlag::running_true();

        let result = storage
            .compute_yens(
                &mut computation,
                Some(graph.as_ref()),
                0,
                &mut progress_tracker,
                &termination_flag,
            )
            .unwrap();

        assert!(result.path_count <= 3);

        // Paths should be unique.
        let unique: std::collections::HashSet<Vec<MappedNodeId>> =
            result.paths.iter().map(|p| p.node_ids.clone()).collect();
        assert_eq!(unique.len(), result.paths.len());
    }

    #[test]
    fn computes_ordered_mock_k_shortest_paths() {
        let storage = YensStorageRuntime::new(node(0), node(3), 3, false, 1);
        let mut computation = YensComputationRuntime::new(node(0), node(3), 3, false, 1);

        let mut progress_tracker = TaskProgressTracker::with_concurrency(
            Tasks::leaf_with_volume("yens".to_string(), 3),
            1,
        );
        let termination_flag = TerminationFlag::running_true();

        let result = storage
            .compute_yens(
                &mut computation,
                None,
                0,
                &mut progress_tracker,
                &termination_flag,
            )
            .unwrap();

        assert_eq!(result.path_count, 3);
        assert_eq!(
            result.paths[0].node_ids,
            vec![node(0), node(1), node(2), node(3)]
        );
        assert_eq!(result.paths[0].total_cost, 4.0);
        assert_eq!(result.paths[1].node_ids, vec![node(0), node(2), node(3)]);
        assert_eq!(result.paths[1].total_cost, 5.0);
        assert_eq!(result.paths[2].node_ids, vec![node(0), node(1), node(3)]);
        assert_eq!(result.paths[2].total_cost, 6.0);
        assert_eq!(result.spur_searches, 5);
        assert_eq!(result.candidates_generated, 2);
    }

    #[test]
    fn rejects_invalid_storage_contracts() {
        assert!(matches!(
            YensStorageRuntime::new(node(0), node(3), 0, false, 1).validate(100),
            Err(AlgorithmError::InvalidGraph(_))
        ));
        assert!(matches!(
            YensStorageRuntime::new(node(0), node(3), 3, false, 0).validate(100),
            Err(AlgorithmError::InvalidGraph(_))
        ));
        assert!(matches!(
            YensStorageRuntime::new(node(3), node(3), 3, false, 1).validate(100),
            Err(AlgorithmError::InvalidGraph(_))
        ));
        assert!(matches!(
            YensStorageRuntime::new(node(100), node(3), 3, false, 1).validate(100),
            Err(AlgorithmError::InvalidGraph(_))
        ));
        assert!(matches!(
            YensStorageRuntime::new(node(0), node(100), 3, false, 1).validate(100),
            Err(AlgorithmError::InvalidGraph(_))
        ));
    }

    #[test]
    fn rejects_pre_terminated_computation_before_work() {
        let storage = YensStorageRuntime::new(node(0), node(3), 3, false, 1);
        let mut computation = YensComputationRuntime::new(node(0), node(3), 3, false, 1);
        let mut progress_tracker = TaskProgressTracker::with_concurrency(
            Tasks::leaf_with_volume("yens".to_string(), 3),
            1,
        );
        let termination_flag = TerminationFlag::stop_running();

        let result = storage.compute_yens(
            &mut computation,
            None,
            0,
            &mut progress_tracker,
            &termination_flag,
        );

        assert!(
            matches!(result, Err(AlgorithmError::Execution(message)) if message.contains("terminated"))
        );
        assert_eq!(computation.paths_found_count(), 0);
        assert_eq!(computation.spur_search_count(), 0);
    }

    #[test]
    fn lawler_spur_index_skips_earlier_candidates() {
        let storage = YensStorageRuntime::new(node(0), node(3), 3, false, 1);
        let mut computation = YensComputationRuntime::new(node(0), node(3), 3, false, 1);
        let previous = MutablePathResult::new(
            1,
            node(0),
            node(3),
            vec![node(0), node(1), node(2), node(3)],
            vec![],
            vec![0.0, 1.0, 3.0, 4.0],
        );

        let termination_flag = TerminationFlag::running_true();
        let candidates = storage
            .generate_candidates(
                &mut computation,
                &previous,
                &[previous.clone()],
                None,
                0,
                &termination_flag,
            )
            .unwrap();

        let candidate_nodes: std::collections::HashSet<Vec<MappedNodeId>> =
            candidates.into_iter().map(|path| path.node_ids).collect();

        assert!(!candidate_nodes.contains(&vec![node(0), node(2), node(3)]));
        assert!(candidate_nodes.contains(&vec![node(0), node(1), node(3)]));
    }

    #[test]
    fn concurrency_setting_preserves_mock_path_order() {
        let single = compute_mock_paths(false, 1);
        let parallel = compute_mock_paths(false, 4);

        let single_paths: Vec<_> = single
            .paths
            .iter()
            .map(|path| (path.node_ids.clone(), path.total_cost))
            .collect();
        let parallel_paths: Vec<_> = parallel
            .paths
            .iter()
            .map(|path| (path.node_ids.clone(), path.total_cost))
            .collect();

        assert_eq!(parallel_paths, single_paths);
    }

    #[test]
    fn track_relationships_records_ids_without_changing_order() {
        let result = compute_mock_paths(true, 1);

        assert_eq!(result.path_count, 3);
        assert_eq!(
            result.paths[0].node_ids,
            vec![node(0), node(1), node(2), node(3)]
        );
        assert_eq!(
            result.paths[0].relationship_ids,
            vec![relationship(0), relationship(0), relationship(0)]
        );
        assert_eq!(result.paths[1].node_ids, vec![node(0), node(2), node(3)]);
        assert_eq!(
            result.paths[1].relationship_ids,
            vec![relationship(1), relationship(0)]
        );
        assert_eq!(result.paths[2].node_ids, vec![node(0), node(1), node(3)]);
        assert_eq!(
            result.paths[2].relationship_ids,
            vec![relationship(0), relationship(1)]
        );
    }

    #[test]
    fn generate_candidates_blocks_same_root_edges() {
        let storage = YensStorageRuntime::new(node(0), node(3), 3, true, 1);
        let mut computation = YensComputationRuntime::new(node(0), node(3), 3, true, 1);
        let previous = MutablePathResult::new(
            0,
            node(0),
            node(3),
            vec![node(0), node(1), node(2), node(3)],
            vec![relationship(0), relationship(0), relationship(0)],
            vec![0.0, 1.0, 3.0, 4.0],
        );

        let termination_flag = TerminationFlag::running_true();
        let candidates = storage
            .generate_candidates(
                &mut computation,
                &previous,
                &[previous.clone()],
                None,
                0,
                &termination_flag,
            )
            .unwrap();
        let candidate_nodes: std::collections::HashSet<Vec<MappedNodeId>> =
            candidates.into_iter().map(|path| path.node_ids).collect();

        assert!(candidate_nodes.contains(&vec![node(0), node(2), node(3)]));
        assert!(candidate_nodes.contains(&vec![node(0), node(1), node(3)]));
        assert!(!candidate_nodes.contains(&vec![node(0), node(1), node(2), node(3)]));
        assert_eq!(computation.spur_search_count(), 3);
        assert_eq!(computation.candidates_generated_count(), 2);
    }

    fn compute_mock_paths(track_relationships: bool, concurrency: usize) -> YensResult {
        let storage =
            YensStorageRuntime::new(node(0), node(3), 3, track_relationships, concurrency);
        let mut computation =
            YensComputationRuntime::new(node(0), node(3), 3, track_relationships, concurrency);
        let mut progress_tracker = TaskProgressTracker::with_concurrency(
            Tasks::leaf_with_volume("yens".to_string(), 3),
            concurrency,
        );
        let termination_flag = TerminationFlag::running_true();

        storage
            .compute_yens(
                &mut computation,
                None,
                0,
                &mut progress_tracker,
                &termination_flag,
            )
            .unwrap()
    }
}
