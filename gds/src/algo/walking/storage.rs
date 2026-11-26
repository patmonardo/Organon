//! CollapsePath storage runtime.
//!
//! Translation source: `org.neo4j.gds.walking.CollapsePathAlgorithmFactory`.
//!
//! Responsible for constructing per-relationship-type graph views and invoking
//! the computation runtime.

use super::spec::{CollapsePathConfig, CollapsePathResult, CollapsePathStats};
use super::CollapsePathComputationRuntime;
use crate::projection::{Orientation, RelationshipType};
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::ProgressTracker;
use crate::types::graph::Graph;
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::{GraphName, GraphStore, ShellStoreControl};
use crate::types::schema::Direction;
use std::collections::HashSet;
use std::sync::Arc;

pub struct CollapsePathStorageRuntime {
    concurrency: usize,
}

impl CollapsePathStorageRuntime {
    pub fn new(concurrency: usize) -> Self {
        Self { concurrency }
    }

    pub fn compute<Store>(
        &self,
        graph_store: &Store,
        config: &CollapsePathConfig,
        computation: &mut CollapsePathComputationRuntime,
    ) -> Result<CollapsePathResult<Store>, String>
    where
        Store: GraphStore + ShellStoreControl,
    {
        let termination_flag = TerminationFlag::running_true();
        let mut progress_tracker = crate::task::progress::NoopProgressTracker;
        self.compute_with_controls(
            graph_store,
            config,
            computation,
            &termination_flag,
            &mut progress_tracker,
        )
    }

    pub fn compute_with_controls<Store>(
        &self,
        graph_store: &Store,
        config: &CollapsePathConfig,
        computation: &mut CollapsePathComputationRuntime,
        termination_flag: &TerminationFlag,
        progress_tracker: &mut dyn ProgressTracker,
    ) -> Result<CollapsePathResult<Store>, String>
    where
        Store: GraphStore + ShellStoreControl,
    {
        config.validate()?;
        if self.concurrency == 0 {
            return Err("concurrency must be greater than zero".into());
        }

        let progress_volume = graph_store
            .node_count()
            .saturating_mul(config.path_templates.len());
        progress_tracker.begin_subtask_with_volume(progress_volume);

        let result = self.compute_inner(
            graph_store,
            config,
            computation,
            termination_flag,
            progress_tracker,
        );

        match &result {
            Ok(_) => progress_tracker.end_subtask(),
            Err(_) => progress_tracker.end_subtask_with_failure(),
        }

        result
    }

    fn compute_inner<Store>(
        &self,
        graph_store: &Store,
        config: &CollapsePathConfig,
        computation: &mut CollapsePathComputationRuntime,
        termination_flag: &TerminationFlag,
        progress_tracker: &mut dyn ProgressTracker,
    ) -> Result<CollapsePathResult<Store>, String>
    where
        Store: GraphStore + ShellStoreControl,
    {
        let outgoing = Self::plan_outgoing(
            graph_store,
            config,
            computation,
            termination_flag,
            progress_tracker,
        )?;
        let edges_for_result: Vec<(u64, u64)> = outgoing
            .iter()
            .enumerate()
            .flat_map(|(source_index, targets)| {
                let source = u64::try_from(source_index)
                    .expect("validated collapse-path source index must fit u64");
                targets.iter().map(move |target| (source, target.get()))
            })
            .collect();

        let store = graph_store
            .with_added_relationship_type(
                GraphName::new(&config.mutate_graph_name),
                RelationshipType::of(&config.mutate_relationship_type),
                outgoing,
                Direction::Directed,
            )
            .map_err(|e| e.to_string())?;

        Ok(CollapsePathResult {
            graph_name: config.mutate_graph_name.clone(),
            mutate_relationship_type: config.mutate_relationship_type.clone(),
            node_count: GraphStore::node_count(&store) as u64,
            relationship_count: GraphStore::relationship_count(&store) as u64,
            edges: edges_for_result,
            graph_store: store,
        })
    }

