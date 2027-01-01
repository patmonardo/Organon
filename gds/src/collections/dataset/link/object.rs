//! Polars-backed Link objects, records and vectorized selections.
//! FQ relationship behavior lives in component.rs.
//! Adapted in part from Microsoft FlowQuery; MIT notice: ../node/FLOWQUERY-LICENSE.

use crate::collections::dataframe::pl::{AnyValue, DataType, PolarsResult, SchemaRef};
use crate::collections::dataframe::{col, lit, GDSExpr, GDSLazyFrame};
use crate::collections::dataset::base_frame::gql_ir::Direction;
use crate::collections::dataset::node::object::property_equality;
use std::collections::HashMap;
use std::sync::Arc;

use crate::collections::dataframe::GDSDataFrame;
use crate::collections::dataset::base_frame::kg::{strings, KnowledgeGraphError};
use crate::collections::dataset::{base_frame::StreamingDataset, Dataset};

#[derive(Debug, Clone)]
pub struct LinkObject {
    dataframe: GDSDataFrame,
    entries: Vec<LinkEntry>,
    rows_by_id: HashMap<String, usize>,
    rows_by_source: HashMap<String, Vec<usize>>,
    rows_by_target: HashMap<String, Vec<usize>>,
}

/// One Link's identity, directed endpoints and source DataFrame row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkEntry {
    id: String,
    source: String,
    target: String,
    row: usize,
}
impl LinkEntry {
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn source(&self) -> &str {
        &self.source
    }
    pub fn target(&self) -> &str {
        &self.target
    }
    pub fn row(&self) -> usize {
        self.row
    }
}
impl LinkObject {
    /// Require unique non-null string `id` and non-null string endpoints.
    /// Endpoint existence is checked by the KnowledgeGraph joining Components.
    pub fn new(dataframe: GDSDataFrame) -> Result<Self, KnowledgeGraphError> {
        let mut seen = std::collections::HashSet::new();
        for id in strings(&dataframe, "id", "links")? {
            if !seen.insert(id.clone()) {
                return Err(KnowledgeGraphError::DuplicateId { kind: "link", id });
            }
        }
        Self::from_dataframe(dataframe)
    }

    /// Cursor input may repeat a Link identity. KnowledgeGraph::new remains
    /// stricter: its graph table must contain unique identities.
    pub fn from_dataframe(dataframe: GDSDataFrame) -> Result<Self, KnowledgeGraphError> {
        let ids = strings(&dataframe, "id", "links")?;
        let sources = strings(&dataframe, "source", "links")?;
        let targets = strings(&dataframe, "target", "links")?;
        let mut rows_by_id = HashMap::new();
        let mut rows_by_source: HashMap<String, Vec<usize>> = HashMap::new();
        let mut rows_by_target: HashMap<String, Vec<usize>> = HashMap::new();
        let mut entries = Vec::with_capacity(ids.len());
        for (row, ((id, source), target)) in ids.into_iter().zip(sources).zip(targets).enumerate() {
            rows_by_id.entry(id.clone()).or_insert(row);
            rows_by_source.entry(source.clone()).or_default().push(row);
            rows_by_target.entry(target.clone()).or_default().push(row);
            entries.push(LinkEntry {
                id,
                source,
                target,
                row,
            });
        }
        Ok(Self {
            dataframe,
            entries,
            rows_by_id,
            rows_by_source,
            rows_by_target,
        })
    }
    pub fn dataframe(&self) -> &GDSDataFrame {
        &self.dataframe
    }
    pub fn entries(&self) -> Result<Vec<LinkEntry>, KnowledgeGraphError> {
        Ok(self.entries.clone())
    }
    pub fn get(&self, id: &str) -> Result<Option<LinkEntry>, KnowledgeGraphError> {
        Ok(self
            .rows_by_id
            .get(id)
            .map(|&row| self.entries[row].clone()))
    }

    /// Directed Links leaving `source`, in original DataFrame row order.
    /// Parallel Links and self-links retain their separate identities.
    pub fn outgoing(&self, source: &str) -> impl Iterator<Item = &LinkEntry> {
        self.rows_by_source
            .get(source)
            .into_iter()
            .flatten()
            .map(|&row| &self.entries[row])
    }

