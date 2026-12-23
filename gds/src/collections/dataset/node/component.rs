//! BaseFrame's Node Component.

use std::collections::{BTreeMap, BTreeSet};

use super::data::NodeData;
use super::object::{KeyedColumn, NodeColumn, NodeObject, NodeValue};
use crate::collections::dataframe::pl::PolarsResult;
use crate::collections::dataframe::pl::Series;
use crate::collections::dataframe::{GDSDataFrame, GDSExpr};
use crate::collections::dataset::base_frame::ast_node::AstNode;
use crate::collections::dataset::base_frame::gql_ir::NodePattern;
use crate::collections::dataset::base_frame::graph_source::{LinkSource, NodeSource};
use crate::collections::dataset::base_frame::{
    data_resolver::arguments,
    source_provider::{SourceArguments, SourcePredicate},
};
use crate::collections::dataset::link::component::Link;

/// BaseFrame's column of Node values and its current MATCH binding.
#[derive(Clone)]
pub struct Node {
    column: NodeColumn,
    pattern: NodePattern,
    bound_pattern: Option<Box<NodePattern>>,
    /// Hints on a live MATCH execution copy. The complete WHERE stays on the cursor.
    pub(in crate::collections::dataset) where_terms: Vec<SourcePredicate>,
    data: Option<NodeData>,
    value: Option<NodeValue>,
    labels: Vec<String>,
    all_labels: bool,
    graph: Option<String>,
}

impl AstNode for Node {
    type Value = NodeValue;
    fn value(&self) -> Option<&NodeValue> {
        self.value.as_ref()
    }
}

impl Node {
    pub fn column(&self) -> &NodeColumn {
        &self.column
    }

    pub fn object(&self) -> &NodeObject {
        self.column.object()
    }
    pub fn identifier(&self) -> Option<&str> {
        if self.pattern.variable.is_empty() {
            None
        } else {
            Some(&self.pattern.variable)
        }
    }
    pub fn set_identifier(&mut self, identifier: impl Into<String>) {
        self.pattern.variable = identifier.into();
    }
    pub fn label(&self) -> Option<&str> {
        self.labels.first().map(String::as_str)
    }
    pub fn set_label(&mut self, label: impl Into<String>) {
        self.set_labels(vec![label.into()]);
    }
    pub fn labels(&self) -> &[String] {
        &self.labels
    }
    pub fn set_labels(&mut self, labels: Vec<String>) {
        self.labels = labels;
    }
    pub fn all_labels(&self) -> bool {
        self.all_labels && self.labels.len() > 1
    }
    pub fn set_all_labels(&mut self, value: bool) {
        self.all_labels = value;
    }
    pub fn graph(&self) -> Option<&str> {
        self.graph.as_deref()
    }
    pub fn set_graph(&mut self, graph: Option<String>) {
        self.graph = graph;
    }
    pub fn properties(&self) -> &BTreeMap<String, GDSExpr> {
        &self.pattern.properties
    }
    pub fn set_properties(&mut self, properties: BTreeMap<String, GDSExpr>) {
        self.bound_pattern = None;
        self.pattern.properties = properties;
    }
    pub fn set_property(&mut self, key: impl Into<String>, expression: GDSExpr) {
        self.bound_pattern = None;
        self.pattern.set_property(key, expression);
    }
    pub fn get_property(&self, key: &str) -> Option<&GDSExpr> {
        self.pattern.property(key)
    }
    pub fn identity(&self) -> Option<&GDSExpr> {
        self.pattern.identity.as_ref()
    }
    pub fn set_identity(&mut self, expression: Option<GDSExpr>) {
        self.bound_pattern = None;
        self.pattern.identity = expression;
    }
    pub fn value(&self) -> Option<&NodeValue> {
        self.value.as_ref()
    }
    pub fn set_value(&mut self, value: Option<NodeValue>) {
        self.value = value;
    }
    pub(crate) fn bind_arguments(&mut self, args: Option<&SourceArguments>) -> PolarsResult<()> {
        self.bound_pattern = None;
        if !self.properties().is_empty() || self.identity().is_some() {
            let mut bound = self.pattern.clone();
            bound.properties = arguments::bind_properties(self.properties(), args)?;
            bound.identity = self
                .identity()
                .map(|expr| arguments::bind_local(expr, args))
                .transpose()?;
            self.bound_pattern = Some(Box::new(bound));
        }
        Ok(())
    }
    pub fn set_data(&mut self, data: NodeData) {
        self.bound_pattern = None;
        self.set_resolved_data(data);
    }
    pub(crate) fn set_resolved_data(&mut self, data: NodeData) {
        self.column = data.column().clone();
        self.data = Some(data);
        self.value = None;
    }
    pub fn get_data(&self) -> Option<&NodeData> {
        self.data.as_ref()
    }
    pub fn reset(&mut self) {
        if let Some(data) = &mut self.data {
            data.reset();
        }
        self.value = None;
    }
    pub fn matches_labels(&self, record: &NodeValue) -> PolarsResult<bool> {
        if self.labels.is_empty() {
            return Ok(true);
        }
        let actual = record.labels()?;
        Ok(if self.all_labels() {
            self.labels.iter().all(|label| actual.contains(label))
        } else {
            self.labels.iter().any(|label| actual.contains(label))
        })
    }
    pub fn matches_record(&self, record: &NodeValue) -> PolarsResult<bool> {
        if self
            .graph()
            .is_some_and(|graph| graph != record.namespace())
            || !self.matches_labels(record)?
        {
            return Ok(false);
        }
        // Labels belong to the cursor. Only identity and properties need Polars.
        let constraints = self.bound_pattern.as_deref().unwrap_or(&self.pattern);
        if constraints.identity.is_none() && constraints.properties.is_empty() {
            return Ok(true);
        }
        record.matches(constraints)
    }
    /// Rust cursor form of FQ's candidate generator. Call reset to start a new
    /// scan. Link continuation is not wired into this candidate API yet.
    pub fn next(&mut self) -> PolarsResult<bool> {
        self.advance(None, 0, None)
    }

