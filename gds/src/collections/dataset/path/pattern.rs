//! FlowQuery Pattern: an alternating Node/Link chain and its traversal.
//! Adapted from Microsoft FlowQuery; MIT notice: ../node/FLOWQUERY-LICENSE.
//! TS generators become an explicit Rust cursor, as in Node and Link.

use crate::collections::dataframe::pl::{PolarsError, PolarsResult};
use crate::collections::dataset::{
    base_frame::{ast_node::AstNode, graph_source::GraphSources},
    link::{component::Link, match_collector::LinkMatchRecord, scope::LinkScope},
    node::{component::Node, object::NodeRecord},
};
use std::collections::BTreeMap;

#[derive(Clone)]
pub enum PatternElement {
    Node(Node),
    Link(Link),
}
impl From<Node> for PatternElement {
    fn from(node: Node) -> Self {
        Self::Node(node)
    }
}
impl From<Link> for PatternElement {
    fn from(link: Link) -> Self {
        Self::Link(link)
    }
}

#[derive(Debug, Clone)]
pub enum PatternItem {
    Node(NodeRecord),
    Link(LinkMatchRecord),
}
#[derive(Debug, Clone)]
pub struct PatternValue {
    pub elements: Vec<PatternItem>,
}

pub(crate) fn error(message: impl Into<String>) -> PolarsError {
    PolarsError::ComputeError(message.into().into())
}

