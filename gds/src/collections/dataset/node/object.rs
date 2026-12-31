//! Polars-backed objects used by the Node Component and graph data helpers.

use crate::collections::dataframe::pl::AnyValue;
use crate::collections::dataframe::pl::PolarsResult;
use crate::collections::dataframe::GDSDataFrame;
use crate::collections::dataframe::{col, lit, when, GDSExpr, GDSLazyFrame};
use crate::collections::dataset::base_frame::gql_ir::NodePattern;
use crate::collections::dataset::base_frame::kg::{strings, KnowledgeGraphError};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

/// Node records live in the DataFrame; other columns retain their properties.
#[derive(Debug, Clone)]
pub struct NodeObject {
    dataframe: GDSDataFrame,
    /// Derived from the immutable frame; identities resolve to original rows.
    rows_by_id: Option<HashMap<String, usize>>,
}

/// One node's identity and row in the Node Component's DataFrame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeEntry {
    id: String,
    row: usize,
}
impl NodeEntry {
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn row(&self) -> usize {
        self.row
    }
}
impl NodeObject {
    /// Require a non-null, unique string `id` column.
    pub fn new(dataframe: GDSDataFrame) -> Result<Self, KnowledgeGraphError> {
        let ids = strings(&dataframe, "id", "nodes")?;
        let mut rows_by_id = HashMap::new();
        for (row, id) in ids.into_iter().enumerate() {
            if rows_by_id.insert(id.clone(), row).is_some() {
                return Err(KnowledgeGraphError::DuplicateId {
                    kind: "node",
                    id: id.clone(),
                });
            }
        }
        Ok(Self {
            dataframe,
            rows_by_id: Some(rows_by_id),
        })
    }
    pub fn dataframe(&self) -> &GDSDataFrame {
        &self.dataframe
    }
    pub fn get(&self, id: &str) -> Result<Option<NodeEntry>, KnowledgeGraphError> {
        if let Some(index) = &self.rows_by_id {
            return Ok(index.get_key_value(id).map(|(id, &row)| NodeEntry {
                id: id.clone(),
                row,
            }));
        }
        Ok(strings(&self.dataframe, "id", "nodes")?
            .into_iter()
            .enumerate()
            .find(|(_, value)| value == id)
            .map(|(row, id)| NodeEntry { id, row }))
    }
}

/// Compatibility name for the pre-existing KnowledgeGraph helper.
/// BaseFrame's active Node is `node::component::Node`.
pub type Node = NodeObject;

pub(crate) struct KeyedColumn {
    pub data_type: String,
    pub values: std::collections::BTreeMap<String, Option<String>>,
}

impl NodeObject {
    /// A general BaseFrame appearance need not have graph identity columns.
    pub fn from_dataframe(dataframe: GDSDataFrame) -> Self {
        Self {
            dataframe,
            rows_by_id: None,
        }
    }
    pub fn property(
        &self,
        name: &str,
    ) -> crate::collections::dataframe::pl::PolarsResult<crate::collections::dataframe::pl::Series>
    {
        self.dataframe.get_column(name)
    }
    pub fn has_property(&self, name: &str) -> bool {
        self.dataframe.dataframe().column(name).is_ok()
    }
    pub(crate) fn into_dataframe(self) -> GDSDataFrame {
        self.dataframe
    }
    /// Read an attribute by unique text key, retaining nulls and the column's type.
    pub(crate) fn keyed_column(&self, key: &str, attribute: &str) -> Result<KeyedColumn, String> {
        let keys = self
            .dataframe
            .get_column(key)
            .map_err(|error| error.to_string())?;
        let keys = keys.str().map_err(|error| error.to_string())?;
        let column = self
            .dataframe
            .get_column(attribute)
            .map_err(|error| error.to_string())?;
        let mut values = BTreeMap::new();
        for (row, id) in keys.iter().enumerate() {
            let id = id.ok_or_else(|| format!("a realized row has no `{key}`"))?;
            let value = match column.get(row).map_err(|error| error.to_string())? {
                AnyValue::Null => None,
                AnyValue::String(text) => Some(text.to_owned()),
                AnyValue::StringOwned(text) => Some(text.to_string()),
                other => Some(other.to_string()),
            };
            if values.insert(id.to_owned(), value).is_some() {
                return Err(format!("key `{id}` occurs more than once in `{key}`"));
            }
        }
        Ok(KeyedColumn {
            data_type: column.dtype().to_string(),
            values,
        })
    }
}