    pub fn find(&mut self, id: &str, hop: usize, origin: Option<&str>) -> PolarsResult<bool> {
        self.advance(Some(id), hop, origin)
    }

    fn advance(
        &mut self,
        id: Option<&str>,
        hop: usize,
        origin: Option<&str>,
    ) -> PolarsResult<bool> {
        self.value = None;
        if self.data.is_none() {
            self.data = Some(NodeData::from_column(self.column.clone())?);
        }
        loop {
            let data = self.data.as_mut().expect("initialized");
            let found = match id {
                Some(id) => data.find(id, hop),
                None => data.next(hop),
            };
            if !found {
                return Ok(false);
            }
            let record = data.current(hop).expect("current row");
            if origin.is_some_and(|graph| graph != record.namespace()) {
                continue;
            }
            if self.matches_record(&record)? {
                self.value = Some(record);
                return Ok(true);
            }
        }
    }
    /// A property column, preserving its Polars type and null values.
    pub fn property(&self, name: &str) -> PolarsResult<Series> {
        self.object().property(name)
    }

    pub fn has_property(&self, name: &str) -> bool {
        self.object().has_property(name)
    }

    /// Defer property additions/replacements through this Node's Link computation.
    pub fn with_properties(&self, properties: Vec<GDSExpr>) -> Link {
        Link::scan(self).with_properties(properties)
    }

    pub fn matching(&self, pattern: &NodePattern) -> PolarsResult<Link> {
        Link::scan(self).matching_node(pattern)
    }
    /// Interpret this appearance as the node table of a graph source pair.
    pub fn graph_nodes(&self) -> PolarsResult<NodeSource> {
        NodeSource::from_lazy(self.column.dataframe().lazy())
    }

    /// Interpret this appearance as a directed Link table (`id/source/target`).
    pub fn graph_links(&self) -> PolarsResult<LinkSource> {
        LinkSource::from_lazy(self.column.dataframe().lazy())
    }
    pub(crate) fn new(dataframe: GDSDataFrame) -> Self {
        Self::from_column(NodeColumn::from_dataframe(dataframe))
    }

