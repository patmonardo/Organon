//! FlowQuery Pattern: an alternating Node/Link chain and its traversal.
//! Adapted from Microsoft FlowQuery; MIT notice: ../node/FLOWQUERY-LICENSE.
//! TS generators become an explicit Rust cursor, as in Node and Link.

mod batch;
mod deferred;
mod range;
use crate::collections::dataframe::pl::{PolarsError, PolarsResult};
use crate::collections::dataframe::GDSExpr;
use crate::collections::dataset::base_frame::{
    data_resolver::{DataResolver, TraversalPlan, TraversalStart},
    source_provider::SourceArguments,
};
use crate::collections::dataset::{
    base_frame::{ast_node::AstNode, graph_source::GraphSources},
    link::{component::Link, match_collector::LinkMatchRecord, scope::LinkScope},
    node::{component::Node, data::NodeData, object::NodeRecord},
};
pub(super) use deferred::Reads;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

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

impl PatternValue {
    /// Count actual Link occurrences after expanding hop ranges.
    pub fn length(&self) -> usize {
        self.relationships().count()
    }

    /// Keep revisits and all intermediate Nodes in traversal order.
    pub fn nodes(&self) -> impl Iterator<Item = &NodeRecord> {
        self.elements.iter().filter_map(|item| match item {
            PatternItem::Node(node) => Some(node),
            PatternItem::Link(_) => None,
        })
    }

    /// Borrow each traversed Link, including unnamed hops.
    pub fn relationships(&self) -> impl Iterator<Item = &LinkMatchRecord> {
        self.elements.iter().filter_map(|item| match item {
            PatternItem::Link(link) => Some(link),
            PatternItem::Node(_) => None,
        })
    }
}

pub(crate) fn error(message: impl Into<String>) -> PolarsError {
    PolarsError::ComputeError(message.into().into())
}

struct Hop {
    anchor: NodeRecord,
    candidate: Option<HopCandidate>,
    provider: Option<range::Level>,
}

struct HopCandidate {
    endpoint: (String, String),
    claim: String,
}

#[derive(Default)]
struct Segment {
    hops: Vec<Hop>,
    intermediate: Option<NodeData>,
    target: Option<(String, String)>,
    batch: Option<batch::Siblings>,
}

