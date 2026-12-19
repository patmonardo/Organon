//! Deferred graph sources as Polars computations, not materialized record caches.
//!
//! Constructors check the identity-column schema without collecting rows. Source
//! producers must supply unique, non-null identities and valid endpoints; call
//! `collect_graph` to validate those data invariants before treating arbitrary
//! external sources as a KnowledgeGraph. Sources describe one graph namespace.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use super::kg::{strings, KnowledgeGraph, KnowledgeGraphError};
use crate::collections::backends::polars::{
    PolarsNodePropertyValues, PolarsRelationshipPropertyValues,
};
use crate::collections::dataframe::pl::{DataType, IdxCa, IdxSize, PolarsError, PolarsResult};
use crate::collections::dataframe::{col, lit, GDSExpr, GDSLazyFrame};
use crate::collections::dataset::link::component::Link as Computation;
use crate::collections::dataset::{link::object::Link, node::object::Node};
use crate::config::GraphStoreConfig;
use crate::projection::RelationshipType;
use crate::types::graph::id_map::{MappedNodeId, OriginalNodeId};
use crate::types::graph_store::{
    Capabilities, DatabaseId, DatabaseInfo, DatabaseLocation, DefaultGraphStore,
    GraphSnapshotIdentity, GraphStoreError, GraphStoreRead, TypedRelationshipInput,
};
use crate::types::schema::{Direction, MutableGraphSchema};

fn check(mut frame: GDSLazyFrame, keys: &[&str]) -> PolarsResult<GDSLazyFrame> {
    let schema = frame.collect_schema()?;
    for key in keys {
        if schema.get(*key) != Some(&DataType::String) {
            return Err(PolarsError::SchemaMismatch(
                format!("graph source requires string column `{key}`").into(),
            ));
        }
    }
    Ok(frame)
}

/// A node definition backed by a lazy computation. Properties remain columns.
#[derive(Clone)]
pub struct NodeSource {
    computation: Computation,
}

impl NodeSource {
    pub fn matching(mut self, pattern: &super::gql_ir::NodePattern) -> PolarsResult<Self> {
        self.computation = self.computation.matching_node(pattern)?;
        Ok(self)
    }
    pub fn from_lazy(frame: GDSLazyFrame) -> PolarsResult<Self> {
        Ok(Self {
            computation: Computation::new(check(frame, &["id"])?),
        })
    }
    pub fn scan(&self) -> GDSLazyFrame {
        self.computation.lazyframe().clone()
    }
    /// Predicate in the source's own column vocabulary, before pattern aliases.
    pub fn filter(mut self, predicate: GDSExpr) -> Self {
        self.computation = self.computation.filter(predicate);
        self
    }
    pub fn lookup(&self, id: &str) -> GDSLazyFrame {
        self.scan().filter(col("id").eq(lit(id.to_owned())))
    }
}

/// A directed Link definition backed by a lazy computation.
#[derive(Clone)]
pub struct LinkSource {
    computation: Computation,
}

impl LinkSource {
    pub fn of_types(mut self, types: &[&str]) -> Self {
        self.computation = self.computation.of_types(types);
        self
    }
    pub fn with_property_constraint(mut self, name: &str, value: GDSExpr) -> PolarsResult<Self> {
        self.computation = self.computation.with_property_constraint(name, value)?;
        Ok(self)
    }
    pub fn from_lazy(frame: GDSLazyFrame) -> PolarsResult<Self> {
        Ok(Self {
            computation: Computation::new(check(frame, &["id", "source", "target"])?),
        })
    }
    pub fn scan(&self) -> GDSLazyFrame {
        self.computation.lazyframe().clone()
    }
    pub fn filter(mut self, predicate: GDSExpr) -> Self {
        self.computation = self.computation.filter(predicate);
        self
    }
    pub fn outgoing(&self, id: &str) -> GDSLazyFrame {
        self.computation
            .clone()
            .at_endpoint(id, super::gql_ir::Direction::Outgoing)
            .into_lazyframe()
    }
    pub fn incoming(&self, id: &str) -> GDSLazyFrame {
        self.computation
            .clone()
            .at_endpoint(id, super::gql_ir::Direction::Incoming)
            .into_lazyframe()
    }
}

impl Node {
    pub fn source(&self) -> NodeSource {
        NodeSource {
            computation: Computation::new(self.dataframe().lazy()),
        }
    }
}

impl Link {
    pub fn source(&self) -> LinkSource {
        LinkSource {
            computation: Computation::new(self.dataframe().lazy()),
        }
    }
}