    fn plan_outgoing(
        graph_store: &(impl crate::types::graph_store::GraphStoreRead + ?Sized),
        config: &CollapsePathConfig,
        computation: &CollapsePathComputationRuntime,
        termination_flag: &TerminationFlag,
        progress_tracker: &mut dyn ProgressTracker,
    ) -> Result<Vec<Vec<MappedNodeId>>, String> {
        if !termination_flag.running() {
            return Err("CollapsePath terminated".to_string());
        }

        let mut path_template_graphs: Vec<Vec<Arc<dyn Graph>>> = Vec::new();

        for path in &config.path_templates {
            if path.is_empty() {
                return Err(
                    "Each path template must contain at least one relationship type".to_string(),
                );
            }

            let mut graphs_for_path: Vec<Arc<dyn Graph>> = Vec::new();
            let mut expected_node_count: Option<usize> = None;

            for rel_name in path {
                let rel_type = RelationshipType::of(rel_name);
                let mut rel_set = HashSet::new();
                rel_set.insert(rel_type);

                let graph = graph_store
                    .get_graph_with_types_and_orientation(&rel_set, Orientation::Natural)
                    .map_err(|e| {
                        format!("failed to build graph for relationship type '{rel_name}': {e}")
                    })?;

                if let Some(expected) = expected_node_count {
                    if graph.node_count() != expected {
                        return Err(format!(
                            "path template mixes relationship types with differing node counts (expected {expected}, got {})",
                            graph.node_count()
                        ));
                    }
                } else {
                    expected_node_count = Some(graph.node_count());
                }

                graphs_for_path.push(graph);
            }

            path_template_graphs.push(graphs_for_path);
        }

        let edges =
            computation.compute_with_controls(&path_template_graphs, termination_flag, |done| {
                progress_tracker.log_progress(done)
            })?;
        build_outgoing(graph_store.node_count(), edges)
    }

    pub(crate) fn preview(
        graph_store: &(impl crate::types::graph_store::GraphStoreRead + ?Sized),
        config: &CollapsePathConfig,
    ) -> Result<CollapsePathStats, String> {
        config.validate()?;
        let outgoing = Self::plan_outgoing(
            graph_store,
            config,
            &CollapsePathComputationRuntime::new(config.allow_self_loops),
            &TerminationFlag::running_true(),
            &mut crate::task::progress::NoopProgressTracker,
        )?;
        let output_type = RelationshipType::of(&config.mutate_relationship_type);
        let previous = graph_store.relationship_count_for_type(&output_type);
        let added = outgoing.iter().map(Vec::len).sum::<usize>();
        if previous != added
            && !graph_store
                .relationship_property_keys_for_type(&output_type)
                .is_empty()
        {
            return Err(format!("cannot replace '{output_type}' with a different relationship count while retaining its properties"));
        }
        Ok(CollapsePathStats {
            graph_name: config.mutate_graph_name.clone(),
            mutate_relationship_type: config.mutate_relationship_type.clone(),
            node_count: graph_store.node_count() as u64,
            relationship_count: (graph_store.relationship_count() - previous + added) as u64,
        })
    }

    pub fn concurrency(&self) -> usize {
        self.concurrency
    }
}