pub struct Pattern {
    identifier: Option<String>,
    chain: Vec<PatternElement>,
    scope: LinkScope,
    value: Option<PatternValue>,
    depth: usize,
    started: bool,
    need_start: bool,
    finished: bool,
    // One suspended Relationship.find / target.find call per chain Link.
    targets: Vec<Option<(String, String)>>,
    claims: Vec<Option<String>>,
    outer_bindings: BTreeMap<String, Option<NodeRecord>>,
}
impl Default for Pattern {
    fn default() -> Self {
        Self::new()
    }
}
impl Clone for Pattern {
    fn clone(&self) -> Self {
        let mut result = Self::new();
        result.identifier = self.identifier.clone();
        for element in &self.chain {
            result.add_element(element.clone()).expect("valid chain");
        }
        result
    }
}
impl Pattern {
    pub fn new() -> Self {
        Self {
            identifier: None,
            chain: Vec::new(),
            scope: LinkScope::default(),
            value: None,
            depth: 0,
            started: false,
            need_start: true,
            finished: false,
            targets: Vec::new(),
            claims: Vec::new(),
            outer_bindings: BTreeMap::new(),
        }
    }
    pub fn identifier(&self) -> Option<&str> {
        self.identifier.as_deref()
    }
    pub fn set_identifier(&mut self, identifier: Option<String>) {
        self.identifier = identifier;
    }
    pub fn chain(&self) -> &[PatternElement] {
        &self.chain
    }
    pub fn add_element(&mut self, element: impl Into<PatternElement>) -> PolarsResult<()> {
        let mut element = element.into();
        if self.chain.last().is_some_and(|last| {
            matches!(
                (last, &element),
                (PatternElement::Node(_), PatternElement::Node(_))
                    | (PatternElement::Link(_), PatternElement::Link(_))
            )
        }) {
            return Err(error(
                "Cannot add two consecutive elements of the same type to the graph pattern",
            ));
        }
        self.reset();
        match &mut element {
            PatternElement::Node(node) => node.reset(),
            PatternElement::Link(link) => {
                link.reset();
                link.join_pattern_scope(self.scope.clone());
            }
        }
        self.chain.push(element);
        Ok(())
    }
    pub fn set_relationship_scope(&mut self, scope: LinkScope) {
        self.reset();
        for element in &mut self.chain {
            if let PatternElement::Link(link) = element {
                link.set_scope(scope.clone());
            }
        }
        self.scope = scope;
    }
    pub fn start_node(&self) -> PolarsResult<&Node> {
        match self.chain.first() {
            Some(PatternElement::Node(node)) => Ok(node),
            _ => Err(error("Pattern does not start with a node")),
        }
    }
    pub fn end_node(&self) -> PolarsResult<&Node> {
        match self.chain.last() {
            Some(PatternElement::Node(node)) => Ok(node),
            _ => Err(error("Pattern does not end with a node")),
        }
    }
    pub fn verify(&self) -> PolarsResult<()> {
        self.start_node()?;
        self.end_node()?;
        for element in &self.chain {
            if let PatternElement::Link(link) = element {
                if link.hops().max != 1 || link.hops().min > 1 {
                    return Err(error(
                        "Pattern variable-hop traversal is not implemented yet",
                    ));
                }
            }
        }
        Ok(())
    }
    pub fn fetch_data(&mut self, sources: &GraphSources) -> PolarsResult<()> {
        let mut resolver =
            crate::collections::dataset::base_frame::data_resolver::DataResolver::new(sources);
        let result = self.fetch_data_with(&mut resolver);
        let closed = resolver.close().map_err(
            crate::collections::dataset::base_frame::source_provider::SourceError::into_polars,
        );
        result.and(closed)
    }
    /// Patterns share a query resolver/cache, while every element receives an
    /// independent Data cursor. Resolve only the element kinds actually used.
    pub fn fetch_data_with(
        &mut self,
        resolver: &mut crate::collections::dataset::base_frame::data_resolver::DataResolver,
    ) -> PolarsResult<()> {
        self.reset();
        for element in &mut self.chain {
            match element {
                PatternElement::Node(node) => node.set_data(resolver.get_node_data()?),
                PatternElement::Link(link) => link.set_data(Some(resolver.get_link_data()?)),
            }
        }
        Ok(())
    }
    pub fn value(&self) -> Option<&PatternValue> {
        self.value.as_ref()
    }
    pub fn values(&self) -> impl Iterator<Item = &PatternItem> {
        self.value.iter().flat_map(|value| value.elements.iter())
    }
    pub fn bindings(&self) -> BTreeMap<String, NodeRecord> {
        self.chain
            .iter()
            .filter_map(|element| match element {
                PatternElement::Node(node) => {
                    Some((node.identifier()?.to_owned(), node.value()?.clone()))
                }
                _ => None,
            })
            .collect()
    }
    pub(crate) fn set_outer_bindings(&mut self, bindings: BTreeMap<String, Option<NodeRecord>>) {
        self.reset();
        self.outer_bindings = bindings;
    }
    fn node(&self, position: usize) -> &Node {
        match &self.chain[position] {
            PatternElement::Node(node) => node,
            _ => unreachable!(),
        }
    }
    fn node_mut(&mut self, position: usize) -> &mut Node {
        match &mut self.chain[position] {
            PatternElement::Node(node) => node,
            _ => unreachable!(),
        }
    }
    fn link_mut(&mut self, depth: usize) -> &mut Link {
        match &mut self.chain[depth * 2 + 1] {
            PatternElement::Link(link) => link,
            _ => unreachable!(),
        }
    }
    fn accepts_binding(&self, position: usize) -> PolarsResult<bool> {
        let node = self.node(position);
        let Some(identifier) = node.identifier() else {
            return Ok(true);
        };
        let record = node.value().expect("bound candidate");
        if let Some(existing) = self.outer_bindings.get(identifier) {
            return match existing {
                Some(existing) => Ok(
                    existing.id()? == record.id()? && existing.namespace() == record.namespace()
                ),
                None => Ok(false), // A bound null is not an unbound variable.
            };
        }
        let existing = self.chain[..position]
            .iter()
            .find_map(|element| match element {
                PatternElement::Node(prior) if prior.identifier() == Some(identifier) => {
                    prior.value()
                }
                _ => None,
            });
        match existing {
            Some(existing) => {
                Ok(existing.id()? == record.id()? && existing.namespace() == record.namespace())
            }
            None => Ok(true),
        }
    }

