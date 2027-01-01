//! Graph bindings and physical Node/Link definitions from FQ Database.
//! Adapted from Microsoft FlowQuery; MIT notice: ../node/FLOWQUERY-LICENSE.
//! This is a caller-owned catalog, not graph-data CRUD or a process singleton.
//! Definition objects and their caches have the registry's runtime lifetime.

use super::{
    default_graph::{DefaultGraph, DEFAULT_GRAPH},
    gql_ir::Direction,
    source_provider::{SourceError, SourceResult},
};
use crate::collections::dataset::{link::physical::PhysicalLink, node::physical::PhysicalNode};
use std::{collections::BTreeMap, sync::Arc};
type EndpointKey = (Option<String>, Option<String>);

#[derive(Clone, Default)]
pub struct Database {
    graphs: BTreeMap<String, DefaultGraph>,
    nodes: BTreeMap<String, Arc<PhysicalNode>>,
    links: BTreeMap<String, BTreeMap<EndpointKey, Arc<PhysicalLink>>>,
}
impl Database {
    pub fn graphs(&self) -> &BTreeMap<String, DefaultGraph> {
        &self.graphs
    }
    pub fn default_graph(&self) -> Option<&DefaultGraph> {
        self.graphs.get(DEFAULT_GRAPH)
    }
    pub fn get_graph(&self, name: &str) -> Option<&DefaultGraph> {
        self.graphs.get(name)
    }
    pub fn bind_graph(&mut self, name: &str, graph: Option<DefaultGraph>) -> SourceResult<()> {
        if let Some(graph) = graph {
            if graph.graph_name() != name {
                return Err(SourceError::Capability(
                    "graph binding name differs from its namespace".into(),
                ));
            }
            self.graphs.insert(name.to_owned(), graph);
        } else {
            self.graphs.remove(name);
        }
        Ok(())
    }
}