pub struct Pattern {
    identifier: Option<String>,
    chain: Vec<PatternElement>,
    pub(super) traversal_plan: Option<TraversalPlan>,
    deferred: BTreeMap<usize, PatternElement>,
    provider_elements: BTreeSet<usize>,
    pending_starts: VecDeque<NodeRecord>,
    scope: LinkScope,
    value: Option<PatternValue>,
    depth: usize,
    started: bool,
    need_start: bool,
    finished: bool,
    needs_resolution: bool,
    segments: Vec<Segment>,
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
        result.needs_resolution = self.needs_resolution;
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
            traversal_plan: None,
            deferred: BTreeMap::new(),
            provider_elements: BTreeSet::new(),
            pending_starts: VecDeque::new(),
            scope: LinkScope::default(),
            value: None,
            depth: 0,
            started: false,
            need_start: true,
            finished: false,
            needs_resolution: false,
            segments: Vec::new(),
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
                let bounds = link.hops();
                let valid_max =
                    usize::try_from(bounds.max).is_ok_and(|max| max > 0 && bounds.min <= max);
                if bounds.max != -1 && !valid_max {
                    return Err(error(
                        "Pattern requires a valid bounded hop range or an unbounded maximum (-1) for variable-hop traversal",
                    ));
                }
            }
        }
        Ok(())
    }
    /// Specialize a fresh chain, preserving the template and its live cursor.
    pub(super) fn for_input(
        &self,
        lookup: &mut impl FnMut(&str, &str) -> PolarsResult<GDSExpr>,
    ) -> PolarsResult<Self> {
        let mut pattern = self.clone();
        for element in &mut pattern.chain {
            element.specialize(lookup)?;
        }
        Ok(pattern)
    }

    pub fn fetch_data(&mut self, sources: &GraphSources) -> PolarsResult<()> {
        let mut resolver = DataResolver::new(sources);
        let result = self.fetch_data_with(&mut resolver);
        let closed = resolver.close().map_err(
            crate::collections::dataset::base_frame::source_provider::SourceError::into_polars,
        );
        result.and(closed)
    }
    /// Patterns share a query resolver/cache, while every element receives an
    /// independent Data cursor. Resolve only the element kinds actually used.
    pub fn fetch_data_with(&mut self, resolver: &mut DataResolver) -> PolarsResult<()> {
        self.fetch_data_with_args(resolver, None)
    }
    /// Bind parameters for this execution only. A reset replays the same scope.
    pub fn fetch_data_with_args(
        &mut self,
        resolver: &mut DataResolver,
        args: Option<&SourceArguments>,
    ) -> PolarsResult<()> {
        self.prepare_arguments(args)?;
        self.resolve_data(resolver, args)
    }
    pub(super) fn prepare_arguments(&mut self, args: Option<&SourceArguments>) -> PolarsResult<()> {
        self.reset();
        self.needs_resolution = true;
        for element in &mut self.chain {
            match element {
                PatternElement::Node(node) => node.bind_arguments(args)?,
                PatternElement::Link(link) => link.bind_arguments(args)?,
            }
        }
        Ok(())
    }
    pub(super) fn resolve_data(
        &mut self,
        resolver: &mut DataResolver,
        args: Option<&SourceArguments>,
    ) -> PolarsResult<()> {
        for index in 0..self.chain.len() {
            if !self.deferred.contains_key(&index) && !self.provider_elements.contains(&index) {
                self.resolve_element(index, resolver, args)?;
            }
        }
        self.needs_resolution = false;
        Ok(())
    }
    fn resolve_element(
        &mut self,
        index: usize,
        resolver: &mut DataResolver,
        args: Option<&SourceArguments>,
    ) -> PolarsResult<()> {
        let (before, rest) = self.chain.split_at_mut(index);
        let (element, after) = rest.split_first_mut().expect("chain index");
        match element {
            PatternElement::Node(node) => {
                let data = if index == 0
                    && (after.is_empty()
                        || self.provider_elements.contains(&1)
                        || !node.where_terms.is_empty())
                {
                    resolver.resolve_start(node, args)?
                } else {
                    resolver.resolve_node(Some(node), args)?
                };
                node.set_resolved_data(data)
            }
            PatternElement::Link(link) => {
                let left = match before.last() {
                    Some(PatternElement::Node(n)) => Some(n),
                    _ => link.source(),
                };
                let right = match after.first() {
                    Some(PatternElement::Node(n)) => Some(n),
                    _ => link.target(),
                };
                let data = resolver.resolve_link(Some(link), left, right, args)?;
                link.set_resolved_data(Some(data));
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

    // Use the execution chain so reversed walks prefetch the physical
    // destination. Keep the anchor buffer separately borrowable.
    fn provider_hop(chain: &[PatternElement], depth: usize) -> (&Link, &Node) {
        let offset = 2 * depth + 1;
        match (&chain[offset], &chain[offset + 1]) {
            (PatternElement::Link(link), PatternElement::Node(target)) => (link, target),
            _ => unreachable!("verified alternating chain"),
        }
    }

    fn fixed_provider(&self, depth: usize) -> bool {
        self.provider_elements.contains(&(depth * 2 + 1))
            && !Self::provider_hop(&self.chain, depth).0.hops().multi()
    }

    fn next_start(&mut self, reads: Option<&mut Reads<'_>>) -> PolarsResult<bool> {
        if !self.fixed_provider(0) {
            while self.node_mut(0).next()? {
                if self.accepts_binding(0)? {
                    return Ok(true);
                }
            }
            return Ok(false);
        }
        // Buffer occurrences, not just IDs. The Link index can then replay
        // each anchor in traversal order even if the provider reorders rows.
        if self.pending_starts.is_empty() {
            let reads = reads.expect("provider hop planned with a live resolver");
            let limit = reads.resolver.source_context().max_batch_size();
            while self.pending_starts.len() < limit && self.node_mut(0).next()? {
                if self.accepts_binding(0)? {
                    let anchor = self.node(0).value().expect("bound source").clone();
                    self.pending_starts.push_back(anchor);
                }
            }
            if self.pending_starts.is_empty() {
                return Ok(false);
            }
            let (link, target) = Self::provider_hop(&self.chain, 0);
            let (links, nodes) = reads.resolver.expand_hop(
                self.pending_starts.make_contiguous(),
                link,
                target,
                0,
                reads.args,
            )?;
            self.link_mut(0).set_resolved_data(Some(links));
            self.node_mut(2).set_resolved_data(nodes);
        }
        let anchor = self.pending_starts.pop_front();
        self.node_mut(0).set_value(anchor);
        Ok(true)
    }

    fn start_segment(
        &mut self,
        depth: usize,
        mut reads: Option<&mut Reads<'_>>,
    ) -> PolarsResult<()> {
        if !self.read_dependent(depth * 2 + 1, reads.as_deref_mut())? {
            return Ok(());
        }
        let source = self.node(depth * 2).clone();
        let anchor = source.value().expect("bound source").clone();
        let provider = self.fixed_provider(depth);
        if provider
            && self.fixed_provider(depth + 1)
            && reads
                .as_ref()
                .is_some_and(|r| r.resolver.source_context().max_batch_size() > 1)
        {
            self.segments[depth].batch = Some(batch::Siblings::default());
        }
        if depth > 0 && provider && self.segments[depth - 1].batch.is_none() {
            let reads = reads
                .as_deref_mut()
                .expect("provider hop planned with a live resolver");
            let (link, target) = Self::provider_hop(&self.chain, depth);
            let (links, nodes) = reads.resolver.expand_hop(
                std::slice::from_ref(&anchor),
                link,
                target,
                0,
                reads.args,
            )?;
            self.link_mut(depth).set_resolved_data(Some(links));
            self.node_mut((depth + 1) * 2).set_resolved_data(nodes);
        }
        // A dependent source can have a different candidate table on re-entry.
        let live_range = self.provider_elements.contains(&(depth * 2 + 1)) && !provider;
        if !live_range
            && self.link_mut(depth).hops().multi()
            && (self.segments[depth].intermediate.is_none()
                || self.deferred.contains_key(&(depth * 2)))
        {
            self.segments[depth].intermediate = source.get_data().cloned();
        }
        let link = self.link_mut(depth);
        link.reset();
        link.set_source(Some(source));
        // The default 0..1 configuration is FlowQuery's ordinary single Link.
        let bounds = *link.hops();
        if bounds.multi()
            && bounds.min == 0
            && self.read_dependent((depth + 1) * 2, reads.as_deref_mut())?
        {
            if live_range {
                let reads = reads.expect("live range");
                let nodes = reads.resolver.lookup_anchor(
                    anchor.id()?.to_owned(),
                    self.node(depth * 2).graph(),
                    reads.args,
                )?;
                self.node_mut((depth + 1) * 2).set_resolved_data(nodes);
            }
            self.segments[depth].target =
                Some((anchor.id()?.to_owned(), anchor.namespace().to_owned()));
            self.node_mut((depth + 1) * 2).reset();
        }
        self.segments[depth].hops.push(Hop {
            anchor,
            candidate: None,
            provider: None,
        });
        Ok(())
    }

    fn release_candidate(&mut self, depth: usize) {
        let hops = &mut self.segments[depth].hops;
        let hop = hops.len() - 1;
        if let Some(candidate) = hops[hop].candidate.take() {
            let link = self.link_mut(depth);
            link.release(&candidate.claim);
            link.clear_frame(hop);
            link.pop_match();
        }
    }

    // Resume the depth-first walk for one relationship pattern. The target
    // Node's constraints apply only at a yielded endpoint, not on descent.
    fn advance_segment(
        &mut self,
        depth: usize,
        mut reads: Option<&mut Reads<'_>>,
    ) -> PolarsResult<Option<(String, String)>> {
        let bounds = *self.link_mut(depth).hops();
        while let Some(hop) = self.segments[depth].hops.len().checked_sub(1) {
            if let Some(candidate) = &self.segments[depth].hops[hop].candidate {
                let (id, origin) = candidate.endpoint.clone();
                if bounds.can_extend(hop) {
                    let mut cycle = false;
                    for frame in &self.segments[depth].hops {
                        if frame.anchor.namespace() == origin && frame.anchor.id()? == id {
                            cycle = true;
                            break;
                        }
                    }
                    if !cycle {
                        let segment = &mut self.segments[depth];
                        let intermediate = match &mut segment.hops[hop].provider {
                            Some(level) => &mut level.nodes,
                            None => segment.intermediate.as_mut().expect("bound source data"),
                        };
                        if let Some(anchor) = intermediate.lookup(&id, &origin) {
                            let link = self.link_mut(depth);
                            link.bind_hop_end(Some(anchor.clone()));
                            link.rewind_hop(&id, hop + 1);
                            self.segments[depth].hops.push(Hop {
                                anchor,
                                candidate: None,
                                provider: None,
                            });
                            continue;
                        }
                    }
                }
                self.release_candidate(depth);
            }

            let anchor = self.segments[depth].hops[hop].anchor.clone();
            let id = anchor.id()?;
            let record = if bounds.multi() && self.provider_elements.contains(&(depth * 2 + 1)) {
                self.range_candidate(
                    depth,
                    hop,
                    &anchor,
                    reads.as_deref_mut().expect("live range"),
                )?
            } else {
                self.link_mut(depth)
                    .find_candidate(id, hop, Some(anchor.namespace()))?
            };
            if let Some(record) = record {
                let link = self.link_mut(depth);
                if let Some(claim) = link.claim(&record) {
                    let direction = link.direction();
                    let endpoint = (
                        record.next_id(direction).to_owned(),
                        record.endpoint_namespace(direction, false).to_owned(),
                    );
                    link.set_frame(hop, record.clone());
                    link.push_hop(record, id, Some(anchor.clone()));
                    self.segments[depth].hops[hop].candidate = Some(HopCandidate {
                        endpoint: endpoint.clone(),
                        claim,
                    });
                    if bounds.reaches_minimum(hop) {
                        return Ok(Some(endpoint));
                    }
                }
                continue;
            }

            self.segments[depth].hops.pop();
            if hop > 0 {
                if let Some(level) = &self.segments[depth].hops[hop - 1].provider {
                    let nodes = level.nodes.clone();
                    self.node_mut((depth + 1) * 2).set_resolved_data(nodes);
                }
                self.release_candidate(depth);
            }
        }
        Ok(None)
    }

    fn find_target(&mut self, position: usize, id: &str, origin: &str) -> PolarsResult<bool> {
        while self.node_mut(position).find(id, 0, Some(origin))? {
            if self.accepts_binding(position)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn next_target(
        &mut self,
        depth: usize,
        mut reads: Option<&mut Reads<'_>>,
    ) -> PolarsResult<bool> {
        let position = (depth + 1) * 2;
        loop {
            if let Some((id, origin)) = self.segments[depth].target.clone() {
                if self.find_target(position, &id, &origin)? {
                    return Ok(true);
                }
                self.segments[depth].target = None;
            }
            let Some(endpoint) = self.advance_segment(depth, reads.as_deref_mut())? else {
                return Ok(false);
            };
            if self.read_dependent(position, reads.as_deref_mut())? {
                self.segments[depth].target = Some(endpoint);
                self.node_mut(position).reset();
            }
        }
    }

    pub fn reset(&mut self) {
        for depth in 0..self.segments.len() {
            while !self.segments[depth].hops.is_empty() {
                self.release_candidate(depth);
                self.segments[depth].hops.pop();
            }
        }
        for element in &mut self.chain {
            match element {
                PatternElement::Node(node) => node.reset(),
                PatternElement::Link(link) => link.reset(),
            }
        }
        self.segments.clear();
        self.pending_starts.clear();
        self.value = None;
        self.depth = 0;
        self.started = false;
        self.need_start = true;
        self.finished = false;
    }
    fn publish(&mut self) {
        let mut elements = Vec::new();
        let mut zero_hop = false;
        for element in &self.chain {
            match element {
                PatternElement::Node(node) => {
                    if !zero_hop {
                        elements.push(PatternItem::Node(node.value().expect("bound node").clone()));
                    }
                }
                PatternElement::Link(link) => {
                    let matches = link.matches();
                    zero_hop = matches.is_empty();
                    for (index, record) in matches.iter().enumerate() {
                        elements.push(PatternItem::Link(record.clone()));
                        if index + 1 < matches.len() {
                            elements.push(PatternItem::Node(
                                record.end_node.as_ref().expect("intermediate node").clone(),
                            ));
                        }
                    }
                }
            }
        }
        self.value = Some(PatternValue { elements });
    }
    /// Resume FQ's nested candidate generators. A true result leaves all chain
    /// elements bound until the next call or reset; claims survive that yield.
    pub fn next(&mut self) -> PolarsResult<bool> {
        let result = self.advance(None);
        if result.is_err() {
            self.reset();
        }
        result
    }
    pub(super) fn advance(&mut self, mut reads: Option<&mut Reads<'_>>) -> PolarsResult<bool> {
        self.verify()?;
        self.value = None;
        if self.needs_resolution || self.finished {
            return Ok(false);
        }
        let links = self.chain.len() / 2;
        if !self.started {
            self.reset();
            if !self.read_dependent(0, reads.as_deref_mut())? {
                self.finished = true;
                return Ok(false);
            }
            self.started = true;
            self.segments = (0..links).map(|_| Segment::default()).collect();
        }
        loop {
            if self.need_start {
                if !self.next_start(reads.as_deref_mut())? {
                    self.finished = true;
                    return Ok(false);
                }
                if links == 0 {
                    self.publish();
                    return Ok(true);
                }
                self.need_start = false;
                self.depth = 0;
                self.start_segment(0, reads.as_deref_mut())?;
            }
            let depth = self.depth;
            let target_position = (depth + 1) * 2;
            let found = if self.segments[depth].batch.is_some() {
                self.next_sibling(
                    depth,
                    reads.as_deref_mut().expect("live provider traversal"),
                )?
            } else {
                self.next_target(depth, reads.as_deref_mut())?
            };
            if found {
                let target = self.node(target_position).clone();
                self.link_mut(depth).set_target(Some(target.clone()));
                self.link_mut(depth).set_end_node(&target);
                if depth + 1 == links {
                    self.publish();
                    return Ok(true);
                }
                self.depth += 1;
                self.start_segment(self.depth, reads.as_deref_mut())?;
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
