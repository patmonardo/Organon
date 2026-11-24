//! BaseFrame's Node Component.

use std::collections::BTreeMap;

use super::data::NodeData;
use super::object::{KeyedColumn, NodeObject, NodeRecord};
use crate::collections::dataframe::pl::PolarsResult;
use crate::collections::dataframe::pl::Series;
use crate::collections::dataframe::{GDSDataFrame, GDSExpr};
use crate::collections::dataset::base_frame::ast_node::AstNode;
use crate::collections::dataset::base_frame::gql_ir::NodePattern;
use crate::collections::dataset::base_frame::graph_source::{LinkSource, NodeSource};
use crate::collections::dataset::link::component::Link;

/// Node behavior and current binding; NodeObject owns the Polars appearance.
#[derive(Clone)]
pub struct Node {
    object: NodeObject,
    pattern: NodePattern,
    data: Option<NodeData>,
    value: Option<NodeRecord>,
    labels: Vec<String>,
    all_labels: bool,
    graph: Option<String>,
}

impl AstNode for Node {
    type Value = NodeRecord;
    fn value(&self) -> Option<&NodeRecord> {
        self.value.as_ref()
    }
}

impl Node {
    pub fn object(&self) -> &NodeObject {
        &self.object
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
        self.pattern.label = if labels.len() == 1 {
            labels.first().cloned()
        } else {
            None
        };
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
        self.pattern.properties = properties;
    }
    pub fn set_property(&mut self, key: impl Into<String>, expression: GDSExpr) {
        self.pattern.set_property(key, expression);
    }
    pub fn get_property(&self, key: &str) -> Option<&GDSExpr> {
        self.pattern.property(key)
    }
    pub fn identity(&self) -> Option<&GDSExpr> {
        self.pattern.identity.as_ref()
    }
    pub fn set_identity(&mut self, expression: Option<GDSExpr>) {
        self.pattern.identity = expression;
    }
    pub fn value(&self) -> Option<&NodeRecord> {
        self.value.as_ref()
    }
    pub fn set_value(&mut self, value: Option<NodeRecord>) {
        self.value = value;
    }
    pub fn set_data(&mut self, data: NodeData) {
        self.object = data.object().clone();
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
    pub fn matches_labels(&self, record: &NodeRecord) -> PolarsResult<bool> {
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
    pub fn matches_record(&self, record: &NodeRecord) -> PolarsResult<bool> {
        if self
            .graph()
            .is_some_and(|graph| graph != record.namespace())
            || !self.matches_labels(record)?
        {
            return Ok(false);
        }
        let mut constraints = self.pattern.clone();
        constraints.label = None; // Labels are checked above, including list-backed labels.
        record.matches(&constraints)
    }
    /// Rust cursor form of FQ's candidate generator. Call reset to start a new
    /// scan. Link continuation is not wired into this candidate API yet.
    pub fn next(&mut self) -> PolarsResult<bool> {
        if self.data.is_none() {
            self.data = Some(NodeData::new(self.object.clone())?);
        }
        while self.data.as_mut().expect("initialized").next(0) {
            let record = self
                .data
                .as_ref()
                .expect("initialized")
                .current(0)
                .expect("current row");
            if self.matches_record(&record)? {
                self.value = Some(record);
                return Ok(true);
            }
        }
        self.value = None;
        Ok(false)
    }
    pub fn find(&mut self, id: &str, hop: usize, origin: Option<&str>) -> PolarsResult<bool> {
        if self.data.is_none() {
            self.data = Some(NodeData::new(self.object.clone())?);
        }
        while self.data.as_mut().expect("initialized").find(id, hop) {
            let record = self
                .data
                .as_ref()
                .expect("initialized")
                .current(hop)
                .expect("current row");
            if origin.is_some_and(|origin| origin != record.namespace()) {
                continue;
            }
            if self.matches_record(&record)? {
                self.value = Some(record);
                return Ok(true);
            }
        }
        self.value = None;
        Ok(false)
    }
    /// A property column, preserving its Polars type and null values.
    pub fn property(&self, name: &str) -> PolarsResult<Series> {
        self.object.property(name)
    }

    pub fn has_property(&self, name: &str) -> bool {
        self.object.has_property(name)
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
        NodeSource::from_lazy(self.object.dataframe().lazy())
    }

    /// Interpret this appearance as a directed Link table (`id/source/target`).
    pub fn graph_links(&self) -> PolarsResult<LinkSource> {
        LinkSource::from_lazy(self.object.dataframe().lazy())
    }
    pub(crate) fn new(dataframe: GDSDataFrame) -> Self {
        Self {
            object: NodeObject::from_dataframe(dataframe),
            pattern: NodePattern::new("", None),
            data: None,
            value: None,
            labels: Vec::new(),
            all_labels: false,
            graph: None,
        }
    }

    pub fn dataframe(&self) -> &GDSDataFrame {
        self.object.dataframe()
    }

    pub fn row_count(&self) -> usize {
        self.object.dataframe().row_count()
    }

    pub fn column_names(&self) -> Vec<String> {
        self.object.dataframe().column_names()
    }

    pub fn fingerprint(&self) -> String {
        self.object.dataframe().fingerprint()
    }

    pub(crate) fn keyed_column(&self, key: &str, attribute: &str) -> Result<KeyedColumn, String> {
        self.object.keyed_column(key, attribute)
    }

    pub(crate) fn into_dataframe(self) -> GDSDataFrame {
        self.object.into_dataframe()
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
                .into_no_null_iter()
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
        let pattern = NodePattern::new("p", Some("Person".into()))
            .with_property("age", lit(20_i64) + lit(1_i64))
            .with_identity(lit("b"));
        assert!(pattern.property("age").is_some());
        let matched = Path::from_link(&base.node().matching(&pattern).unwrap())
            .collect()
            .unwrap();
        assert_eq!(matched.row_count(), 1);
        assert_eq!(
            matched.property("name").unwrap().str().unwrap().get(0),
            Some("Ben")
        );
        let wrong_type = NodePattern::new("p", None).with_property("age", lit("21"));
        assert_eq!(
            Path::from_link(&base.node().matching(&wrong_type).unwrap())
                .collect()
                .unwrap()
                .row_count(),
            0
        );
        let null = crate::collections::dataframe::pl::Scalar::null(DataType::String);
        let null_pattern = NodePattern::new("p", None).with_property("name", lit(null.clone()));
        assert_eq!(
            Path::from_link(&base.node().matching(&null_pattern).unwrap())
                .collect()
                .unwrap()
                .row_count(),
            1
        );
        let missing = NodePattern::new("p", None).with_property("missing", lit(null));
        assert_eq!(
            Path::from_link(&base.node().matching(&missing).unwrap())
                .collect()
                .unwrap()
                .row_count(),
            0
        );
        let invalid = NodePattern::new("p", None).with_property("age", col("missing"));
        assert!(base.node().matching(&invalid).is_err());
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
