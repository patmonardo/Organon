//! BaseFrame's Link Component: FlowQuery Relationship behavior.
//! Polars records and operations live in object.rs.
//! Adapted from Microsoft FlowQuery; MIT notice: ../node/FLOWQUERY-LICENSE.

use crate::collections::dataframe::pl::PolarsResult;
use crate::collections::dataframe::{GDSExpr, GDSLazyFrame};
use crate::collections::dataset::base_frame::gql_ir::NodePattern;
use crate::collections::dataset::base_frame::{
    data_resolver::arguments, source_provider::SourceArguments,
};
use crate::collections::dataset::base_frame::{
    gql_ir::AstNode as QueryAstNode,
    gql_match::{lower_query, MatchError},
    graph_source::GraphSources,
};
use crate::collections::dataset::node::component::Node;

use super::scope::LinkScope;
use super::{
    data::LinkData,
    hops::Hops,
    match_collector::{LinkBinding, LinkMatchCollector, LinkMatchRecord},
    object::{LinkColumn, LinkObject, LinkRecord},
};
use crate::collections::dataset::base_frame::gql_ir::Direction;
use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_MEMBER: AtomicUsize = AtomicUsize::new(0);

/// General Link behavior, current binding and deferred BaseFrame stage.
#[derive(Clone)]
pub struct Link {
    lazyframe: GDSLazyFrame,
    member: usize,
    scope: Option<LinkScope>,
    identifier: Option<String>,
    types: Vec<String>,
    graph: Option<String>,
    properties: BTreeMap<String, GDSExpr>,
    bound_properties: Option<BTreeMap<String, GDSExpr>>,
    hops: Hops,
    direction: Direction,
    source: Option<Node>,
    target: Option<Node>,
    data: Option<LinkData>,
    frames: HashMap<usize, LinkRecord>,
    matches: LinkMatchCollector,
    value: Option<LinkBinding>,
}

impl Link {
    /// FQ Relationship.types: any listed type may match. An empty list leaves
    /// the computation unrestricted. Each row uses `_type`, falling back to `kind`.
    pub fn of_types(self, types: &[&str]) -> Self {
        Self::new(LinkObject::of_types(self.lazyframe, types))
    }

    /// Equality on a stored property in this computation's column vocabulary.
    /// Uses the same primitive comparison policy as Node constraints.
    pub fn with_property_constraint(self, name: &str, value: GDSExpr) -> PolarsResult<Self> {
        Ok(Self::new(LinkObject::with_property_constraint(
            self.lazyframe,
            name,
            &value,
        )?))
    }

    /// FQ Relationship.anchorSide: select incident Links in one traversal
    /// direction without swapping their stored source and target columns.
    pub fn at_endpoint(
        self,
        id: &str,
        direction: crate::collections::dataset::base_frame::gql_ir::Direction,
    ) -> Self {
        Self::new(LinkObject::at_endpoint(self.lazyframe, id, direction))
    }
    pub fn with_properties(self, properties: Vec<GDSExpr>) -> Self {
        Self::new(self.lazyframe.with_columns_exprs(properties))
    }

    /// Apply a node's identity, label and property expressions before pattern
    /// aliasing. Missing property columns reject candidates, as in FQ Node;
    /// other invalid expressions remain schema errors. Explicit null equality
    /// follows FQ's Node.matchesConstraints (distinct from Cypher WHERE's null
    /// predicate semantics). This primitive comparison is not an implementation
    /// of FQ's host-object identity semantics for lists and maps.
    pub fn matching_node(self, pattern: &NodePattern) -> PolarsResult<Self> {
        Ok(Self::new(
            crate::collections::dataset::node::object::NodeObject::matching(
                self.lazyframe,
                pattern,
            )?,
        ))
    }
    /// Own the deferred Polars computation for an internal graph pattern.
    pub fn match_pattern(
        pattern: &QueryAstNode,
        sources: &GraphSources,
    ) -> Result<Self, MatchError> {
        Ok(Self::new(lower_query(pattern, sources)?))
    }

