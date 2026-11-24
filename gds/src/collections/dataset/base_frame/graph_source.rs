//! Deferred graph sources as Polars computations, not materialized record caches.
//!
//! Constructors check the identity-column schema without collecting rows. Source
//! producers must supply unique, non-null identities and valid endpoints; call
//! `collect_graph` to validate those data invariants before treating arbitrary
//! external sources as a KnowledgeGraph. Sources describe one graph namespace.

use super::kg::{KnowledgeGraph, KnowledgeGraphError};
use crate::collections::dataframe::pl::{DataType, PolarsError, PolarsResult};
use crate::collections::dataframe::{col, lit, GDSDataFrame, GDSExpr, GDSLazyFrame};
use crate::collections::dataset::link::component::Link as Computation;
use crate::collections::dataset::{link::object::Link, node::object::Node};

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

impl GraphSources {
    pub fn new(nodes: NodeSource, links: LinkSource) -> Self {
        Self { nodes, links }
    }
    /// Explicit materialization boundary, including identity/endpoint validation.
    pub fn collect_graph(&self) -> Result<KnowledgeGraph, KnowledgeGraphError> {
        KnowledgeGraph::new(
            GDSDataFrame::new(self.nodes.scan().collect()?),
            GDSDataFrame::new(self.links.scan().collect()?),
        )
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
    use crate::collections::graphframe::gql::parse_match;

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
                .into_iter()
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
    }
}