    /// Directed Links entering `target`, in original DataFrame row order.
    pub fn incoming(&self, target: &str) -> impl Iterator<Item = &LinkEntry> {
        self.rows_by_target
            .get(target)
            .into_iter()
            .flatten()
            .map(|&row| &self.entries[row])
    }
}

/// Compatibility name for the existing KnowledgeGraph helper.
/// The active behavior is link::component::Link.
pub type Link = LinkObject;

/// An ordered vector of directed Links backed by one property table.
#[derive(Debug, Clone)]
pub struct LinkColumn {
    pub(crate) sources: crate::collections::dataset::base_frame::data_resolver::RowSources,
    object: Arc<LinkObject>,
}

/// The cursor and the batch reader expose the same property vocabulary.
fn properties(frame: &GDSDataFrame) -> GDSDataFrame {
    GDSDataFrame::new(frame.dataframe().drop_many([
        "source",
        "target",
        "kind",
        "_leftGraph",
        "_rightGraph",
    ]))
}

impl LinkColumn {
    pub fn from_dataframe(dataframe: GDSDataFrame) -> Result<Self, KnowledgeGraphError> {
        LinkObject::from_dataframe(dataframe).map(Self::new)
    }

    pub(crate) fn new(object: LinkObject) -> Self {
        Self {
            object: Arc::new(object),
            sources: Default::default(),
        }
    }

    pub fn len(&self) -> usize {
        self.object.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get(&self, row: usize) -> Option<LinkValue> {
        (row < self.len()).then(|| LinkValue {
            column: self.clone(),
            row,
        })
    }

    pub fn iter(&self) -> impl ExactSizeIterator<Item = LinkValue> + DoubleEndedIterator + '_ {
        (0..self.len()).map(|row| LinkValue {
            column: self.clone(),
            row,
        })
    }

    /// Batch the properties of this materialized column in occurrence order.
    /// Keep the Link id, including repeated ids in traversal results.
    pub fn property_stream(&self, batch_size: usize) -> StreamingDataset {
        StreamingDataset::new(Dataset::new(properties(self.dataframe())), batch_size)
    }

    pub fn dataframe(&self) -> &GDSDataFrame {
        self.object.dataframe()
    }

    pub(crate) fn object(&self) -> &LinkObject {
        &self.object
    }
}

/// One directed Link in a LinkColumn.
#[derive(Debug, Clone)]
pub struct LinkValue {
    column: LinkColumn,
    row: usize,
}

/// A Link value bound by a FlowQuery MATCH.
pub type LinkRecord = LinkValue;

impl LinkValue {
    /// Producing query evidence when resolved from a traced virtual definition.
    pub fn provenance(
        &self,
    ) -> Option<&crate::collections::dataset::base_frame::compute::RowProvenance> {
        self.column.sources.get(self.row)
    }
    pub fn row(&self) -> usize {
        self.row
    }
    pub fn object(&self) -> &LinkObject {
        self.column.object()
    }
    pub fn id(&self) -> &str {
        self.column.object().entries[self.row].id()
    }
    pub fn source(&self) -> &str {
        self.column.object().entries[self.row].source()
    }
    pub fn target(&self) -> &str {
        self.column.object().entries[self.row].target()
    }
    fn text(&self, key: &str) -> Option<&str> {
        self.column
            .dataframe()
            .dataframe()
            .column(key)
            .ok()?
            .str()
            .ok()?
            .get(self.row)
    }
    pub fn kind(&self) -> Option<&str> {
        self.text("_type").or_else(|| self.text("kind"))
    }
    pub fn namespace(&self) -> &str {
        self.text("_graph").unwrap_or("virtual")
    }
    pub fn endpoint_namespace(&self, direction: Direction, anchor: bool) -> &str {
        let source = matches!(
            (direction, anchor),
            (Direction::Outgoing, true) | (Direction::Incoming, false)
        );
        self.text(if source { "_leftGraph" } else { "_rightGraph" })
            .unwrap_or_else(|| self.namespace())
    }
    pub fn anchor_id(&self, direction: Direction) -> &str {
        match direction {
            Direction::Outgoing => self.source(),
            Direction::Incoming => self.target(),
        }
    }
    pub fn next_id(&self, direction: Direction) -> &str {
        match direction {
            Direction::Outgoing => self.target(),
            Direction::Incoming => self.source(),
        }
    }
    pub fn property(&self, name: &str) -> PolarsResult<AnyValue<'_>> {
        self.column
            .dataframe()
            .dataframe()
            .column(name)?
            .get(self.row)
    }
    /// FQ RelationshipData.properties: exclude endpoints and provider metadata.
    /// The stored identity remains visible, as for FQ definition rows.
    pub fn properties(&self) -> GDSDataFrame {
        properties(&self.column.dataframe().slice(self.row as i64, 1))
    }
    pub fn matches_properties(
        &self,
        properties: &std::collections::BTreeMap<String, GDSExpr>,
    ) -> PolarsResult<bool> {
        let mut plan = self.column.dataframe().slice(self.row as i64, 1).lazy();
        for (key, value) in properties {
            let predicate = property_equality(&mut plan, key, value)?;
            plan = plan.filter(predicate);
        }
        Ok(plan.collect()?.height() != 0)
    }
}