    /// Parameterized statement lowering, shared with VirtualStatement.
    pub fn match_pattern_with_args(
        pattern: &QueryAstNode,
        sources: &GraphSources,
        args: Option<&crate::collections::dataset::base_frame::source_provider::SourceArguments>,
    ) -> Result<Self, MatchError> {
        Ok(Self::new(
            crate::collections::dataset::base_frame::gql_match::lower_query_with_args(
                pattern, sources, args,
            )?,
        ))
    }

    pub fn match_pattern_with_bindings(
        pattern: &QueryAstNode,
        sources: &GraphSources,
        args: Option<&crate::collections::dataset::base_frame::source_provider::SourceArguments>,
        records: &crate::collections::dataset::base_frame::bindings::BindingFrames,
    ) -> Result<Self, MatchError> {
        Ok(Self::new(
            crate::collections::dataset::base_frame::gql_match::lower_query_with_bindings(
                pattern,
                sources,
                args,
                Some(records),
            )?,
        ))
    }

    /// Refine this deferred computation in its existing column vocabulary.
    pub fn filter(self, predicate: GDSExpr) -> Self {
        Self::new(self.lazyframe.filter(predicate))
    }
    pub(crate) fn new(lazyframe: GDSLazyFrame) -> Self {
        Self {
            lazyframe,
            member: NEXT_MEMBER.fetch_add(1, Ordering::Relaxed),
            scope: None,
            identifier: None,
            types: Vec::new(),
            graph: None,
            properties: BTreeMap::new(),
            bound_properties: None,
            hops: Hops::default(),
            direction: Direction::Outgoing,
            source: None,
            target: None,
            data: None,
            frames: HashMap::new(),
            matches: LinkMatchCollector::default(),
            value: None,
        }
    }

    pub(crate) fn scan(node: &Node) -> Self {
        Self::new(node.dataframe().lazy())
    }

    pub fn lazyframe(&self) -> &GDSLazyFrame {
        &self.lazyframe
    }

    pub(crate) fn into_lazyframe(self) -> GDSLazyFrame {
        self.lazyframe
    }
}

impl crate::collections::dataset::base_frame::ast_node::AstNode for Link {
    type Value = LinkBinding;
    fn value(&self) -> Option<&LinkBinding> {
        self.value.as_ref()
    }
}

