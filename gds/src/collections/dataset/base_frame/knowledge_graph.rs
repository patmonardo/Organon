//! DataFrame-backed Node, Link, and Path vocabulary for an Oculus KnowledgeGraph.
//!
//! The node frame has a non-null, unique string `id`; the link frame has
//! non-null, unique string `id`, `source`, and `target`. Other columns remain
//! on their source frames. A Path is a directed walk, not an executable Plan
//! or a logical proof. This small API is independent of the GDS GraphStore.

use std::collections::HashSet;

use crate::collections::dataframe::pl::PolarsError;
use crate::collections::dataframe::GDSDataFrame;

pub use crate::collections::dataset::link::{Link, LinkEntry};
pub use crate::collections::dataset::node::{Node, NodeEntry};
pub use crate::collections::dataset::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum KnowledgeGraphError {
    #[error("invalid KnowledgeGraph DataFrame: {0}")]
    DataFrame(#[from] PolarsError),
    #[error("{frame}.{column} is null at row {row}")]
    Null {
        frame: &'static str,
        column: &'static str,
        row: usize,
    },
    #[error("duplicate {kind} id `{id}`")]
    DuplicateId { kind: &'static str, id: String },
    #[error("link `{link}` has unknown {endpoint} node `{node}`")]
    MissingEndpoint {
        link: String,
        endpoint: &'static str,
        node: String,
    },
    #[error("node `{0}` is not in the KnowledgeGraph")]
    UnknownNode(String),
    #[error("link `{0}` is not in the KnowledgeGraph")]
    UnknownLink(String),
    #[error("link `{link}` starts at `{actual}`, not at the current node `{expected}`")]
    DisconnectedPath {
        link: String,
        expected: String,
        actual: String,
    },
    #[error("invalid Path DataFrame: {0}")]
    InvalidPathFrame(String),
}

/// A standalone directed KnowledgeGraph whose two DataFrames are authoritative.
/// Construction validates identity and endpoint integrity; it does not create
/// a parallel graph store or change the DataFrames' property columns.
#[derive(Debug, Clone)]
pub struct KnowledgeGraph {
    nodes: Node,
    links: Link,
}

pub(crate) fn strings(
    frame: &GDSDataFrame,
    name: &'static str,
    frame_name: &'static str,
) -> Result<Vec<String>, KnowledgeGraphError> {
    frame
        .dataframe()
        .column(name)?
        .str()?
        .into_iter()
        .enumerate()
        .map(|(row, value)| {
            value.map(str::to_owned).ok_or(KnowledgeGraphError::Null {
                frame: frame_name,
                column: name,
                row,
            })
        })
        .collect()
}

impl KnowledgeGraph {
    /// Validate the DataFrame identities and all directed Link endpoints.
    pub fn new(nodes: GDSDataFrame, links: GDSDataFrame) -> Result<Self, KnowledgeGraphError> {
        Self::from_components(Node::new(nodes)?, Link::new(links)?)
    }

    /// Assemble independently constructed Components and validate their relation.
    pub fn from_components(nodes: Node, links: Link) -> Result<Self, KnowledgeGraphError> {
        let node_ids = strings(nodes.dataframe(), "id", "nodes")?;
        let node_ids: HashSet<_> = node_ids.iter().map(String::as_str).collect();
        for link in links.entries()? {
            for (endpoint, node) in [("source", link.source()), ("target", link.target())] {
                if !node_ids.contains(node) {
                    return Err(KnowledgeGraphError::MissingEndpoint {
                        link: link.id().to_owned(),
                        endpoint,
                        node: node.to_owned(),
                    });
                }
            }
        }
        Ok(Self { nodes, links })
    }

    pub fn node_component(&self) -> &Node {
        &self.nodes
    }
    pub fn link_component(&self) -> &Link {
        &self.links
    }
    pub fn nodes(&self) -> &GDSDataFrame {
        self.nodes.dataframe()
    }
    pub fn links(&self) -> &GDSDataFrame {
        self.links.dataframe()
    }
    pub fn node(&self, id: &str) -> Result<Option<NodeEntry>, KnowledgeGraphError> {
        self.nodes.get(id)
    }
    pub fn link(&self, id: &str) -> Result<Option<LinkEntry>, KnowledgeGraphError> {
        self.links.get(id)
    }

    /// Resolve an ordered list of link IDs as a directed Path from `start`.
    /// Distinct IDs preserve parallel links and their individual provenance.
    pub fn path<'a>(
        &self,
        start: &str,
        link_ids: impl IntoIterator<Item = &'a str>,
    ) -> Result<Path, KnowledgeGraphError> {
        let start_node = self
            .node(start)?
            .ok_or_else(|| KnowledgeGraphError::UnknownNode(start.to_owned()))?;
        let mut nodes = vec![start_node];
        let mut links = Vec::new();
        for id in link_ids {
            let link = self
                .link(id)?
                .ok_or_else(|| KnowledgeGraphError::UnknownLink(id.to_owned()))?;
            let current = nodes.last().expect("a Path always has a start");
            if link.source() != current.id() {
                return Err(KnowledgeGraphError::DisconnectedPath {
                    link: link.id().to_owned(),
                    expected: current.id().to_owned(),
                    actual: link.source().to_owned(),
                });
            }
            let target = self
                .node(link.target())?
                .ok_or_else(|| KnowledgeGraphError::UnknownNode(link.target().to_owned()))?;
            nodes.push(target);
            links.push(link);
        }
        Path::from_resolved(nodes, links)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::pl::{DataFrame, NamedFrom, Series};

    fn frame(columns: Vec<(&str, Vec<&str>)>) -> GDSDataFrame {
        GDSDataFrame::new(
            DataFrame::new(
                columns.first().map_or(0, |(_, v)| v.len()),
                columns
                    .into_iter()
                    .map(|(name, values)| Series::new(name.into(), values).into())
                    .collect(),
            )
            .unwrap(),
        )
    }

    fn graph() -> KnowledgeGraph {
        KnowledgeGraph::new(
            frame(vec![
                ("id", vec!["bowl", "empty", "cat"]),
                ("label", vec!["bowl", "empty", "cat"]),
            ]),
            frame(vec![
                ("id", vec!["l1", "l2", "l3"]),
                ("source", vec!["cat", "bowl", "bowl"]),
                ("target", vec!["bowl", "empty", "cat"]),
                ("kind", vec!["attends", "has_state", "related"]),
            ]),
        )
        .unwrap()
    }

    #[test]
    fn knowledge_graph_path_preserves_order_rows_and_cycles() {
        let graph = graph();
        let path = graph.path("cat", ["l1", "l2"]).unwrap();
        assert_eq!(
            path.nodes().iter().map(NodeEntry::id).collect::<Vec<_>>(),
            ["cat", "bowl", "empty"]
        );
        assert_eq!(
            path.links().iter().map(LinkEntry::id).collect::<Vec<_>>(),
            ["l1", "l2"]
        );
        assert_eq!(path.links()[1].row(), 1);
        let table = path.dataframe().dataframe();
        assert_eq!(table.height(), 3);
        assert_eq!(
            table.column("node_id").unwrap().str().unwrap().get(2),
            Some("empty")
        );
        assert_eq!(
            table
                .column("incoming_link_id")
                .unwrap()
                .str()
                .unwrap()
                .get(0),
            None
        );
        assert_eq!(
            table
                .column("incoming_link_id")
                .unwrap()
                .str()
                .unwrap()
                .get(2),
            Some("l2")
        );
        assert_eq!(graph.node_component().dataframe().height(), 3);
        assert_eq!(graph.link_component().dataframe().height(), 3);
        let mut saved = path.dataframe().clone();
        saved
            .dataframe_mut()
            .with_column(Series::new("note".into(), ["start", "middle", "end"]).into())
            .unwrap();
        let restored = Path::from_dataframe(&graph, saved).unwrap();
        assert_eq!(restored.nodes(), path.nodes());
        assert_eq!(restored.links(), path.links());
        assert!(restored
            .dataframe()
            .column_names()
            .contains(&"note".to_string()));
        let mut wrong = path.dataframe().clone();
        wrong
            .dataframe_mut()
            .with_column(Series::new("node_id".into(), ["cat", "empty", "bowl"]).into())
            .unwrap();
        assert!(matches!(
            Path::from_dataframe(&graph, wrong),
            Err(KnowledgeGraphError::InvalidPathFrame(_))
        ));
        assert_eq!(
            graph
                .links()
                .dataframe()
                .column("kind")
                .unwrap()
                .str()
                .unwrap()
                .get(path.links()[1].row()),
            Some("has_state")
        );
        let cycle = graph.path("cat", ["l1", "l3", "l1"]).unwrap();
        assert_eq!(cycle.end().id(), "bowl");
        assert_eq!(cycle.len(), 3);
        let empty = graph.path("cat", std::iter::empty()).unwrap();
        assert!(empty.is_empty());
        assert_eq!(empty.start(), empty.end());
    }

    #[test]
    fn knowledge_graph_refuses_invalid_walks() {
        let graph = graph();
        assert!(matches!(
            graph.path("cat", ["l2"]),
            Err(KnowledgeGraphError::DisconnectedPath { .. })
        ));
        assert!(matches!(
            graph.path("cat", ["missing"]),
            Err(KnowledgeGraphError::UnknownLink(_))
        ));
        assert!(matches!(
            graph.path("missing", std::iter::empty()),
            Err(KnowledgeGraphError::UnknownNode(_))
        ));
    }

    #[test]
    fn knowledge_graph_checks_identity_and_endpoint_integrity() {
        let nodes = frame(vec![("id", vec!["cat", "cat"])]);
        let links = frame(vec![("id", vec![]), ("source", vec![]), ("target", vec![])]);
        assert!(matches!(
            KnowledgeGraph::new(nodes, links),
            Err(KnowledgeGraphError::DuplicateId { kind: "node", .. })
        ));
        let nodes = frame(vec![("id", vec!["cat"])]);
        let links = frame(vec![
            ("id", vec!["l"]),
            ("source", vec!["cat"]),
            ("target", vec!["missing"]),
        ]);
        assert!(matches!(
            KnowledgeGraph::new(nodes, links),
            Err(KnowledgeGraphError::MissingEndpoint { .. })
        ));
    }
}