fn build_outgoing(
    node_count: usize,
    mut edges: Vec<(u64, u64)>,
) -> Result<Vec<Vec<MappedNodeId>>, String> {
    let mut outgoing: Vec<Vec<MappedNodeId>> = vec![Vec::new(); node_count];
    for (src, tgt) in edges.drain(..) {
        let src_usize = usize::try_from(src)
            .map_err(|_| format!("edge source {src} exceeds the dense index range"))?;
        let tgt_usize = usize::try_from(tgt)
            .map_err(|_| format!("edge target {tgt} exceeds the dense index range"))?;
        if src_usize >= node_count || tgt_usize >= node_count {
            return Err(format!(
                "edge ({src},{tgt}) is out of bounds for node_count={node_count}"
            ));
        }
        outgoing[src_usize].push(MappedNodeId::new(tgt));
    }

    for adj in outgoing.iter_mut() {
        adj.sort_unstable();
        adj.dedup();
    }

    Ok(outgoing)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::GraphStoreConfig;
    use crate::types::graph::MappedNodeId;
    use crate::types::graph::RelationshipTopology;
    use crate::types::graph::SimpleIdMap;
    use crate::types::graph_store::{
        Capabilities, DatabaseId, DatabaseInfo, DatabaseLocation, DefaultGraphStore,
    };
    use crate::types::schema::{GraphSchema, MutableGraphSchema, NodeLabel};
    use std::collections::{HashMap, HashSet};

    fn build_store() -> DefaultGraphStore {
        let cfg = GraphStoreConfig::default();
        let graph_name = GraphName::new("g");
        let db_info = DatabaseInfo::new(
            DatabaseId::new("test-db"),
            DatabaseLocation::remote("localhost", 7687, None, None),
        );
        let capabilities = Capabilities::default();

        let mut schema = MutableGraphSchema::empty();
        schema.node_schema_mut().add_label(NodeLabel::all_nodes());
        let rel = RelationshipType::of("R1");
        schema
            .relationship_schema_mut()
            .add_relationship_type(rel.clone(), Direction::Directed);
        let schema: GraphSchema = schema.build();

        let id_map = SimpleIdMap::from_original_ids([0, 1, 2]);

        let outgoing = vec![
            vec![MappedNodeId::new(1)],
            vec![MappedNodeId::new(2)],
            vec![],
        ];
        let mut topologies = HashMap::new();
        topologies.insert(rel, RelationshipTopology::new(outgoing, None));

        DefaultGraphStore::new(
            cfg,
            graph_name,
            db_info,
            schema,
            capabilities,
            id_map,
            topologies,
        )
    }

    #[test]
    fn adds_collapsed_relationship_type() {
        let store = build_store();
        let mut computation = CollapsePathComputationRuntime::new(false);
        let runtime = CollapsePathStorageRuntime::new(2);

        let config = CollapsePathConfig {
            path_templates: vec![vec!["R1".to_string(), "R1".to_string()]],
            mutate_relationship_type: "C".to_string(),
            mutate_graph_name: "g_collapsed".to_string(),
            allow_self_loops: false,
            concurrency: 2,
        };

        let result = runtime.compute(&store, &config, &mut computation).unwrap();
        assert_eq!(result.graph_name, "g_collapsed");
        assert_eq!(result.mutate_relationship_type, "C");
        assert_eq!(
            result.relationship_count,
            store.relationship_count() as u64 + 1
        );

        let rel_graph = result
            .graph_store
            .get_graph_with_types_and_orientation(
                &HashSet::from([RelationshipType::of("C")]),
                Orientation::Natural,
            )
            .unwrap();

        let mut edges: Vec<(u64, u64)> = Vec::new();
        let fallback = rel_graph.default_property_value();
        for src in 0..rel_graph.node_count() {
            let source = MappedNodeId::try_from(src)
                .expect("walking test source index must fit a mapped node ID");
            for cursor in rel_graph.stream_relationships(source, fallback) {
                edges.push((source.get(), cursor.target_id().get()));
            }
        }

        assert_eq!(edges, vec![(0, 2)]);
    }

    #[test]
    fn rejects_zero_concurrency() {
        let store = build_store();
        let mut computation = CollapsePathComputationRuntime::new(false);
        let runtime = CollapsePathStorageRuntime::new(0);
        let mut progress_tracker = crate::task::progress::NoopProgressTracker;
        let termination = TerminationFlag::running_true();

        let config = CollapsePathConfig {
            path_templates: vec![vec!["R1".to_string(), "R1".to_string()]],
            mutate_relationship_type: "C".to_string(),
            mutate_graph_name: "g_collapsed".to_string(),
            allow_self_loops: false,
            concurrency: 0,
        };

        let error = runtime
            .compute_with_controls(
                &store,
                &config,
                &mut computation,
                &termination,
                &mut progress_tracker,
            )
            .expect_err("zero concurrency should be rejected");

        assert!(error.contains("concurrency"));
    }

    #[test]
    fn controlled_compute_honors_termination() {
        let store = build_store();
        let mut computation = CollapsePathComputationRuntime::new(false);
        let runtime = CollapsePathStorageRuntime::new(1);
        let mut progress_tracker = crate::task::progress::NoopProgressTracker;
        let termination = TerminationFlag::stop_running();

        let config = CollapsePathConfig {
            path_templates: vec![vec!["R1".to_string(), "R1".to_string()]],
            mutate_relationship_type: "C".to_string(),
            mutate_graph_name: "g_collapsed".to_string(),
            allow_self_loops: false,
            concurrency: 1,
        };

        let error = runtime
            .compute_with_controls(
                &store,
                &config,
                &mut computation,
                &termination,
                &mut progress_tracker,
            )
            .expect_err("terminated computation should fail");

        assert!(error.contains("terminated"));
    }
}