impl Database {
    pub fn nodes(&self) -> &BTreeMap<String, Arc<PhysicalNode>> {
        &self.nodes
    }
    pub fn links(&self) -> &BTreeMap<String, BTreeMap<EndpointKey, Arc<PhysicalLink>>> {
        &self.links
    }
    pub fn add_node(&mut self, node: PhysicalNode) -> SourceResult<()> {
        let label = node
            .node()
            .label()
            .ok_or_else(|| SourceError::Request("Node label is null".into()))?
            .to_owned();
        if self
            .nodes
            .get(&label)
            .is_some_and(|old| old.is_static() || node.is_static())
        {
            return Err(SourceError::Request(format!(
                "Virtual node (:{label}) already exists; remove it first"
            )));
        }
        self.nodes.insert(label, Arc::new(node));
        Ok(())
    }
    pub fn get_node(&self, label: &str) -> Option<Arc<PhysicalNode>> {
        self.nodes.get(label).cloned()
    }
    pub(super) fn virtual_node(&self, label: &str) -> SourceResult<Arc<PhysicalNode>> {
        let definition = self.get_node(label).ok_or_else(|| {
            SourceError::Request(format!("no registered virtual Node for label {label}"))
        })?;
        if definition.node().graph().is_some() {
            return Err(SourceError::Request(format!(
                "virtual Node {label} is graph-qualified, use Path catalog resolution"
            )));
        }
        if definition
            .virtual_statement()
            .lock()
            .expect("VirtualStatement")
            .statement()
            .is_none()
        {
            return Err(SourceError::Request(format!(
                "Node {label} has no virtual statement"
            )));
        }
        Ok(definition)
    }
    pub fn remove_node(&mut self, label: &str) -> Option<Arc<PhysicalNode>> {
        self.nodes.remove(label)
    }
    pub fn refresh_node(&self, label: &str) -> SourceResult<()> {
        self.nodes
            .get(label)
            .ok_or_else(|| SourceError::Request(format!("Virtual node (:{label}) does not exist")))?
            .invalidate_cache();
        Ok(())
    }
    pub fn add_link(&mut self, link: PhysicalLink) -> SourceResult<()> {
        let kind = link
            .link()
            .link_type()
            .ok_or_else(|| SourceError::Request("Link type is null".into()))?
            .to_owned();
        // Endpoint labels in separate graphs can share a local spelling.
        let qualified = |node: &crate::collections::dataset::node::component::Node| {
            let label = node.label()?;
            Some(match node.graph() {
                Some(graph) => format!("{graph}.{label}"),
                None => label.to_owned(),
            })
        };
        let key = (
            link.link().source().and_then(qualified),
            link.link().target().and_then(qualified),
        );
        let definitions = self.links.entry(kind.clone()).or_default();
        if definitions
            .get(&key)
            .is_some_and(|old| old.is_static() || link.is_static())
        {
            return Err(SourceError::Request(format!(
                "Virtual Link [:{kind}] already exists for these endpoints; remove it first"
            )));
        }
        definitions.insert(key, Arc::new(link));
        Ok(())
    }
    pub fn get_link(
        &self,
        kind: &str,
        source_label: Option<&str>,
        target_label: Option<&str>,
    ) -> Option<Arc<PhysicalLink>> {
        self.links
            .get(kind)?
            .get(&(
                source_label.map(str::to_owned),
                target_label.map(str::to_owned),
            ))
            .cloned()
    }
    /// FlowQuery DataResolver.isRelationshipCompatible, restricted to the
    /// single unqualified Link table used by a Statement.
    pub(super) fn virtual_link(
        &self,
        kind: &str,
        source: Option<&str>,
        target: Option<&str>,
        direction: Option<Direction>,
    ) -> SourceResult<Arc<PhysicalLink>> {
        let arrow = match direction {
            Some(Direction::Outgoing) => "->",
            Some(Direction::Incoming) => "<-",
            None => "--",
        };
        let mut matches = self
            .links
            .get(kind)
            .into_iter()
            .flat_map(|entries| entries.values())
            .filter(|definition| {
                let link = definition.link();
                let left = link.source().and_then(|n| n.label());
                let right = link.target().and_then(|n| n.label());
                let matches = |a, b| {
                    source.is_none_or(|label| a == Some(label))
                        && target.is_none_or(|label| b == Some(label))
                };
                match direction {
                    Some(Direction::Outgoing) => matches(left, right),
                    Some(Direction::Incoming) => matches(right, left),
                    None => matches(left, right) || matches(right, left),
                }
            });
        let definition = matches.next().ok_or_else(|| {
            SourceError::Request(format!(
                "no compatible virtual Link {kind} for {source:?} {arrow} {target:?}"
            ))
        })?;
        if matches.next().is_some() {
            return Err(SourceError::Request(format!(
                "ambiguous virtual Link {kind} for {source:?} {arrow} {target:?}"
            )));
        }
        let link = definition.link();
        if [link.source(), link.target()]
            .into_iter()
            .flatten()
            .any(|node| node.graph().is_some())
        {
            return Err(SourceError::Request(format!(
                "virtual Link {kind} has graph-qualified endpoints, use Path catalog resolution"
            )));
        }
        if definition
            .virtual_statement()
            .lock()
            .expect("VirtualStatement")
            .statement()
            .is_none()
        {
            return Err(SourceError::Request(format!(
                "Link {kind} has no virtual statement"
            )));
        }
        Ok(definition.clone())
    }
    pub fn remove_link(
        &mut self,
        kind: &str,
        source_label: Option<&str>,
        target_label: Option<&str>,
    ) -> Option<Arc<PhysicalLink>> {
        let definitions = self.links.get_mut(kind)?;
        let removed = definitions.remove(&(
            source_label.map(str::to_owned),
            target_label.map(str::to_owned),
        ));
        if definitions.is_empty() {
            self.links.remove(kind);
        }
        removed
    }
    pub fn refresh_link(
        &self,
        kind: &str,
        source_label: Option<&str>,
        target_label: Option<&str>,
    ) -> SourceResult<()> {
        self.get_link(kind, source_label, target_label)
            .ok_or_else(|| {
                SourceError::Request(format!(
                    "Virtual Link [:{kind}] does not exist for these endpoints"
                ))
            })?
            .invalidate_cache();
        Ok(())
    }
}