    pub fn from_column(column: NodeColumn) -> Self {
        Self {
            column,
            pattern: NodePattern::new("", None),
            bound_pattern: None,
            where_terms: Vec::new(),
            data: None,
            value: None,
            labels: Vec::new(),
            all_labels: false,
            graph: None,
        }
    }

    pub fn dataframe(&self) -> &GDSDataFrame {
        self.column.dataframe()
    }

    pub fn row_count(&self) -> usize {
        self.column.len()
    }

    pub fn column_names(&self) -> Vec<String> {
        self.column.dataframe().column_names()
    }

    pub fn fingerprint(&self) -> String {
        self.column.dataframe().fingerprint()
    }

    /// The finite set of identities in this appearance. Refuse missing, null,
    /// non-text or duplicate keys instead of silently collapsing records.
    pub fn text_keys(&self, key: &str) -> Result<BTreeSet<String>, String> {
        Ok(self.keyed_column(key, key)?.values.into_keys().collect())
    }

    pub(crate) fn keyed_column(&self, key: &str, attribute: &str) -> Result<KeyedColumn, String> {
        self.object().keyed_column(key, attribute)
    }

    pub(crate) fn into_dataframe(self) -> GDSDataFrame {
        self.column.into_dataframe()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::pl::{DataFrame, DataType, NamedFrom};
    use crate::collections::dataframe::{col, lit};
    use crate::collections::dataset::base_frame::{
        gql_ir::{AstNode, Direction, LinkPattern, MatchQuery, Property},
        graph_source::GraphSources,
        BaseFrame,
    };
    use crate::collections::dataset::path::component::Path;

    fn base() -> BaseFrame {
        BaseFrame::of(GDSDataFrame::new(
            DataFrame::new(
                3,
                vec![
                    Series::new("id".into(), ["a", "b", "c"]).into(),
                    Series::new("label".into(), ["Person", "Person", "Person"]).into(),
                    Series::new("name".into(), [Some("Ada"), Some("Ben"), None]).into(),
                    Series::new("age".into(), [21_i64, 21, 40]).into(),
                ],
            )
            .unwrap(),
        ))
    }

    #[test]
    fn node_column_restores_ordered_values_without_requiring_graph_ids() {
        use crate::collections::dataframe::pl::AnyValue;
        use crate::collections::dataset::core::frame::ConceptDriver;

        let frame = DataFrame::new(
            2,
            vec![Series::new("score".into(), [Some(7_i64), None]).into()],
        )
        .unwrap();
        let base = BaseFrame::of(GDSDataFrame::new(frame));
        let restored = Node::from_frames(&base.node().frames().unwrap()).unwrap();
        for node in [base.node(), &restored] {
            let column = node.column();
            let values: Vec<_> = column.iter().collect();
            assert_eq!(column.len(), 2);
            assert_eq!(values[0].row(), 0);
            assert_eq!(values[0].property("score").unwrap(), AnyValue::Int64(7));
            assert_eq!(
                column.get(1).unwrap().property("score").unwrap(),
                AnyValue::Null
            );
            assert!(column.get(2).is_none());
            assert!(values[0].id().is_err());
        }
    }

    #[test]
    fn node_behavior_uses_its_own_constraints_and_current_ast_value() {
        let mut node = base().node().clone();
        node.set_identifier("person");
        node.set_label("Person");
        node.set_property("age", lit(21_i64));
        assert_eq!(node.identifier(), Some("person"));
        assert!(node.get_property("age").is_some());
        assert!(node.next().unwrap());
        assert_eq!(node.value().unwrap().id().unwrap(), "a");
        assert!(node.next().unwrap());
        assert_eq!(node.value().unwrap().id().unwrap(), "b");
        assert!(!node.next().unwrap());
        node.set_identity(Some(lit("b")));
        node.reset();
        assert!(node.find("b", 1, Some("virtual")).unwrap());
        assert_eq!(
            crate::collections::dataset::base_frame::ast_node::AstNode::value(&node)
                .unwrap()
                .id()
                .unwrap(),
            "b"
        );
        assert!(!node.find("b", 1, Some("virtual")).unwrap());
        assert!(node.value().is_none());
    }

    #[test]
    fn properties_are_typed_columns_and_updates_are_deferred_through_link_and_path() {
        let base = base();
        assert!(base.node().has_property("name"));
        assert!(!base.node().has_property("unknown"));
        assert!(base.node().property("unknown").is_err());
        assert_eq!(
            base.node().property("age").unwrap().dtype(),
            &DataType::Int64
        );
        assert_eq!(base.node().property("name").unwrap().null_count(), 1);
        let link = base
            .node()
            .with_properties(vec![(col("age") + lit(1_i64)).alias("age")]);
        let next = Path::from_link(&link).collect().unwrap();
        assert_eq!(
            next.property("age")
                .unwrap()
                .i64()
                .unwrap()
                .no_null_iter()
                .collect::<Vec<_>>(),
            [22, 22, 41]
        );
        assert_eq!(
            base.node().property("age").unwrap().i64().unwrap().get(0),
            Some(21)
        );
    }

    #[test]
    fn property_and_identity_constraints_use_fq_primitive_equality() {
        let base = base();
        let null = |dtype| lit(crate::collections::dataframe::pl::Scalar::null(dtype));
        for (id, key, value, expected) in [
            ("b", "age", lit(20_i64) + lit(1_i64), true),
            ("b", "age", lit("21"), false),
            ("b", "age", lit(40_i64), false),
            ("c", "name", null(DataType::String), true),
            ("c", "name", null(DataType::Int64), true),
            ("c", "missing", null(DataType::String), false),
        ] {
            let pattern = NodePattern::new("p", Some("Person".into()))
                .with_property(key, value.clone())
                .with_identity(lit(id));
            let matched = Path::from_link(&base.node().matching(&pattern).unwrap())
                .collect()
                .unwrap();
            assert_eq!(matched.row_count(), usize::from(expected), "{id}.{key}");

            let mut cursor = base.node().clone();
            cursor.set_label("Person");
            cursor.set_identity(Some(lit(id)));
            cursor.set_property(key, value);
            assert_eq!(cursor.next().unwrap(), expected);
            if expected {
                assert_eq!(cursor.value().unwrap().id().unwrap(), id);
                assert_eq!(
                    matched.property("id").unwrap().str().unwrap().get(0),
                    Some(id)
                );
            }
            assert!(!cursor.next().unwrap());
            cursor.reset();
            assert!(!cursor.find("a", 0, None).unwrap());
            assert_eq!(cursor.find(id, 0, None).unwrap(), expected);
        }
        let invalid = NodePattern::new("p", None).with_property("age", col("missing"));
        assert!(base.node().matching(&invalid).is_err());
        let mut cursor = base.node().clone();
        assert!(cursor.next().unwrap());
        cursor.set_property("age", col("missing"));
        assert!(cursor.find("b", 0, None).is_err());
        assert!(cursor.value().is_none());
    }

    #[test]
    fn match_applies_target_node_properties_through_the_components() {
        let base = base();
        let links = BaseFrame::of(GDSDataFrame::new(
            DataFrame::new(
                2,
                vec![
                    Series::new("id".into(), ["ab", "ac"]).into(),
                    Series::new("source".into(), ["a", "a"]).into(),
                    Series::new("target".into(), ["b", "c"]).into(),
                ],
            )
            .unwrap(),
        ));
        let sources = GraphSources::new(
            base.node().graph_nodes().unwrap(),
            links.node().graph_links().unwrap(),
        );
        let query = AstNode::from(MatchQuery {
            start: NodePattern::new("a", None).with_identity(lit("a")),
            links: vec![LinkPattern {
                variable: None,
                label: None,
                direction: Direction::Outgoing,
                target: NodePattern::new("b", None).with_property("age", lit(21_i64)),
            }],
            projection: Property {
                variable: "b".into(),
                name: "name".into(),
            },
        });
        let result = BaseFrame::match_pattern(&query, &sources).unwrap();
        assert_eq!(result.node().row_count(), 1);
        assert_eq!(
            result
                .node()
                .property("b.name")
                .unwrap()
                .str()
                .unwrap()
                .get(0),
            Some("Ben")
        );
    }
}