impl Link {
    /// Each position in a Pattern is a distinct relationship occurrence,
    /// including when the caller built it by cloning a Component template.
    pub(crate) fn join_pattern_scope(&mut self, scope: LinkScope) {
        self.member = NEXT_MEMBER.fetch_add(1, Ordering::Relaxed);
        self.set_scope(scope);
    }
    pub fn set_scope(&mut self, scope: LinkScope) {
        scope.register(self.member, self.hops.multi());
        self.scope = Some(scope);
    }
    pub fn scope(&mut self) -> LinkScope {
        if self.scope.is_none() {
            self.set_scope(LinkScope::default());
        }
        self.scope.as_ref().expect("initialized").clone()
    }
    /// FQ namespaces graph IDs and includes the actual relationship type.
    /// Identity-free definition rows need a whole-row key (not supported yet).
    pub fn uniqueness_key(&self, record: &LinkRecord) -> String {
        let namespace = match record.property("_graph") {
            Ok(crate::collections::dataframe::pl::AnyValue::String(_)) => {
                format!("{}\0", record.namespace())
            }
            _ => String::new(),
        };
        format!(
            "{}{}\0#{}",
            namespace,
            record.kind().or(self.link_type()).unwrap_or(""),
            serde_json::to_string(record.id()).expect("string serialization")
        )
    }
    pub fn claim(&mut self, record: &LinkRecord) -> Option<String> {
        let scope = self.scope();
        if !scope.enforced() {
            return Some(String::new());
        }
        let key = self.uniqueness_key(record);
        scope.claim(&key).then_some(key)
    }
    pub fn release(&mut self, key: &str) {
        if !key.is_empty() {
            self.scope().release(key);
        }
    }
    pub fn identifier(&self) -> Option<&str> {
        self.identifier.as_deref()
    }
    pub fn set_identifier(&mut self, identifier: impl Into<String>) {
        self.identifier = Some(identifier.into());
    }
    pub fn link_type(&self) -> Option<&str> {
        self.types.first().map(String::as_str)
    }
    pub fn set_type(&mut self, kind: impl Into<String>) {
        self.types = vec![kind.into()];
    }
    pub fn types(&self) -> &[String] {
        &self.types
    }
    pub fn set_types(&mut self, types: Vec<String>) {
        self.types = types;
    }
    pub fn graph(&self) -> Option<&str> {
        self.graph.as_deref()
    }
    pub fn set_graph(&mut self, graph: Option<String>) {
        self.graph = graph;
    }
    pub fn properties(&self) -> &BTreeMap<String, GDSExpr> {
        &self.properties
    }
    pub fn set_properties(&mut self, properties: BTreeMap<String, GDSExpr>) {
        self.bound_properties = None;
        self.properties = properties;
    }
    pub fn set_property(&mut self, key: impl Into<String>, value: GDSExpr) {
        self.bound_properties = None;
        self.properties.insert(key.into(), value);
    }
    pub fn get_property(&self, key: &str) -> Option<&GDSExpr> {
        self.properties.get(key)
    }
    pub fn hops(&self) -> &Hops {
        &self.hops
    }
    pub fn set_hops(&mut self, hops: Hops) {
        self.hops = hops;
        if let Some(scope) = &self.scope {
            scope.register(self.member, self.hops.multi());
        }
    }
    pub fn direction(&self) -> Direction {
        self.direction
    }
    pub fn set_direction(&mut self, direction: Direction) {
        self.direction = direction;
    }
    pub fn source(&self) -> Option<&Node> {
        self.source.as_ref()
    }
    pub fn source_mut(&mut self) -> Option<&mut Node> {
        self.source.as_mut()
    }
    pub fn set_source(&mut self, node: Option<Node>) {
        self.source = node;
    }
    pub fn target(&self) -> Option<&Node> {
        self.target.as_ref()
    }
    pub fn target_mut(&mut self) -> Option<&mut Node> {
        self.target.as_mut()
    }
    pub fn set_target(&mut self, node: Option<Node>) {
        self.target = node;
    }
    pub fn anchor_field(&self) -> &'static str {
        self.direction.anchor_column()
    }
    pub fn next_field(&self) -> &'static str {
        self.direction.next_column()
    }
    pub fn value(&self) -> Option<&LinkBinding> {
        self.value.as_ref()
    }
    pub fn override_value(&mut self, value: Option<LinkMatchRecord>) {
        self.value = value.map(LinkBinding::Single);
    }
    /// Build a graph Link from its property table.
    pub fn from_column(column: LinkColumn) -> Self {
        let mut link = Self::new(column.dataframe().lazy());
        link.set_data(Some(LinkData::from_column(column)));
        link
    }

    /// The Link values already loaded for MATCH.
    pub fn column(&self) -> Option<&LinkColumn> {
        self.data.as_ref().map(LinkData::column)
    }

    /// Read a vector from this Link's graph rows. The computation must supply
    /// string `id`, `source`, and `target` columns.
    pub fn collect_column(&self) -> PolarsResult<LinkColumn> {
        match self.column() {
            Some(column) => Ok(column.clone()),
            None => LinkObject::collect(self.lazyframe.clone()).map(LinkColumn::new),
        }
    }

    pub fn get_data(&self) -> Option<&LinkData> {
        self.data.as_ref()
    }
    pub(crate) fn bind_arguments(&mut self, args: Option<&SourceArguments>) -> PolarsResult<()> {
        self.bound_properties = None;
        if !self.properties.is_empty() {
            self.bound_properties = Some(arguments::bind_properties(&self.properties, args)?);
        }
        Ok(())
    }
    pub fn set_data(&mut self, data: Option<LinkData>) {
        self.bound_properties = None;
        self.set_resolved_data(data);
    }
    pub(crate) fn set_resolved_data(&mut self, data: Option<LinkData>) {
        self.data = data;
        self.frames.clear();
        self.matches = LinkMatchCollector::default();
        self.value = None;
    }
    pub fn current_record(&self, hop: usize) -> Option<LinkRecord> {
        self.frames
            .get(&hop)
            .cloned()
            .or_else(|| self.data.as_ref()?.current(hop))
    }
    pub fn set_frame(&mut self, hop: usize, record: LinkRecord) {
        self.frames.insert(hop, record);
    }
    pub fn clear_frame(&mut self, hop: usize) {
        self.frames.remove(&hop);
    }
    pub fn matches_record(&self, record: &LinkRecord) -> PolarsResult<bool> {
        self.matches_constraints(record, true)
    }
    fn matches_constraints(&self, record: &LinkRecord, properties: bool) -> PolarsResult<bool> {
        if self
            .graph()
            .is_some_and(|graph| graph != record.namespace())
            || (!self.types.is_empty()
                && !record
                    .kind()
                    .or(self.link_type())
                    .is_some_and(|kind| self.types.iter().any(|t| t == kind)))
        {
            return Ok(false);
        }
        if !properties {
            return Ok(true);
        }
        record.matches_properties(self.bound_properties.as_ref().unwrap_or(&self.properties))
    }
    pub fn push_match(&mut self, record: LinkRecord, traversal_id: &str) {
        let start = self.source.as_ref().and_then(|node| node.value().cloned());
        self.push_hop(record, traversal_id, start);
    }
    pub(crate) fn push_hop(
        &mut self,
        record: LinkRecord,
        traversal_id: &str,
        start: Option<crate::collections::dataset::node::object::NodeRecord>,
    ) {
        let kind = self.types.first().cloned();
        self.matches
            .push(record, traversal_id, kind.as_deref(), start);
        self.value = self.matches.value();
    }
    pub fn pop_match(&mut self) -> Option<LinkMatchRecord> {
        let popped = self.matches.pop();
        self.value = self.matches.value();
        popped
    }
    pub fn matches(&self) -> &[LinkMatchRecord] {
        self.matches.matches()
    }
    pub fn is_circular(&self, id: &str) -> bool {
        self.matches.is_circular(id)
    }
    pub fn set_end_node(&mut self, node: &Node) {
        self.bind_hop_end(node.value().cloned());
    }
    pub(crate) fn bind_hop_end(
        &mut self,
        node: Option<crate::collections::dataset::node::object::NodeRecord>,
    ) {
        self.matches.set_end_node(node);
        self.value = self.matches.value();
    }
    pub fn reset(&mut self) {
        if let Some(data) = &mut self.data {
            data.reset();
        }
        self.frames.clear();
        self.matches = LinkMatchCollector::default();
        self.value = None;
    }
    /// Candidate cursor extracted from Relationship.find. Call reset for a new
    /// traversal. This does not yet execute target Node continuations or hops.
    pub fn find(&mut self, id: &str, hop: usize, origin: Option<&str>) -> PolarsResult<bool> {
        self.frames.remove(&hop);
        self.matches = LinkMatchCollector::default();
        self.value = None;
        if let Some(record) = self.find_candidate(id, hop, origin)? {
            self.set_frame(hop, record.clone());
            self.push_match(record, id);
            return Ok(true);
        }
        Ok(false)
    }
    pub(crate) fn rewind_hop(&mut self, id: &str, hop: usize) {
        if let Some(data) = &mut self.data {
            data.rewind_lookup(id, hop, self.direction);
        }
    }
    pub(crate) fn accepts_hop(
        &self,
        record: &LinkRecord,
        hop: usize,
        origin: Option<&str>,
    ) -> PolarsResult<bool> {
        if origin.is_some_and(|origin| origin != record.endpoint_namespace(self.direction, true)) {
            return Ok(false);
        }
        self.matches_constraints(record, self.hops.reaches_minimum(hop))
    }
    pub(crate) fn find_candidate(
        &mut self,
        id: &str,
        hop: usize,
        origin: Option<&str>,
    ) -> PolarsResult<Option<LinkRecord>> {
        if self.data.is_none() {
            self.data = Some(LinkData::from_column(self.collect_column()?));
        }
        while self
            .data
            .as_mut()
            .expect("initialized")
            .find(id, hop, self.direction)
        {
            let record = self
                .data
                .as_ref()
                .expect("initialized")
                .current(hop)
                .expect("current row");
            if !self.accepts_hop(&record, hop, origin)? {
                continue;
            }
            return Ok(Some(record));
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::lit;
    use crate::collections::dataframe::pl::{DataFrame, NamedFrom, Series};
    use crate::collections::dataframe::GDSDataFrame;
    use crate::collections::dataset::base_frame::{
        gql_ir::{Direction, LinkPattern, MatchQuery, Property},
        BaseFrame,
    };
    use crate::collections::dataset::path::component::Path;

    fn links() -> BaseFrame {
        BaseFrame::of(GDSDataFrame::new(
            DataFrame::new(
                4,
                vec![
                    Series::new("id".into(), ["ab", "ba", "aa", "ab2"]).into(),
                    Series::new("source".into(), ["a", "b", "a", "a"]).into(),
                    Series::new("target".into(), ["b", "a", "a", "b"]).into(),
                    Series::new("kind".into(), ["KNOWS", "FOLLOWS", "SELF", "FRIEND"]).into(),
                    Series::new("weight".into(), [2_i64, 4, 1, 6]).into(),
                ],
            )
            .unwrap(),
        ))
    }

    fn ids(link: Link) -> Vec<String> {
        let node = Path::from_link(&link).collect().unwrap();
        let mut ids: Vec<_> = node
            .property("id")
            .unwrap()
            .str()
            .unwrap()
            .into_no_null_iter()
            .map(str::to_owned)
            .collect();
        ids.sort();
        ids
    }

    #[test]
    fn link_column_reads_ordered_graph_values_and_matches_from_the_same_table() {
        let mut link = Link::new(links().dataframe().lazy());
        let column = link.collect_column().unwrap();
        assert_eq!(
            column
                .iter()
                .map(|value| value.id().to_owned())
                .collect::<Vec<_>>(),
            ["ab", "ba", "aa", "ab2"]
        );
        let first = column.get(0).unwrap();
        assert_eq!((first.source(), first.target()), ("a", "b"));
        assert!(column.get(4).is_none());
        assert!(link.find("a", 0, None).unwrap());
        let matched = link.current_record(0).unwrap();
        let bound = link.column().unwrap().get(matched.row()).unwrap();
        assert_eq!(bound.id(), matched.id());
    }

    #[test]
    fn link_types_properties_and_endpoint_direction_use_the_real_component() {
        let base = links();
        assert_eq!(
            ids(base.link().clone().of_types(&["KNOWS", "FRIEND"])),
            ["ab", "ab2"]
        );
        assert_eq!(
            ids(base.link().clone().of_types(&[])),
            ["aa", "ab", "ab2", "ba"]
        );
        assert_eq!(
            ids(base
                .link()
                .clone()
                .with_property_constraint("weight", lit(1_i64) + lit(1_i64))
                .unwrap()),
            ["ab"]
        );
        assert!(ids(base
            .link()
            .clone()
            .with_property_constraint("weight", lit("2"))
            .unwrap())
        .is_empty());
        assert!(ids(base
            .link()
            .clone()
            .with_property_constraint("missing", lit(2_i64))
            .unwrap())
        .is_empty());
        assert_eq!(
            ids(base.link().clone().at_endpoint("a", Direction::Outgoing)),
            ["aa", "ab", "ab2"]
        );
        assert_eq!(
            ids(base.link().clone().at_endpoint("a", Direction::Incoming)),
            ["aa", "ba"]
        );
        assert_eq!(base.node().row_count(), 4);
    }

    #[test]
    fn incoming_match_follows_the_other_endpoint_without_reversing_storage() {
        let nodes = BaseFrame::of(GDSDataFrame::new(
            DataFrame::new(
                2,
                vec![
                    Series::new("id".into(), ["a", "b"]).into(),
                    Series::new("name".into(), ["Ada", "Ben"]).into(),
                ],
            )
            .unwrap(),
        ));
        let links = links();
        let sources = GraphSources::new(
            nodes.node().graph_nodes().unwrap(),
            links.node().graph_links().unwrap(),
        );
        let query = QueryAstNode::from(MatchQuery {
            start: NodePattern::new("b", None).with_identity(lit("b")),
            links: vec![LinkPattern {
                variable: None,
                label: None,
                direction: Direction::Incoming,
                target: NodePattern::new("a", None),
            }],
            projection: Property {
                variable: "a".into(),
                name: "name".into(),
            },
        });
        let result = BaseFrame::match_pattern(&query, &sources).unwrap();
        assert_eq!(
            result
                .node()
                .property("a.name")
                .unwrap()
                .str()
                .unwrap()
                .into_no_null_iter()
                .collect::<Vec<_>>(),
            ["Ada", "Ada"]
        );
        assert_eq!(
            links
                .node()
                .property("source")
                .unwrap()
                .str()
                .unwrap()
                .get(0),
            Some("a")
        );
    }
}

#[cfg(test)]
mod flowquery_tests {
    use super::super::reference::LinkReference;
    use super::*;
    use crate::collections::dataframe::{
        lit,
        pl::{DataFrame, NamedFrom, Series},
        GDSDataFrame,
    };
    use crate::collections::dataset::base_frame::ast_node::AstNode as AstBehavior;
    use crate::collections::dataset::base_frame::BaseFrame;
    use std::{cell::RefCell, rc::Rc};

    fn links() -> Link {
        BaseFrame::of(GDSDataFrame::new(
            DataFrame::new(
                4,
                vec![
                    Series::new("id".into(), ["ab", "ab", "ba", "aa"]).into(),
                    Series::new("source".into(), ["a", "a", "b", "a"]).into(),
                    Series::new("target".into(), ["b", "b", "a", "a"]).into(),
                    Series::new("kind".into(), ["KNOWS", "KNOWS", "FOLLOWS", "SELF"]).into(),
                    Series::new("weight".into(), [2_i64, 3, 4, 1]).into(),
                    Series::new(
                        "_graph".into(),
                        ["relations", "relations", "relations", "relations"],
                    )
                    .into(),
                    Series::new("_leftGraph".into(), ["people", "other", "people", "people"])
                        .into(),
                    Series::new(
                        "_rightGraph".into(),
                        ["people", "people", "other", "people"],
                    )
                    .into(),
                ],
            )
            .unwrap(),
        ))
        .link()
        .clone()
    }

    #[test]
    fn endpoint_cursors_preserve_duplicates_direction_and_hop_positions() {
        let mut link = links();
        assert!(link.find("a", 0, None).unwrap());
        let mut data = link.get_data().unwrap().clone();
        data.reset();
        assert!(data.find("a", 0, Direction::Outgoing));
        assert_eq!(data.current(0).unwrap().row(), 0);
        assert!(data.find("a", 0, Direction::Outgoing));
        assert_eq!(data.current(0).unwrap().row(), 1);
        assert!(data.find("a", 1, Direction::Outgoing));
        assert_eq!(data.current(1).unwrap().row(), 0);
        assert!(data.find("a", 0, Direction::Incoming));
        assert_eq!(data.current(0).unwrap().id(), "ba");
        assert!(data.find("a", 0, Direction::Incoming));
        assert_eq!(data.current(0).unwrap().id(), "aa");
        assert!(!data.find("a", 0, Direction::Incoming));
        assert!(data.current(0).is_none());
        assert!(data.current(1).is_some());
        data.reset();
        assert!(data.find("a", 0, Direction::Outgoing));
        let properties = data.properties().unwrap();
        assert!(properties.dataframe().column("source").is_err());
        assert!(properties.dataframe().column("kind").is_err());
        assert_eq!(
            properties
                .get_column("weight")
                .unwrap()
                .i64()
                .unwrap()
                .get(0),
            Some(2)
        );
        assert!(LinkObject::new(data.object().dataframe().clone()).is_err());
        data.reset();
        assert!(data.find("b", 0, Direction::Outgoing));
        assert_eq!(data.current(0).unwrap().row(), 2);
        assert!(data.next(0));
        assert_eq!(data.current(0).unwrap().row(), 3);
        assert!(!data.next(0));
        assert!(!data.next(0));
        data.reset();
        assert!(data.next(0));
        assert_eq!(data.current(0).unwrap().row(), 0);
    }

    #[test]
    fn component_checks_types_properties_namespaces_and_clears_exhausted_bindings() {
        let mut link = links();
        link.set_identifier("r");
        link.set_types(vec!["KNOWS".into(), "FOLLOWS".into()]);
        link.set_graph(Some("relations".into()));
        link.set_property("weight", lit(2_i64));
        assert!(link.find("a", 0, Some("people")).unwrap());
        assert_eq!(link.identifier(), Some("r"));
        assert_eq!(link.matches().len(), 1);
        assert!(AstBehavior::value(&link).is_some());
        assert_eq!(
            link.current_record(0).unwrap().next_id(link.direction()),
            "b"
        );
        assert!(!link.find("a", 0, Some("people")).unwrap());
        assert!(link.value().is_none());
        assert!(link.matches().is_empty());
        assert!(link.current_record(0).is_none());
        link.reset();
        link.set_property("weight", lit("2"));
        assert!(!link.find("a", 0, None).unwrap());
        link.reset();
        link.set_properties(BTreeMap::new());
        link.set_direction(Direction::Incoming);
        assert_eq!(link.anchor_field(), "target");
        assert_eq!(link.next_field(), "source");
        assert!(link.find("a", 0, Some("other")).unwrap());
        assert_eq!(link.current_record(0).unwrap().id(), "ba");
        link.reset();
        link.set_property("missing", lit(1_i64));
        assert!(!link.find("a", 0, None).unwrap());
    }

    #[test]
    fn live_reference_reuses_hop_frame_and_endpoint_provenance_without_rescanning() {
        let source = Rc::new(RefCell::new(links()));
        let mut reference = LinkReference::new(links(), source.clone());
        assert!(!reference.find("a", 1, None).unwrap());
        assert!(source.borrow_mut().find("a", 1, Some("people")).unwrap());
        assert!(reference.find("a", 1, Some("people")).unwrap());
        assert_eq!(reference.link().current_record(1).unwrap().row(), 0);
        assert!(reference.link().get_data().is_none());
        assert!(!reference.find("a", 1, Some("other")).unwrap());
        assert!(reference.value().is_none());
        assert!(source.borrow_mut().find("a", 1, None).unwrap());
        assert!(reference.find("a", 1, Some("other")).unwrap());
        assert_eq!(reference.link().current_record(1).unwrap().row(), 1);
        source.borrow_mut().reset();
        assert!(!reference.find("a", 1, None).unwrap());
    }

    #[test]
    fn match_stack_restores_single_value_after_backtracking() {
        let mut link = links();
        assert!(link.find("a", 0, None).unwrap());
        let first = link.current_record(0).unwrap();
        link.reset();
        link.push_match(first.clone(), "a");
        assert!(matches!(link.value(), Some(LinkBinding::Single(_))));
        link.push_match(first, "b");
        assert!(matches!(link.value(), Some(LinkBinding::Multiple(matches)) if matches.len() == 2));
        assert!(link.is_circular("a"));
        assert!(link.is_circular("b"));
        let mut end = Node::new(GDSDataFrame::new(
            DataFrame::new(1, vec![Series::new("id".into(), ["b"]).into()]).unwrap(),
        ));
        assert!(end.next().unwrap());
        link.set_end_node(&end);
        assert_eq!(
            link.matches()[1].end_node.as_ref().unwrap().id().unwrap(),
            "b"
        );
        link.pop_match();
        assert!(matches!(link.value(), Some(LinkBinding::Single(_))));
        assert!(!link.is_circular("b"));
        link.pop_match();
        assert!(link.value().is_none());
        assert!(!link.is_circular("a"));
        assert_eq!(link.hops(), &Hops { min: 0, max: 1 });
        link.set_hops(Hops { min: 1, max: -1 });
        assert!(link.hops().multi());
    }
    #[test]
    fn match_scope_claims_are_shared_released_and_namespace_sensitive() {
        let mut first = links();
        let mut second = links();
        let scope = LinkScope::default();
        first.set_scope(scope.clone());
        assert!(!scope.enforced());
        first.set_hops(Hops { min: 1, max: 2 });
        assert!(scope.enforced());
        first.set_hops(Hops::default());
        assert!(!scope.enforced());
        second.set_scope(scope.clone());
        assert!(scope.enforced());
        assert!(first.find("a", 0, None).unwrap());
        let record = first.current_record(0).unwrap();
        let key = first.claim(&record).unwrap();
        assert!(second.claim(&record).is_none());
        first.release(&key);
        assert!(second.claim(&record).is_some());
        assert!(first.find("a", 0, None).unwrap());
        let duplicate = first.current_record(0).unwrap();
        assert_eq!(
            first.uniqueness_key(&record),
            first.uniqueness_key(&duplicate)
        );
        let other = LinkObject::from_dataframe(GDSDataFrame::new(
            DataFrame::new(
                1,
                vec![
                    Series::new("id".into(), ["ab"]).into(),
                    Series::new("source".into(), ["a"]).into(),
                    Series::new("target".into(), ["b"]).into(),
                    Series::new("kind".into(), ["KNOWS"]).into(),
                    Series::new("_graph".into(), ["other"]).into(),
                ],
            )
            .unwrap(),
        ))
        .unwrap();
        let mut data = LinkData::new(other);
        assert!(data.find("a", 0, Direction::Outgoing));
        assert!(first.claim(&data.current(0).unwrap()).is_some());
    }
    #[test]
    fn definition_rows_use_the_configured_type_when_no_kind_column_is_present() {
        let mut link = BaseFrame::of(GDSDataFrame::new(
            DataFrame::new(
                1,
                vec![
                    Series::new("id".into(), ["ab"]).into(),
                    Series::new("source".into(), ["a"]).into(),
                    Series::new("target".into(), ["b"]).into(),
                    Series::new("weight".into(), [2_i64]).into(),
                ],
            )
            .unwrap(),
        ))
        .link()
        .clone();
        link.set_type("KNOWS");
        assert!(link.find("a", 0, None).unwrap());
        assert_eq!(link.matches()[0].kind.as_deref(), Some("KNOWS"));
    }
}