/// An ordered vector of Node values backed by a DataFrame's columns.
#[derive(Clone, Debug)]
pub struct NodeColumn {
    pub(crate) sources: crate::collections::dataset::base_frame::data_resolver::RowSources,
    object: Arc<NodeObject>,
}

impl NodeColumn {
    pub fn from_dataframe(dataframe: GDSDataFrame) -> Self {
        Self::new(NodeObject::from_dataframe(dataframe))
    }

    pub(crate) fn new(object: NodeObject) -> Self {
        Self {
            object: Arc::new(object),
            sources: Default::default(),
        }
    }

    pub fn len(&self) -> usize {
        self.dataframe().row_count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get(&self, row: usize) -> Option<NodeValue> {
        (row < self.len()).then(|| NodeValue {
            column: self.clone(),
            row,
        })
    }

    pub fn iter(&self) -> impl ExactSizeIterator<Item = NodeValue> + DoubleEndedIterator + '_ {
        (0..self.len()).map(|row| NodeValue {
            column: self.clone(),
            row,
        })
    }

    pub fn dataframe(&self) -> &GDSDataFrame {
        self.object.dataframe()
    }

    pub(crate) fn object(&self) -> &NodeObject {
        &self.object
    }

    pub(crate) fn into_dataframe(self) -> GDSDataFrame {
        match Arc::try_unwrap(self.object) {
            Ok(object) => object.into_dataframe(),
            Err(shared) => shared.dataframe().clone(),
        }
    }
}

/// One value in a NodeColumn. Property values retain their Polars types and nulls.
#[derive(Clone, Debug)]
pub struct NodeValue {
    column: NodeColumn,
    row: usize,
}

/// A Node value bound by a FlowQuery MATCH.
pub type NodeRecord = NodeValue;

impl NodeValue {
    pub(super) fn column(&self) -> &NodeColumn {
        &self.column
    }

    /// Producing query evidence when resolved from a traced virtual definition.
    pub fn provenance(
        &self,
    ) -> Option<&crate::collections::dataset::base_frame::compute::RowProvenance> {
        self.column.sources.get(self.row)
    }
    pub fn row(&self) -> usize {
        self.row
    }
    pub fn id(&self) -> crate::collections::dataframe::pl::PolarsResult<&str> {
        self.column
            .dataframe()
            .dataframe()
            .column("id")?
            .str()?
            .get(self.row)
            .ok_or_else(|| {
                crate::collections::dataframe::pl::PolarsError::ComputeError(
                    "bound node has null identity".into(),
                )
            })
    }
    pub fn property(
        &self,
        name: &str,
    ) -> crate::collections::dataframe::pl::PolarsResult<
        crate::collections::dataframe::pl::AnyValue<'_>,
    > {
        self.column
            .dataframe()
            .dataframe()
            .column(name)?
            .get(self.row)
    }
    pub fn namespace(&self) -> &str {
        self.column
            .dataframe()
            .dataframe()
            .column("_graph")
            .ok()
            .and_then(|column| column.str().ok())
            .and_then(|column| column.get(self.row))
            .unwrap_or("virtual")
    }
    pub(crate) fn appearance(&self) -> GDSDataFrame {
        self.column.dataframe().slice(self.row as i64, 1)
    }
}