impl LinkObject {
    pub(crate) fn collect(plan: GDSLazyFrame) -> PolarsResult<Self> {
        Self::from_dataframe(plan.collect()?.into()).map_err(|error| {
            crate::collections::dataframe::pl::PolarsError::ComputeError(error.to_string().into())
        })
    }
    /// Polars counterpart of LinkRecord::kind. Untagged definitions can
    /// inherit a registered type without carrying either column.
    pub(crate) fn kind_expr(schema: &SchemaRef) -> Option<GDSExpr> {
        Self::kind_expr_at(schema, "")
    }

    pub(crate) fn kind_expr_at(schema: &SchemaRef, prefix: &str) -> Option<GDSExpr> {
        let metadata = format!("{prefix}_type");
        let kind = format!("{prefix}kind");
        match (schema.get(&metadata), schema.get(&kind)) {
            (Some(DataType::String), Some(DataType::String)) => {
                Some(col(&metadata).fill_null(col(&kind)))
            }
            (Some(DataType::String), _) => Some(col(&metadata)),
            (_, Some(DataType::String)) => Some(col(&kind)),
            _ => None,
        }
    }

    /// Graph, effective type and local ID for fixed and open MATCH slots.
    /// Prefixes include the separator used by the planner.
    pub(crate) fn identity_columns(schema: &SchemaRef, prefix: &str) -> [GDSExpr; 3] {
        let name = format!("{prefix}_graph");
        let graph = if schema.get(&name) == Some(&DataType::String) {
            col(&name)
        } else {
            lit(crate::collections::dataframe::pl::NULL).cast(DataType::String)
        };
        let kind =
            Self::kind_expr_at(schema, prefix).map_or_else(|| lit(""), |k| k.fill_null(lit("")));
        [graph, kind, col(&format!("{prefix}id"))]
    }

    pub(crate) fn distinct_links(schema: &SchemaRef, left: &str, right: &str) -> GDSExpr {
        let [a_graph, a_kind, a_id] = Self::identity_columns(schema, left);
        let [b_graph, b_kind, b_id] = Self::identity_columns(schema, right);
        a_id.neq(b_id)
            .or(a_kind.neq(b_kind))
            .or(a_graph.eq_missing(b_graph).not())
    }

    pub(crate) fn of_types(mut plan: GDSLazyFrame, types: &[&str]) -> GDSLazyFrame {
        let Some((first, rest)) = types.split_first() else {
            return plan;
        };
        // Keep schema errors deferred until collection in this infallible builder.
        let key = plan
            .collect_schema()
            .ok()
            .as_ref()
            .and_then(Self::kind_expr)
            .unwrap_or_else(|| col("kind"));
        let matches = |kind: &str| key.clone().eq(lit(kind.to_owned()));
        plan.filter(
            rest.iter()
                .fold(matches(first), |p, kind| p.or(matches(kind))),
        )
    }
    pub(crate) fn with_property_constraint(
        mut plan: GDSLazyFrame,
        name: &str,
        value: &GDSExpr,
    ) -> PolarsResult<GDSLazyFrame> {
        let predicate = property_equality(&mut plan, name, value)?;
        let mut plan = plan.filter(predicate);
        plan.collect_schema()?;
        Ok(plan)
    }
    pub(crate) fn at_endpoint(plan: GDSLazyFrame, id: &str, direction: Direction) -> GDSLazyFrame {
        plan.filter(col(direction.anchor_column()).eq(lit(id.to_owned())))
    }
}
