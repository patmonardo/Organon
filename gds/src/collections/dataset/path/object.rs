//! PathObject: an ordered directed walk with a DataFrame representation.
use crate::collections::dataframe::pl::{DataFrame, NamedFrom, Series};
use crate::collections::dataframe::GDSDataFrame;
use crate::collections::dataset::base_frame::kg::{KnowledgeGraph, KnowledgeGraphError};
use crate::collections::dataset::link::object::{Link, LinkEntry};
use crate::collections::dataset::node::object::{Node, NodeEntry};

/// Each DataFrame row is a node position; the first has no incoming Link.
/// Repeated nodes and links are valid, and a zero-link Path retains its start.
#[derive(Debug, Clone)]
pub struct PathObject {
    nodes: Vec<NodeEntry>,
    links: Vec<LinkEntry>,
    dataframe: GDSDataFrame,
}
impl PathObject {
    /// Resolve a directed walk over the graph's Node and Link components.
    pub fn resolve<'a>(
        node: &Node,
        link: &Link,
        start: &str,
        link_ids: impl IntoIterator<Item = &'a str>,
    ) -> Result<Self, KnowledgeGraphError> {
        let start_node = node
            .get(start)?
            .ok_or_else(|| KnowledgeGraphError::UnknownNode(start.to_owned()))?;
        let mut nodes = vec![start_node];
        let mut links = Vec::new();
        for id in link_ids {
            let edge = link
                .get(id)?
                .ok_or_else(|| KnowledgeGraphError::UnknownLink(id.to_owned()))?;
            let current = nodes.last().expect("a Path always has a start");
            if edge.source() != current.id() {
                return Err(KnowledgeGraphError::DisconnectedPath {
                    link: edge.id().to_owned(),
                    expected: current.id().to_owned(),
                    actual: edge.source().to_owned(),
                });
            }
            let target = node
                .get(edge.target())?
                .ok_or_else(|| KnowledgeGraphError::UnknownNode(edge.target().to_owned()))?;
            nodes.push(target);
            links.push(edge);
        }
        Self::from_resolved(nodes, links)
    }

    /// Interpret an ordered Path DataFrame against a KnowledgeGraph, retaining
    /// any additional columns after validating the nodes and Links it names.
    pub fn from_dataframe(
        graph: &KnowledgeGraph,
        dataframe: GDSDataFrame,
    ) -> Result<Self, KnowledgeGraphError> {
        let table = dataframe.dataframe();
        if table.height() == 0 {
            return Err(KnowledgeGraphError::InvalidPathFrame(
                "a Path needs a starting node".into(),
            ));
        }
        let positions = table.column("position")?.u64()?;
        let nodes = table.column("node_id")?.str()?;
        let incoming = table.column("incoming_link_id")?.str()?;
        let start = nodes.get(0).ok_or_else(|| {
            KnowledgeGraphError::InvalidPathFrame("the starting node is null".into())
        })?;
        if incoming.get(0).is_some() {
            return Err(KnowledgeGraphError::InvalidPathFrame(
                "the starting node cannot have an incoming Link".into(),
            ));
        }
        let mut link_ids = Vec::new();
        for row in 0..table.height() {
            if positions.get(row) != Some(row as u64) {
                return Err(KnowledgeGraphError::InvalidPathFrame(format!(
                    "position at row {row} is not {row}"
                )));
            }
            if row > 0 {
                link_ids.push(incoming.get(row).ok_or_else(|| {
                    KnowledgeGraphError::InvalidPathFrame(format!(
                        "incoming Link at row {row} is null"
                    ))
                })?);
            }
        }
        let mut path = Self::resolve(
            graph.node_component(),
            graph.link_component(),
            start,
            link_ids,
        )?;
        for (row, node) in path.nodes.iter().enumerate() {
            if nodes.get(row) != Some(node.id()) {
                return Err(KnowledgeGraphError::InvalidPathFrame(format!(
                    "node at row {row} does not match the Link traversal"
                )));
            }
        }
        path.dataframe = dataframe;
        Ok(path)
    }

    fn from_resolved(
        nodes: Vec<NodeEntry>,
        links: Vec<LinkEntry>,
    ) -> Result<Self, KnowledgeGraphError> {
        let positions: Vec<u64> = (0..nodes.len()).map(|n| n as u64).collect();
        let node_ids: Vec<&str> = nodes.iter().map(NodeEntry::id).collect();
        let incoming: Vec<Option<&str>> = std::iter::once(None)
            .chain(links.iter().map(|link| Some(link.id())))
            .collect();
        let table = DataFrame::new(
            nodes.len(),
            vec![
                Series::new("position".into(), positions).into(),
                Series::new("node_id".into(), node_ids).into(),
                Series::new("incoming_link_id".into(), incoming).into(),
            ],
        )?;
        Ok(Self {
            nodes,
            links,
            dataframe: GDSDataFrame::new(table),
        })
    }
    pub fn dataframe(&self) -> &GDSDataFrame {
        &self.dataframe
    }
    pub fn nodes(&self) -> &[NodeEntry] {
        &self.nodes
    }
    pub fn links(&self) -> &[LinkEntry] {
        &self.links
    }
    pub fn start(&self) -> &NodeEntry {
        &self.nodes[0]
    }
    pub fn end(&self) -> &NodeEntry {
        self.nodes.last().expect("a Path always has a start")
    }
    pub fn len(&self) -> usize {
        self.links.len()
    }
    pub fn is_empty(&self) -> bool {
        self.links.is_empty()
    }
}

/// Compatibility name for existing KnowledgeGraph callers.
pub type Path = PathObject;