/// FQ's primitive equality does not coerce a numeric property into text.
/// Resolve expression types before asking Polars to compare their values.
pub(crate) fn property_equality(
    frame: &mut GDSLazyFrame,
    name: &str,
    value: &GDSExpr,
) -> PolarsResult<GDSExpr> {
    use crate::collections::dataframe::pl::DataType;
    let schema = frame.collect_schema()?;
    let Some(left) = schema.get(name) else {
        return Ok(lit(false));
    };
    let field = value.to_field(&schema)?;
    let right = field.dtype();
    let compatible = left == right
        || left == &DataType::Null
        || right == &DataType::Null
        || (left.is_numeric() && right.is_numeric());
    Ok(if compatible {
        col(name).eq_missing(value.clone())
    } else {
        // A present null is the same value across typed columns.
        col(name).is_null().and(value.clone().is_null())
    })
}

/// FlowQuery metadata precedes the flat compatibility columns. A null
/// falls through to the next column, while an empty list is authoritative.
pub(crate) const LABEL_COLUMNS: [&str; 4] = ["_labels", "_label", "labels", "label"];

impl NodeObject {
    /// Require every label on the same row. MATCH, MERGE and provider
    /// reads share the precedence used by NodeValue::labels.
    pub(crate) fn require_labels(
        mut frame: GDSLazyFrame,
        labels: &[String],
    ) -> PolarsResult<GDSLazyFrame> {
        use crate::collections::dataframe::pl::DataType;
        if labels.is_empty() {
            return Ok(frame);
        }
        let schema = frame.collect_schema()?;
        for label in labels {
            let mut predicate = None;
            for name in LABEL_COLUMNS.into_iter().rev() {
                let matches = match schema.get(name) {
                    Some(DataType::List(_)) => {
                        col(name).list().contains(lit(label.to_owned()), true)
                    }
                    Some(DataType::String) => col(name).eq(lit(label.to_owned())),
                    _ => continue,
                };
                predicate = Some(match predicate {
                    Some(fallback) => when(col(name).is_not_null())
                        .then(matches)
                        .otherwise(fallback),
                    None => matches,
                });
            }
            frame = frame.filter(predicate.unwrap_or_else(|| lit(false)));
        }
        Ok(frame)
    }

    pub(crate) fn matching(
        mut frame: GDSLazyFrame,
        pattern: &NodePattern,
    ) -> PolarsResult<GDSLazyFrame> {
        if let Some(identity) = &pattern.identity {
            let predicate = property_equality(&mut frame, "id", identity)?;
            frame = frame.filter(predicate);
        }
        frame = Self::require_labels(frame, pattern.label.as_slice())?;
        for (name, expression) in &pattern.properties {
            let predicate = property_equality(&mut frame, name, expression)?;
            frame = frame.filter(predicate);
        }
        frame.collect_schema()?;
        Ok(frame)
    }
}
impl NodeValue {
    pub fn labels(&self) -> PolarsResult<Vec<String>> {
        // FQ metadata takes priority over flat compatibility columns. Typed
        // string access also handles Polars' owned single-row scalar columns.
        for key in LABEL_COLUMNS {
            if !self.column.object().has_property(key) {
                continue;
            }
            if let AnyValue::List(labels) = self.property(key)? {
                return Ok(labels
                    .str()?
                    .iter()
                    .flatten()
                    .map(str::to_owned)
                    .collect());
            } else if let Some(label) = self
                .column
                .dataframe()
                .dataframe()
                .column(key)?
                .str()
                .ok()
                .and_then(|column| column.get(self.row))
            {
                return Ok(vec![label.to_owned()]);
            }
        }
        Ok(Vec::new())
    }
    pub fn matches(&self, pattern: &NodePattern) -> PolarsResult<bool> {
        Ok(NodeObject::matching(self.appearance().lazy(), pattern)?
            .collect()?
            .height()
            != 0)
    }
}