    fn release(&mut self, depth: usize) {
        if let Some(key) = self.claims[depth].take() {
            self.link_mut(depth).release(&key);
        }
        self.targets[depth] = None;
    }
    pub fn reset(&mut self) {
        for depth in 0..self.claims.len() {
            self.release(depth);
        }
        for element in &mut self.chain {
            match element {
                PatternElement::Node(node) => node.reset(),
                PatternElement::Link(link) => link.reset(),
            }
        }
        self.targets.clear();
        self.claims.clear();
        self.value = None;
        self.depth = 0;
        self.started = false;
        self.need_start = true;
        self.finished = false;
    }
    fn publish(&mut self) {
        self.value = Some(PatternValue {
            elements: self
                .chain
                .iter()
                .map(|element| match element {
                    PatternElement::Node(node) => {
                        PatternItem::Node(node.value().expect("bound node").clone())
                    }
                    PatternElement::Link(link) => PatternItem::Link(link.matches()[0].clone()),
                })
                .collect(),
        });
    }
    /// Resume FQ's nested candidate generators. A true result leaves all chain
    /// elements bound until the next call or reset; claims survive that yield.
    pub fn next(&mut self) -> PolarsResult<bool> {
        let result = self.advance();
        if result.is_err() {
            self.reset();
        }
        result
    }
    fn advance(&mut self) -> PolarsResult<bool> {
        self.verify()?;
        self.value = None;
        if self.finished {
            return Ok(false);
        }
        let links = self.chain.len() / 2;
        if !self.started {
            self.reset();
            self.started = true;
            self.targets = vec![None; links];
            self.claims = vec![None; links];
        }
        loop {
            if self.need_start {
                let mut found = false;
                while self.node_mut(0).next()? {
                    if self.accepts_binding(0)? {
                        found = true;
                        break;
                    }
                }
                if !found {
                    self.finished = true;
                    return Ok(false);
                }
                if links == 0 {
                    self.publish();
                    return Ok(true);
                }
                self.need_start = false;
                self.depth = 0;
                self.link_mut(0).reset();
            }
            let depth = self.depth;
            let target_position = (depth + 1) * 2;
            if let Some((id, origin)) = self.targets[depth].clone() {
                let mut found = false;
                while self.node_mut(target_position).find(&id, 0, Some(&origin))? {
                    if self.accepts_binding(target_position)? {
                        found = true;
                        break;
                    }
                }
                if found {
                    let target = self.node(target_position).clone();
                    self.link_mut(depth).set_target(Some(target.clone()));
                    self.link_mut(depth).set_end_node(&target);
                    if depth + 1 == links {
                        self.publish();
                        return Ok(true);
                    }
                    self.depth += 1;
                    let child = self.depth;
                    self.link_mut(child).reset();
                    continue;
                }
                self.release(depth);
            }
            let source = self.node(depth * 2).clone();
            let record = source.value().expect("bound source");
            let id = record.id()?.to_owned();
            let origin = record.namespace().to_owned();
            self.link_mut(depth).set_source(Some(source));
            if self.link_mut(depth).find(&id, 0, Some(&origin))? {
                let link = self.link_mut(depth);
                let row = link.current_record(0).expect("bound link");
                if let Some(key) = link.claim(&row) {
                    let target_id = row.next_id(link.direction()).to_owned();
                    let target_origin = row.endpoint_namespace(link.direction(), false).to_owned();
                    self.claims[depth] = Some(key);
                    self.targets[depth] = Some((target_id, target_origin));
                    self.node_mut(target_position).reset();
                }
                continue;
            }
            if depth == 0 {
                self.need_start = true;
            } else {
                self.depth -= 1;
            }
        }
    }
    pub fn traverse(&mut self) -> PatternTraversal<'_> {
        self.reset();
        PatternTraversal {
            pattern: self,
            finished: false,
        }
    }
}
impl Drop for Pattern {
    fn drop(&mut self) {
        self.reset();
    }
}
impl AstNode for Pattern {
    type Value = PatternValue;
    fn value(&self) -> Option<&PatternValue> {
        self.value.as_ref()
    }
}
pub struct PatternTraversal<'a> {
    pattern: &'a mut Pattern,
    finished: bool,
}
impl Iterator for PatternTraversal<'_> {
    type Item = PolarsResult<PatternValue>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.finished {
            return None;
        }
        match self.pattern.next() {
            Ok(true) => Some(Ok(self.pattern.value().expect("yielded pattern").clone())),
            Ok(false) => {
                self.finished = true;
                None
            }
            Err(error) => {
                self.finished = true;
                Some(Err(error))
            }
        }
    }
}
impl Drop for PatternTraversal<'_> {
    fn drop(&mut self) {
        self.pattern.reset();
    }
}