/// The Node and Link computations against which a pattern is lowered.
#[derive(Clone)]
pub struct GraphSources {
    pub nodes: NodeSource,
    pub links: LinkSource,
}

#[derive(Debug, thiserror::Error)]
pub enum GraphStoreProjectionError {
    #[error(transparent)]
    Source(#[from] KnowledgeGraphError),
    #[error(transparent)]
    Store(#[from] GraphStoreError),
}

/// An immutable graph projection with a reversible mapping for Dataset node IDs.
/// The numeric IDs are local to this snapshot.
#[derive(Debug, Clone)]
pub struct GraphStoreProjection {
    store: Arc<DefaultGraphStore>,
    node_ids: Vec<Arc<str>>,
    original_ids: HashMap<Arc<str>, OriginalNodeId>,
}

impl GraphStoreProjection {
    pub fn store(&self) -> Arc<DefaultGraphStore> {
        self.store.clone()
    }

    pub fn mapped_node_id(&self, dataset_id: &str) -> Option<MappedNodeId> {
        let original = *self.original_ids.get(dataset_id)?;
        self.store.nodes().to_mapped_node_id(original)
    }

    pub fn dataset_node_id(&self, mapped: MappedNodeId) -> Option<&str> {
        let original = self.store.nodes().to_original_node_id(mapped)?;
        let row = usize::try_from(original.get()).ok()?;
        self.node_ids.get(row).map(AsRef::as_ref)
    }
}

impl GraphSources {
    pub fn new(nodes: NodeSource, links: LinkSource) -> Self {
        Self { nodes, links }
    }
    /// Explicit materialization boundary, including identity/endpoint validation.
    pub fn collect_graph(&self) -> Result<KnowledgeGraph, KnowledgeGraphError> {
        KnowledgeGraph::new(
            self.nodes.scan().collect_frame()?,
            self.links.scan().collect_frame()?,
        )
    }

    /// Collect the Node and Link computations into a store for graph algorithms.
    /// Link types use `_type` then `kind`, with an empty type for untyped Links.
    /// Node and Link properties retain their native Polars column types.
    pub fn collect_graph_store(
        &self,
        identity: GraphSnapshotIdentity,
    ) -> Result<GraphStoreProjection, GraphStoreProjectionError> {
        let graph = self.collect_graph()?;
        let node_ids: Vec<Arc<str>> = strings(graph.nodes(), "id", "nodes")?
            .into_iter()
            .map(Arc::from)
            .collect();
        let node_count = i64::try_from(node_ids.len()).map_err(|_| {
            GraphStoreError::InvalidOperation("Dataset node count exceeds GDS ID space".to_owned())
        })?;
        let numeric_ids = (0..node_count).map(OriginalNodeId::new);
        let original_ids: HashMap<_, _> =
            node_ids.iter().cloned().zip(numeric_ids.clone()).collect();
        let links = graph.links().dataframe();
        let link_type = |name| {
            links
                .column(name)
                .ok()
                .filter(|column| column.dtype() != &DataType::Null)
                .map(|column| column.str())
                .transpose()
                .map_err(KnowledgeGraphError::from)
        };
        let (types, kinds) = (link_type("_type")?, link_type("kind")?);
        let mut schema = MutableGraphSchema::empty();
        let mut link_rows_by_type =
            HashMap::<RelationshipType, Vec<(OriginalNodeId, usize)>>::new();
        let relationships = graph
            .link_component()
            .entries()?
            .into_iter()
            .map(|link| {
                let kind = types
                    .and_then(|types| types.get(link.row()))
                    .or_else(|| kinds.and_then(|kinds| kinds.get(link.row())))
                    .unwrap_or_default();
                let relationship_type = RelationshipType::of(kind);
                let source = original_ids[link.source()];
                link_rows_by_type
                    .entry(relationship_type.clone())
                    .or_default()
                    .push((source, link.row()));
                schema
                    .relationship_schema_mut()
                    .add_relationship_type(relationship_type.clone(), Direction::Directed);
                TypedRelationshipInput {
                    relationship_type,
                    source,
                    target: original_ids[link.target()],
                }
            })
            .collect::<Vec<_>>();
        let database_info = DatabaseInfo::new(
            DatabaseId::new(identity.graph_name().value()),
            DatabaseLocation::InMemory,
        );
        let mut store = DefaultGraphStore::try_from_inputs(
            GraphStoreConfig::default(),
            identity,
            database_info,
            schema.build(),
            Capabilities::default(),
            numeric_ids,
            relationships,
            &HashSet::new(),
        )?;
        // The constructor maps node IDs in input order, which is the row order
        // of the collected Node table and its property columns.
        for column in graph.nodes().dataframe().columns() {
            crate::types::graph_store::GraphStore::add_node_property(
                &mut store,
                HashSet::new(),
                column.name().as_str(),
                Arc::new(PolarsNodePropertyValues::new(column.clone())),
            )?;
        }
        for (kind, mut rows) in link_rows_by_type {
            // RelationshipTopology stores each type in source-node order and
            // preserves input order within each source, including parallel links.
            rows.sort_by_key(|&(source, _)| source);
            let indices = rows
                .into_iter()
                .map(|(_, row)| IdxSize::try_from(row))
                .collect::<Result<Vec<_>, _>>()
                .map_err(|_| {
                    GraphStoreError::InvalidOperation(
                        "Dataset link row exceeds Polars index space".to_owned(),
                    )
                })?;
            let links = links
                .take(&IdxCa::from_vec("".into(), indices))
                .map_err(KnowledgeGraphError::from)?;
            for column in links.columns() {
                crate::types::graph_store::GraphStore::add_relationship_property(
                    &mut store,
                    kind.clone(),
                    column.name().as_str(),
                    Arc::new(PolarsRelationshipPropertyValues::new(column.clone())),
                )?;
            }
        }
        Ok(GraphStoreProjection {
            store: Arc::new(store),
            node_ids,
            original_ids,
        })
    }
}

impl KnowledgeGraph {
    pub fn sources(&self) -> GraphSources {
        GraphSources::new(
            self.node_component().source(),
            self.link_component().source(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::pl::{DataFrame, NamedFrom, Series};
    use crate::collections::dataframe::GDSDataFrame;
    use crate::collections::graphframe::gql::parse_match;
    use crate::collections::graphframe::GraphFrame;
    use crate::procedures::pathfinding::bfs::BfsFacade;

    fn frame(columns: Vec<(&str, Vec<&str>)>) -> GDSLazyFrame {
        GDSDataFrame::new(
            DataFrame::new(
                columns[0].1.len(),
                columns
                    .into_iter()
                    .map(|(name, values)| Series::new(name.into(), values).into())
                    .collect(),
            )
            .unwrap(),
        )
        .lazy()
    }

    #[test]
    fn baseframe_components_own_pattern_execution_and_replay() {
        use crate::collections::dataset::base_frame::{gql_ir::AstNode, BaseFrame};
        let nodes = BaseFrame::of(GDSDataFrame::new(
            frame(vec![("id", vec!["a", "b"]), ("name", vec!["Ada", "Ben"])])
                .collect()
                .unwrap(),
        ));
        let links = BaseFrame::of(GDSDataFrame::new(
            frame(vec![
                ("id", vec!["ab"]),
                ("source", vec!["a"]),
                ("target", vec!["b"]),
            ])
            .collect()
            .unwrap(),
        ));
        let sources = GraphSources::new(
            nodes.node().graph_nodes().unwrap(),
            links.node().graph_links().unwrap(),
        );
        let query = AstNode::from(parse_match("MATCH (a)-->(b) RETURN b.name").unwrap());
        // Also exercise deferred inspection directly through the real Link/Path Components.
        let computation = Computation::match_pattern(&query, &sources).unwrap();
        let path = crate::collections::dataset::path::component::Path::from_link(&computation);
        assert_eq!(path.optimized().unwrap().schema().len(), 1);
        let result = BaseFrame::match_pattern(&query, &sources).unwrap();
        assert_eq!(result.node().row_count(), 1);
        assert_eq!(
            result
                .node()
                .dataframe()
                .dataframe()
                .column("b.name")
                .unwrap()
                .str()
                .unwrap()
                .get(0),
            Some("Ben")
        );
        assert!(result.path().plan().kinds().contains(&"Join"));
        assert!(result.link().lazyframe().plan().kinds().contains(&"Join"));
        assert_eq!(
            result.path().collect().unwrap().fingerprint(),
            result.node().fingerprint()
        );
        assert_eq!(nodes.node().row_count(), 2);
        assert_eq!(links.node().row_count(), 1);
    }

    #[test]
    fn virtual_definitions_and_predicates_remain_in_the_match_plan() {
        let nodes = NodeSource::from_lazy(
            frame(vec![("raw_id", vec!["a", "b", "c"])]).select_exprs(vec![
                col("raw_id").alias("id"),
                lit("virtual name").alias("name"),
            ]),
        )
        .unwrap()
        .filter(col("id").neq(lit("c")));
        let links = LinkSource::from_lazy(frame(vec![
            ("id", vec!["ab1", "ab2", "ac"]),
            ("source", vec!["a", "a", "a"]),
            ("target", vec!["b", "b", "c"]),
        ]))
        .unwrap()
        .filter(col("target").neq(lit("c")));
        assert_eq!(nodes.lookup("b").collect().unwrap().height(), 1);
        assert_eq!(links.incoming("b").collect().unwrap().height(), 2);
        assert_eq!(links.outgoing("a").collect().unwrap().height(), 2);
        let sources = GraphSources::new(nodes, links);
        let q = parse_match("MATCH (a)-->(b) RETURN b.name").unwrap();
        let lazy = q.lower_sources(&sources).unwrap();
        let kinds = lazy.plan().kinds();
        assert!(kinds.contains(&"Join"));
        assert!(kinds.contains(&"Filter"));
        let result = lazy.collect().unwrap();
        assert_eq!(
            result
                .column("b.name")
                .unwrap()
                .str()
                .unwrap()
                .iter()
                .collect::<Vec<_>>(),
            [Some("virtual name"), Some("virtual name")]
        );
        // Explicit collection establishes the stronger KnowledgeGraph contract.
        let graph = sources.collect_graph().unwrap();
        assert_eq!(graph.nodes().dataframe().height(), 2);
        assert_eq!(graph.links().dataframe().height(), 2);
    }

    #[test]
    fn source_schema_and_materialized_graph_integrity_are_separate_checks() {
        assert!(NodeSource::from_lazy(frame(vec![("other", vec!["a"])])).is_err());
        assert!(LinkSource::from_lazy(frame(vec![("id", vec!["ab"])])).is_err());
        let sources = GraphSources::new(
            NodeSource::from_lazy(frame(vec![("id", vec!["a", "a"])])).unwrap(),
            LinkSource::from_lazy(frame(vec![
                ("id", vec!["ab"]),
                ("source", vec!["a"]),
                ("target", vec!["b"]),
            ]))
            .unwrap(),
        );
        assert!(matches!(
            sources.collect_graph(),
            Err(KnowledgeGraphError::DuplicateId { .. })
        ));
        let sources = GraphSources::new(
            NodeSource::from_lazy(frame(vec![("id", vec!["a"])])).unwrap(),
            sources.links,
        );
        assert!(matches!(
            sources.collect_graph(),
            Err(KnowledgeGraphError::MissingEndpoint { .. })
        ));
        assert!(matches!(
            sources.collect_graph_store(GraphSnapshotIdentity::new("graph", "invalid", 0)),
            Err(GraphStoreProjectionError::Source(
                KnowledgeGraphError::MissingEndpoint { .. }
            ))
        ));
    }

    #[test]
    fn dataset_graph_sources_supply_bfs_and_resolve_dataset_ids() {
        let sources = GraphSources::new(
            NodeSource::from_lazy(frame(vec![("id", vec!["c", "a", "b", "isolated"])])).unwrap(),
            LinkSource::from_lazy(frame(vec![
                ("id", vec!["ab-1", "ab-2", "bc", "ca"]),
                ("source", vec!["a", "a", "b", "c"]),
                ("target", vec!["b", "b", "c", "a"]),
                ("kind", vec!["CITES", "CITES", "MENTIONS", "FILTERED"]),
            ]))
            .unwrap()
            .filter(col("id").neq(lit("ca"))),
        );
        let projection = sources
            .collect_graph_store(GraphSnapshotIdentity::new("citations", "test", 0))
            .unwrap();
        let store = projection.store();
        let graph = GraphFrame::new(store.clone()).unwrap();
        assert_eq!(graph.node_count().unwrap(), 4);
        assert_eq!(graph.relationship_count().unwrap(), 3);
        assert_eq!(
            store.relationship_count_for_type(&RelationshipType::of("CITES")),
            2
        );
        assert_eq!(
            store.relationship_count_for_type(&RelationshipType::of("MENTIONS")),
            1
        );
        let reached: Vec<_> = BfsFacade::new(store)
            .source_node(projection.mapped_node_id("a").unwrap())
            .target_node(projection.mapped_node_id("c").unwrap())
            .stream_mapped()
            .unwrap()
            .map(|result| {
                let id = projection.dataset_node_id(result.target).unwrap();
                (id, result.cost)
            })
            .collect();
        assert_eq!(reached, [("a", 0.0), ("b", 1.0), ("c", 2.0)]);
        assert_eq!(projection.mapped_node_id("missing"), None);
    }
}
