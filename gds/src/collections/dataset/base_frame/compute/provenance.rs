//! Runtime provenance for fixed and variable-length Paths and aggregate GQL queries.
//! Adapted from FlowQuery compute/provenance.ts and runner.ts (MIT, ../FLOWQUERY-LICENSE).
//! A binding retains its typed one-row table, including identity and endpoint fields.
use super::super::{
    gql_ir::{AstNode, BindingKind, Direction},
    gql_match::{reverse_key, MatchError},
    source_provider::{SourceError, SourceResult},
};
use super::{
    metadata::Dependencies, CellWriteTrace, ColumnLineage, ColumnReference, PropertyWriteTrace,
    Runner, WriteSnapshot,
};
use crate::collections::dataframe::{
    col,
    pl::{FunctionExpr, Series},
    GDSDataFrame, GDSExpr, GDSLazyFrame,
};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    sync::Arc,
};

pub type Provenance = Vec<Arc<RowProvenance>>;

#[derive(Clone)]
pub struct RuntimeBinding {
    pub alias: Option<String>,
    pub kind: BindingKind,
    /// Declared Node label or Link type. LOAD records carry their source separately.
    pub label: Option<String>,
    pub id: Option<String>,
    /// Traversal order. The record retains the stored source and target.
    pub path: Vec<String>,
    pub record: GDSDataFrame,
    pub data_source: Option<String>,
    /// Zero-based LOAD position before filters, grouping or UNWIND.
    pub source_index: Option<u32>,
    /// The producing virtual or LET row, when captured.
    pub source: Option<Arc<RowProvenance>>,
}

#[derive(Default)]
pub struct RowProvenance {
    /// RETURN expressions for this row's own query, shared across its results.
    pub columns: Arc<BTreeMap<String, ColumnLineage>>,
    /// Predicate outcomes on the selected path for each conditional RETURN.
    pub case_paths: BTreeMap<String, Vec<Option<bool>>>,
    /// Group keys and reducer outputs at an aggregated WITH boundary.
    pub values: BTreeMap<String, Series>,
    /// Immediate input groups in reducer order, before flattening to source rows.
    pub groups: Vec<RowProvenance>,
    /// Evaluated inputs in order, including nulls. After regrouping, each
    /// position corresponds to one entry in groups rather than one source row.
    pub inputs: BTreeMap<String, Series>,
    write_snapshot: Option<Arc<WriteSnapshot>>,
    dependencies: Arc<Dependencies>,
    summary: Arc<RowSegment>,
    segments: Option<Vec<Arc<RowSegment>>>,
}

/// One emitted list element before any downstream alias rebinding.
pub struct UnwindOccurrence {
    pub alias: String,
    pub index: u32,
    pub value: Series,
}

/// A subquery evaluated for one input row. Witnesses stay in traversal order
/// and retain their own nested scopes. An empty vector records a miss.
pub struct SubqueryTrace {
    pub alias: Option<String>,
    pub kind: SubqueryKind,
    pub witnesses: Vec<RowProvenance>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubqueryKind {
    Exists,
    NotExists,
    Count,
    Collect,
}

/// One input binding tuple or the union of a group's binding tuples.
#[derive(Default)]
pub struct RowSegment {
    pub nodes: Vec<RuntimeBinding>,
    pub links: Vec<RuntimeBinding>,
    /// Start of each physical slot in links. A slot can contribute zero
    /// occurrences (padding), one fixed Link, or an entire open range.
    link_offsets: Vec<usize>,
    pub data_sources: Vec<RuntimeBinding>,
    pub occurrences: Vec<UnwindOccurrence>,
    /// In query order. For grouped results inspect each contributing rows() entry.
    pub subqueries: Vec<SubqueryTrace>,
    /// Computed values at each local WITH in this witness, in clause order.
    pub local_with: Vec<BTreeMap<String, Series>>,
}
impl RowSegment {
    pub fn binding(&self, alias: &str) -> Option<&RuntimeBinding> {
        self.nodes
            .iter()
            .chain(&self.links)
            .chain(&self.data_sources)
            .find(|b| b.alias.as_deref() == Some(alias))
    }

    fn union(rows: &[Arc<Self>]) -> Self {
        // Preserve first occurrence order. Link IDs distinguish parallel edges.
        let mut nodes = HashSet::new();
        let mut links = HashSet::new();
        let mut summary = Self::default();
        for row in rows {
            for node in &row.nodes {
                if nodes.insert((&node.alias, &node.id)) {
                    summary.nodes.push(node.clone());
                }
            }
            for link in &row.links {
                if links.insert((&link.alias, &link.id, &link.path)) {
                    summary.links.push(link.clone());
                }
            }
            summary
                .data_sources
                .extend(row.data_sources.iter().cloned());
        }
        summary
    }
}

impl std::ops::Deref for RowProvenance {
    type Target = RowSegment;
    fn deref(&self) -> &RowSegment {
        &self.summary
    }
}

impl RowProvenance {
    /// Ordinary projections contribute one row. A global reduction can have none.
    pub fn rows(&self) -> impl ExactSizeIterator<Item = &RowSegment> {
        self.segments
            .as_deref()
            .unwrap_or_else(|| std::slice::from_ref(&self.summary))
            .iter()
            .map(Arc::as_ref)
    }

    /// A singular binding is only meaningful for a single contributing row.
    pub fn binding(&self, alias: &str) -> Option<&RuntimeBinding> {
        let mut rows = self.rows();
        if rows.len() != 1 {
            return None;
        }
        rows.next()?.binding(alias)
    }
}

pub struct CellBindingTrace<'a> {
    /// Position in the reducer input Series. Multiple rows can share a group.
    pub input_index: usize,
    pub reference: &'a ColumnReference,
    pub binding: &'a RuntimeBinding,
    pub value: Series,
}
pub struct CellTrace<'a> {
    /// Ordered WHEN results and coalesce presence checks. A candidate's
    /// own decisions precede its presence check. Stop at the first hit.
    pub case_path: &'a [Option<bool>],
    pub inputs: Option<&'a Series>,
    pub value: Series,
    pub lineage: &'a ColumnLineage,
    pub bindings: Vec<CellBindingTrace<'a>>,
}
pub type RowTrace<'a> = BTreeMap<String, CellTrace<'a>>;
pub struct LineageReport<'a> {
    pub columns: &'a BTreeMap<String, ColumnLineage>,
    pub rows: Vec<RowTrace<'a>>,
}

pub(super) fn trace_cell<'a>(
    name: &str,
    value: Series,
    lineage: &'a ColumnLineage,
    runtime: Option<&'a RowProvenance>,
) -> SourceResult<CellTrace<'a>> {
    let bindings = trace_bindings(lineage, runtime)?;
    Ok(CellTrace {
        case_path: runtime
            .and_then(|row| row.case_paths.get(name))
            .map(Vec::as_slice)
            .unwrap_or_default(),
        inputs: runtime.and_then(|r| r.inputs.get(lineage.reducer_alias.as_ref()?)),
        value,
        lineage,
        bindings,
    })
}

fn trace_bindings<'a>(
    lineage: &'a ColumnLineage,
    runtime: Option<&'a RowProvenance>,
) -> SourceResult<Vec<CellBindingTrace<'a>>> {
    let mut bindings = Vec::new();
    if let Some(runtime) = runtime {
        let mut indices = runtime
            .groups
            .iter()
            .enumerate()
            .flat_map(|(i, group)| std::iter::repeat_n(i, group.rows().len()));
        for (row_index, row) in runtime.rows().enumerate() {
            let input_index = indices.next().unwrap_or(row_index);
            for reference in &lineage.references {
                let missing = || {
                    SourceError::Response(format!("missing runtime binding {}", reference.alias))
                };
                let witnesses = if let Some(index) = reference.path_link {
                    let first = *row.link_offsets.get(index).ok_or_else(missing)?;
                    let end = row
                        .link_offsets
                        .get(index + 1)
                        .copied()
                        .unwrap_or(row.links.len());
                    &row.links[first..end]
                } else {
                    std::slice::from_ref(row.binding(&reference.alias).ok_or_else(missing)?)
                };
                for binding in witnesses {
                    // A missed named Link still has a null binding for direct
                    // property reads, but it was never traversed by the Path.
                    if reference.path_link.is_some() && binding.id.is_none() {
                        continue;
                    }
                    bindings.push(CellBindingTrace {
                        input_index,
                        reference,
                        binding,
                        value: match reference.entity {
                            Some(super::super::gql_ir::EntityField::Id) | None => {
                                binding.record.get_column(&reference.property)?
                            }
                            Some(op) => {
                                op.read(&binding.record, binding.kind, &reference.property)?
                            }
                        },
                    });
                }
            }
        }
    }
    Ok(bindings)
}

impl RowProvenance {
    /// Trace a materialized LET column against the writers visible to that query.
    /// Indices belong to the producing run, even when a later Runner loads this row.
    pub fn trace_snapshot_writes(&self, column: &str) -> SourceResult<Vec<CellWriteTrace<'_>>> {
        self.cell_writers(column, |binding, property| {
            self.write_snapshot.as_ref()?.writer(binding, property)
        })
    }

    pub(super) fn cell_writers<'a>(
        &'a self,
        column: &str,
        writer: impl Fn(&'a RuntimeBinding, &str) -> Option<PropertyWriteTrace<'a>>,
    ) -> SourceResult<Vec<CellWriteTrace<'a>>> {
        let lineage = self
            .columns
            .get(column)
            .ok_or_else(|| SourceError::Request(format!("unknown RETURN column '{column}'")))?;
        let path = self
            .case_paths
            .get(column)
            .map(Vec::as_slice)
            .unwrap_or_default();
        let selected = self.dependencies.selected(column, path);
        Ok(trace_bindings(lineage, Some(self))?
            .into_iter()
            .filter(|input| {
                selected
                    .as_ref()
                    .is_none_or(|refs| refs.contains(input.reference))
            })
            .map(|input| CellWriteTrace {
                writer: if input.reference.entity.is_some() {
                    None
                } else {
                    writer(input.binding, &input.reference.property)
                },
                input,
            })
            .collect())
    }
}

impl<'a> CellBindingTrace<'a> {
    /// Follow a LOAD property back to the producing LET's historical writers.
    pub fn trace_source_writes(&self) -> SourceResult<Option<Vec<CellWriteTrace<'a>>>> {
        if self.reference.entity.is_some() {
            return Ok(None);
        }
        let Some(row) = self.binding.source.as_deref() else {
            return Ok(None);
        };
        let name = &self.reference.property;
        if !row.columns.contains_key(name) {
            return Ok(None);
        }
        row.trace_snapshot_writes(name).map(Some)
    }

    /// Follow a projected property into the query that produced this binding.
    /// Physical inputs and provider-generated metadata have no inner RETURN.
    pub fn trace_source(&self) -> SourceResult<Option<CellTrace<'a>>> {
        if self.reference.entity.is_some() {
            return Ok(None);
        }
        let Some(row) = self.binding.source.as_deref() else {
            return Ok(None);
        };
        let Some(lineage) = row.columns.get(&self.reference.property) else {
            return Ok(None);
        };
        trace_cell(
            &self.reference.property,
            self.value.clone(),
            lineage,
            Some(row),
        )
        .map(Some)
    }
}

impl Runner {
    /// Match structural column references to the bindings of exactly one result row.
    pub fn trace_row(&self, index: usize) -> SourceResult<RowTrace<'_>> {
        let results = self
            .results()
            .filter(|r| index < r.row_count())
            .ok_or_else(|| SourceError::Request(format!("trace row {index} out of bounds")))?;
        let row = results.slice(index as i64, 1);
        let mut cells = BTreeMap::new();
        for (name, lineage) in &self.metadata().info.returns {
            let runtime = self.provenance().get(index).map(Arc::as_ref);
            cells.insert(
                name.clone(),
                trace_cell(name, row.get_column(name)?, lineage, runtime)?,
            );
        }
        Ok(cells)
    }
    pub fn lineage(&self) -> SourceResult<LineageReport<'_>> {
        let count = self.results().map_or(0, GDSDataFrame::row_count);
        Ok(LineageReport {
            columns: &self.metadata().info.returns,
            rows: (0..count)
                .map(|index| self.trace_row(index))
                .collect::<SourceResult<_>>()?,
        })
    }
}

pub(crate) const LOAD_INDEX: &str = "__fq_load_index";

enum Traversal {
    Fixed(Direction),
    PerRow(String),
    PathRecord,
}

struct Slot {
    repeated: bool,
    alias: Option<String>,
    kind: BindingKind,
    label: Option<String>,
    traversal: Traversal,
    columns: Vec<(String, String)>,
    file: Option<(String, String)>,
}

#[derive(Default)]
pub(crate) struct Capture {
    pub(super) write_snapshot: Option<Arc<WriteSnapshot>>,
    dependencies: Arc<Dependencies>,
    slots: Vec<Slot>,
    branches: Vec<BranchCapture>,
    local_with: Vec<BTreeMap<String, String>>,
    columns: Arc<BTreeMap<String, ColumnLineage>>,
    pub hidden: Vec<String>,
    pub nodes: HashMap<String, Arc<RowProvenance>>,
    pub links: HashMap<String, Arc<RowProvenance>>,
    pub loaded: Provenance,
    pub(super) load_name: Option<String>,
    load_index: Option<String>,
    case_slots: HashMap<String, Arc<CaseProbe>>,
    case_outputs: BTreeMap<String, Arc<CaseProbe>>,
    layers: Vec<GroupCapture>,
    unwinds: Vec<UnwindSlot>,
    reserved: HashSet<String>,
}

struct BranchCapture {
    alias: Option<String>,
    kind: SubqueryKind,
    columns: Vec<String>,
    inner: Capture,
}

#[derive(Default)]
struct GroupCapture {
    local_with: Vec<BTreeMap<String, String>>,
    snapshot_count: usize,
    unwinds: Vec<UnwindSlot>,
    inputs: BTreeMap<String, String>,
    values: BTreeMap<String, String>,
}

struct UnwindSlot {
    alias: String,
    element: String,
    index: String,
}

impl UnwindSlot {
    fn read(&self, frame: &GDSDataFrame, row: usize) -> SourceResult<UnwindOccurrence> {
        let index = frame
            .dataframe()
            .column(&self.index)?
            .u32()?
            .get(row)
            .ok_or_else(|| SourceError::Response("missing UNWIND position".into()))?;
        let mut value = frame.get_column(&self.element)?.slice(row as i64, 1);
        value.rename(self.alias.clone().into());
        Ok(UnwindOccurrence {
            alias: self.alias.clone(),
            index,
            value,
        })
    }
}

/// Physical predicate columns follow the same sorts, filters and slices as
/// the result. Walking the selected edges avoids guessing from equal values.
enum CaseProbe {
    Branch {
        key: String,
        yes: Option<Arc<Self>>,
        no: Option<Arc<Self>>,
    },
    Coalesce(Vec<(Option<Arc<Self>>, String)>),
}

impl CaseProbe {
    fn append(
        &self,
        frame: &GDSDataFrame,
        index: usize,
        path: &mut Vec<Option<bool>>,
    ) -> SourceResult<()> {
        let outcome = |key: &str| -> SourceResult<_> {
            Ok(frame.dataframe().column(key)?.bool()?.get(index))
        };
        match self {
            Self::Branch { key, yes, no } => {
                let test = outcome(key)?;
                path.push(test);
                if let Some(next) = if test == Some(true) { yes } else { no } {
                    next.append(frame, index, path)?;
                }
            }
            Self::Coalesce(candidates) => {
                for (candidate, key) in candidates {
                    if let Some(nested) = candidate {
                        nested.append(frame, index, path)?;
                    }
                    let present = outcome(key)?;
                    path.push(present);
                    if present == Some(true) {
                        break;
                    }
                }
            }
        }
        Ok(())
    }
}

impl Capture {
    // Walk authored choices alongside their lowered Polars values. This keeps
    // guarded conversions intact and excludes implementation-only branches.
    fn case_probe(
        &mut self,
        authored: &GDSExpr,
        expr: &GDSExpr,
        variables: &HashMap<String, String>,
        copies: &mut Vec<GDSExpr>,
    ) -> Option<Arc<CaseProbe>> {
        match (authored, expr) {
            (GDSExpr::Column(name), _) => self
                .case_slots
                .get(variables.get(super::metadata::choice_alias(name)?)?)
                .cloned(),
            (GDSExpr::Alias(value, _), GDSExpr::Alias(inner, _)) => {
                self.case_probe(value, inner, variables, copies)
            }
            (
                GDSExpr::Ternary {
                    truthy: yes,
                    falsy: no,
                    ..
                },
                GDSExpr::Ternary {
                    predicate,
                    truthy,
                    falsy,
                },
            ) => {
                let key = self.hidden_key();
                copies.push(predicate.as_ref().clone().alias(&key));
                Some(Arc::new(CaseProbe::Branch {
                    key,
                    yes: self.case_probe(yes, truthy, variables, copies),
                    no: self.case_probe(no, falsy, variables, copies),
                }))
            }
            (
                GDSExpr::Function {
                    function: FunctionExpr::Coalesce,
                    input: candidates,
                },
                GDSExpr::Function {
                    function: FunctionExpr::Coalesce,
                    input,
                },
            ) => {
                let mut probes = Vec::with_capacity(input.len());
                for (candidate, value) in candidates.iter().zip(input) {
                    let nested = self.case_probe(candidate, value, variables, copies);
                    let key = self.hidden_key();
                    copies.push(value.clone().is_not_null().alias(&key));
                    probes.push((nested, key));
                }
                Some(Arc::new(CaseProbe::Coalesce(probes)))
            }
            _ => None,
        }
    }

    /// Copy the evaluated slots before any later local clause rebinds them.
    pub fn capture_local_with(
        &mut self,
        columns: &[super::super::gql_ir::ExpressionItem],
        variables: &HashMap<String, String>,
    ) -> Vec<GDSExpr> {
        let mut slots = BTreeMap::new();
        let mut copies = Vec::with_capacity(columns.len());
        for item in columns {
            let key = self.hidden_key();
            copies.push(col(&variables[&item.alias]).alias(&key));
            slots.insert(item.alias.clone(), key);
        }
        if let Some(layer) = self.layers.last_mut() {
            layer.local_with.push(slots);
        } else {
            self.local_with.push(slots);
        }
        copies
    }

    pub fn capture_with_cases(
        &mut self,
        columns: &[super::super::gql_ir::ExpressionItem],
        variables: &HashMap<String, String>,
        expressions: &mut Vec<GDSExpr>,
    ) {
        // All siblings read the incoming scope, including a replaced alias.
        let mut copies = Vec::new();
        let mut updates = Vec::new();
        for (column, expr) in columns.iter().zip(expressions.iter()) {
            if let GDSExpr::Alias(inner, slot) = expr {
                updates.push((
                    slot.to_string(),
                    self.case_probe(&column.expression, inner, variables, &mut copies),
                ));
            }
        }
        for (slot, probe) in updates {
            self.rebind_case(slot, probe);
        }
        expressions.extend(copies);
    }

    fn rebind_case(&mut self, slot: String, probe: Option<Arc<CaseProbe>>) {
        if let Some(probe) = probe {
            self.case_slots.insert(slot, probe);
        } else {
            self.case_slots.remove(&slot);
        }
    }

    pub fn capture_return_property(&mut self, alias: &str, slot: &str) {
        if let Some(probe) = self.case_slots.get(slot) {
            self.case_outputs.insert(alias.into(), probe.clone());
        }
    }

    pub fn capture_return_case(
        &mut self,
        column: &super::super::gql_ir::ExpressionItem,
        expr: &GDSExpr,
        variables: &HashMap<String, String>,
        copies: &mut Vec<GDSExpr>,
    ) {
        if let Some(probe) = self.case_probe(&column.expression, expr, variables, copies) {
            self.case_outputs.insert(column.alias.clone(), probe);
        }
    }

    pub fn forget_case(&mut self, slot: &str) {
        self.case_slots.remove(slot);
    }

    pub fn initialize(&mut self, tree: &AstNode) {
        let mut metadata = super::RunnerMetadata::default();
        self.dependencies = Arc::new(metadata.inspect(tree));
        self.columns = Arc::new(metadata.info.returns);
        self.reserved.extend(self.columns.keys().cloned());
        for op in std::iter::successors(Some(tree), |n| n.children().next()) {
            if let AstNode::AggregatedWith {
                keys, aggregates, ..
            } = op
            {
                self.reserved.extend(
                    keys.iter()
                        .chain(aggregates.iter().map(|a| &a.input))
                        .map(|item| item.alias.clone()),
                );
            }
        }
    }

    /// Add snapshot columns to the same plan that produces the projection.
    /// Copy before RETURN so even an alias like n0_id cannot overwrite evidence.
    pub fn prepare(
        &mut self,
        tree: &AstNode,
        mut frame: GDSLazyFrame,
        bindings: &HashMap<String, (String, BindingKind)>,
    ) -> Result<GDSLazyFrame, MatchError> {
        // The first grouping snapshots the live bindings. Subsequent groups
        // carry these columns as nested lists in the same lazy plan.
        if !self.layers.is_empty() {
            return Ok(frame);
        }
        let names = frame.columns()?;
        let used = &mut self.reserved;
        used.extend(names.iter().cloned());
        let mut copies = Vec::new();
        let mut next = 0;
        let mut copy = |name: &str| {
            let key = loop {
                let key = format!("__fq_provenance_{next}");
                next += 1;
                if used.insert(key.clone()) {
                    break key;
                }
            };
            copies.push(col(name).alias(&key));
            self.hidden.push(key.clone());
            key
        };
        let mut slot = |prefix: &str,
                        alias: Option<&str>,
                        kind,
                        label: Option<&String>,
                        direction,
                        repeated: bool| {
            let file = if kind == BindingKind::Record && prefix != "load" {
                Some((
                    copy(&format!("__fq_uri_{prefix}")),
                    copy(&format!("__fq_index_{prefix}")),
                ))
            } else {
                None
            };
            let traversal = match direction {
                Some(d) => Traversal::Fixed(d),
                None if repeated => Traversal::PathRecord,
                None => Traversal::PerRow(copy(&reverse_key(prefix))),
            };
            let prefix = format!("{prefix}_");
            let columns = names
                .iter()
                .filter_map(|name| {
                    name.strip_prefix(&prefix)
                        .map(|property| (copy(name), property.to_owned()))
                })
                .collect();
            self.slots.push(Slot {
                repeated,
                alias: alias
                    .filter(|name| !super::super::gql_ir::pattern::anonymous(name))
                    .map(str::to_owned),
                kind,
                label: label.cloned(),
                traversal,
                columns,
                file,
            });
        };
        let chain: Vec<_> = std::iter::successors(Some(tree), |n| n.children().next()).collect();
        let mut seen = HashSet::new();
        let mut hop = 0;
        for op in chain.into_iter().rev() {
            match op {
                AstNode::Match { start, links } | AstNode::MatchNext { start, links, .. } => {
                    for node in std::iter::once(start).chain(links.iter().map(|l| &l.target)) {
                        if seen.insert(node.variable.clone()) {
                            slot(
                                &bindings[&node.variable].0,
                                Some(&node.variable),
                                BindingKind::Node,
                                node.label.as_ref(),
                                Some(Direction::Outgoing),
                                false,
                            );
                        }
                    }
                    for link in links {
                        slot(
                            &format!("l{hop}"),
                            link.variable.as_deref(),
                            BindingKind::Link,
                            link.label.as_ref(),
                            link.direction,
                            false,
                        );
                        hop += 1;
                    }
                }
                AstNode::MatchRange { start, .. }
                | AstNode::MatchRanges { start, .. }
                | AstNode::OptionalPath { start, .. } => {
                    let segments = op.path_segments();
                    let mut next = hop;
                    let visits = std::iter::once((start, 0, false)).chain(
                        segments
                            .iter()
                            .map(|s| (&s.link.target, s.width(), s.uses_list_slot())),
                    );
                    for (node, width, list) in visits {
                        if list {
                            slot(
                                &format!("visits{next}"),
                                None,
                                BindingKind::Node,
                                None,
                                Some(Direction::Outgoing),
                                true,
                            );
                        }
                        for i in 1..width {
                            slot(
                                &format!("step{}", next + i),
                                None,
                                BindingKind::Node,
                                None,
                                Some(Direction::Outgoing),
                                false,
                            );
                        }
                        next += width;
                        if seen.insert(node.variable.clone()) {
                            slot(
                                &bindings[&node.variable].0,
                                Some(&node.variable),
                                BindingKind::Node,
                                node.label.as_ref(),
                                Some(Direction::Outgoing),
                                false,
                            );
                        }
                    }
                    for segment in segments.iter() {
                        let edge = &segment.link;
                        let name = if segment.hops.is_none() {
                            edge.variable.as_deref()
                        } else {
                            None
                        };
                        let prefix = if segment.uses_list_slot() {
                            "trail"
                        } else {
                            "l"
                        };
                        for _ in 0..segment.width() {
                            slot(
                                &format!("{prefix}{hop}"),
                                name,
                                BindingKind::Link,
                                edge.label.as_ref(),
                                edge.direction,
                                segment.uses_list_slot(),
                            );
                            hop += 1;
                        }
                    }
                }
                AstNode::OptionalLink { variable, kind, .. } => {
                    slot(
                        &bindings[variable].0,
                        Some(variable),
                        BindingKind::Link,
                        kind.as_ref(),
                        Some(Direction::Outgoing),
                        false,
                    );
                    hop += 1;
                }
                AstNode::LoadEach { variable, .. }
                | AstNode::LoadBinding { variable, .. }
                | AstNode::LoadFile { variable, .. } => {
                    // Runner already captured the resolved URI for a file input.
                    if let AstNode::LoadBinding { name, .. } = op {
                        self.load_name = Some(format!("let://{name}"));
                    }
                    slot(
                        &bindings[variable].0,
                        Some(variable),
                        BindingKind::Record,
                        None,
                        Some(Direction::Outgoing),
                        false,
                    );
                }
                _ => {}
            }
        }
        if self.load_name.is_some() {
            self.load_index = Some(copy(LOAD_INDEX));
        }
        Ok(frame.with_columns_exprs(copies))
    }

    /// Aggregate every inner snapshot alongside the subquery result. Parent
    /// column names are independent of the names inside the child plan.
    pub fn register_branch(
        &mut self,
        inner: Capture,
        alias: Option<&str>,
        kind: SubqueryKind,
    ) -> Vec<(String, GDSExpr)> {
        let columns: Vec<_> = inner.hidden.iter().map(|_| self.hidden_key()).collect();
        let expressions = inner
            .hidden
            .iter()
            .zip(&columns)
            .map(|(local, outer)| (outer.clone(), col(local).implode(true)))
            .collect();
        self.branches.push(BranchCapture {
            alias: alias.map(str::to_owned),
            kind,
            columns,
            inner,
        });
        expressions
    }

    pub fn begin_group(&mut self) {
        self.case_slots.clear();
        self.layers.push(GroupCapture {
            snapshot_count: self.hidden.len(),
            ..Default::default()
        });
    }

    pub fn register_unwind(&mut self, alias: &str) -> (String, String) {
        let element = self.hidden_key();
        let index = self.hidden_key();
        let slot = UnwindSlot {
            alias: alias.into(),
            element: element.clone(),
            index: index.clone(),
        };
        // A post-group UNWIND belongs to the emitted group, not to every
        // source row that was reduced to produce its list.
        match self.layers.last_mut() {
            Some(layer) => layer.unwinds.push(slot),
            None => self.unwinds.push(slot),
        }
        (element, index)
    }

    fn hidden_key(&mut self) -> String {
        let mut index = self.hidden.len();
        loop {
            let name = format!("__fq_input_{index}");
            if self.reserved.insert(name.clone()) {
                self.hidden.push(name.clone());
                return name;
            }
            index += 1;
        }
    }

    pub fn register_input(&mut self, alias: &str) -> String {
        let key = self.hidden_key();
        self.layers
            .last_mut()
            .expect("active group")
            .inputs
            .insert(alias.into(), key.clone());
        key
    }

    pub fn register_value(&mut self, alias: &str) -> String {
        let key = self.hidden_key();
        self.layers
            .last_mut()
            .expect("active group")
            .values
            .insert(alias.into(), key.clone());
        key
    }

    pub fn split(mut self, frame: GDSDataFrame) -> SourceResult<(GDSDataFrame, Provenance)> {
        let hidden = self.hidden.iter().map(String::as_str).collect::<Vec<_>>();
        let public = frame.drop(&hidden, true)?;
        let columns = self.columns.clone();
        let cases = std::mem::take(&mut self.case_outputs);
        let mut rows = self.decode_rows(&frame, &self)?;
        for (index, row) in rows.iter_mut().enumerate() {
            row.columns = columns.clone();
            row.write_snapshot = self.write_snapshot.clone();
            row.dependencies = self.dependencies.clone();
            for (name, probe) in &cases {
                probe.append(
                    &frame,
                    index,
                    row.case_paths.entry(name.clone()).or_default(),
                )?;
            }
        }
        Ok((public, rows.into_iter().map(Arc::new).collect()))
    }

    fn decode_rows(
        &self,
        frame: &GDSDataFrame,
        sources: &Capture,
    ) -> SourceResult<Vec<RowProvenance>> {
        if self.layers.is_empty() {
            Ok(self
                .read_segments(frame, sources)?
                .into_iter()
                .map(|summary| RowProvenance {
                    summary: Arc::new(summary),
                    ..Default::default()
                })
                .collect())
        } else {
            self.decode_groups(frame, &self.layers, sources)
        }
    }

    // Each aggregation adds exactly one list level to earlier snapshots.
    // Peel one level at a time, preserving the boundaries between groups.
    fn decode_groups(
        &self,
        frame: &GDSDataFrame,
        layers: &[GroupCapture],
        sources: &Capture,
    ) -> SourceResult<Vec<RowProvenance>> {
        let (layer, earlier) = layers.split_last().expect("active group");
        let mut groups = (0..frame.row_count())
            .map(|_| RowProvenance {
                segments: Some(Vec::new()),
                ..Default::default()
            })
            .collect::<Vec<_>>();
        for (alias, key) in &layer.values {
            let values = frame.get_column(key)?;
            for (i, group) in groups.iter_mut().enumerate() {
                group
                    .values
                    .insert(alias.clone(), values.slice(i as i64, 1));
            }
        }
        for (alias, key) in &layer.inputs {
            let values = frame.get_column(key)?;
            let lists = values.list()?;
            for (i, group) in groups.iter_mut().enumerate() {
                let inputs = lists
                    .get_as_series(i)
                    .ok_or_else(|| SourceError::Response("missing aggregate inputs".into()))?;
                if group
                    .inputs
                    .values()
                    .next()
                    .is_some_and(|v| v.len() != inputs.len())
                {
                    return Err(SourceError::Response(
                        "aggregate input length mismatch".into(),
                    ));
                }
                group.inputs.insert(alias.clone(), inputs);
            }
        }
        let snapshots = self.hidden[..layer.snapshot_count]
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>();
        let length = |group: &RowProvenance| group.inputs.values().next().map_or(0, |s| s.len());
        let total = groups.iter().map(length).sum::<usize>();
        if total > 0 {
            let mut inputs = frame.select_columns(&snapshots)?;
            // Polars explode emits a synthetic null row for an empty list.
            // Empty global groups have no contributing rows.
            if groups.iter().any(|group| length(group) == 0) {
                inputs = inputs.filter(
                    col(snapshots[0])
                        .list()
                        .len()
                        .gt(crate::collections::dataframe::lit(0u32)),
                )?;
            }
            let flat = inputs.explode(&snapshots)?;
            if flat.row_count() != total {
                return Err(SourceError::Response(
                    "aggregate snapshot length mismatch".into(),
                ));
            }
            if earlier.is_empty() {
                let mut segments = self
                    .read_segments(&flat, sources)?
                    .into_iter()
                    .map(Arc::new);
                for group in &mut groups {
                    let rows: Vec<_> = segments.by_ref().take(length(group)).collect();
                    group.segments = Some(rows);
                }
            } else {
                let mut inner = self.decode_groups(&flat, earlier, sources)?.into_iter();
                for group in &mut groups {
                    group.groups = inner.by_ref().take(length(group)).collect();
                    let rows: Vec<_> = group
                        .groups
                        .iter()
                        .flat_map(|g| g.segments.iter().flatten().cloned())
                        .collect();
                    group.segments = Some(rows);
                }
            }
        }
        for (i, group) in groups.iter_mut().enumerate() {
            let mut summary = RowSegment::union(group.segments.as_deref().unwrap_or_default());
            for slot in &layer.unwinds {
                summary.occurrences.push(slot.read(frame, i)?);
            }
            Self::read_local_with(&layer.local_with, frame, i, &mut summary)?;
            group.summary = Arc::new(summary);
        }
        Ok(groups)
    }

    fn read_local_with(
        clauses: &[BTreeMap<String, String>],
        frame: &GDSDataFrame,
        i: usize,
        row: &mut RowSegment,
    ) -> SourceResult<()> {
        for clause in clauses {
            let mut values = BTreeMap::new();
            for (alias, key) in clause {
                let mut value = frame.get_column(key)?.slice(i as i64, 1);
                value.rename(alias.as_str().into());
                values.insert(alias.clone(), value);
            }
            row.local_with.push(values);
        }
        Ok(())
    }

    fn read_segments(
        &self,
        frame: &GDSDataFrame,
        sources: &Capture,
    ) -> SourceResult<Vec<RowSegment>> {
        let mut rows: Vec<RowSegment> = (0..frame.row_count())
            .map(|_| RowSegment::default())
            .collect();
        for (i, row) in rows.iter_mut().enumerate() {
            Self::read_local_with(&self.local_with, frame, i, row)?;
        }
        for slot in &self.unwinds {
            for (i, row) in rows.iter_mut().enumerate() {
                row.occurrences.push(slot.read(frame, i)?);
            }
        }
        for slot in &self.slots {
            let columns = slot
                .columns
                .iter()
                .map(|(key, name)| col(key).alias(name))
                .collect::<Vec<_>>();
            let table = frame.select(&columns)?;
            for (i, row) in rows.iter_mut().enumerate() {
                if slot.kind == BindingKind::Link {
                    row.link_offsets.push(row.links.len());
                }
                let expanded;
                let (table, positions) = if slot.repeated {
                    let Some(records) = table.get_column("records")?.list()?.get_as_series(i)
                    else {
                        continue;
                    };
                    expanded = GDSDataFrame::new(records.struct_()?.clone().unnest());
                    let n = expanded.height();
                    let positions = if slot.kind == BindingKind::Node {
                        // The two named endpoints already have their own slots.
                        1..n.saturating_sub(1)
                    } else {
                        0..n
                    };
                    (&expanded, positions)
                } else {
                    (&table, i..i + 1)
                };
                for i in positions {
                    let text = |key: &str| -> SourceResult<Option<String>> {
                        Ok(table
                            .dataframe()
                            .column(key)?
                            .str()?
                            .get(i)
                            .map(str::to_owned))
                    };
                    let mut binding = RuntimeBinding {
                        kind: slot.kind,
                        alias: slot.alias.clone(),
                        label: slot.label.clone(),
                        record: table.slice(i as i64, 1),
                        id: None,
                        path: Vec::new(),
                        source: None,
                        data_source: None,
                        source_index: None,
                    };
                    match slot.kind {
                        BindingKind::Node => {
                            binding.id = text("id")?;
                            if binding.id.is_none() && slot.alias.is_none() {
                                continue;
                            }
                            binding.source = binding
                                .id
                                .as_ref()
                                .and_then(|id| sources.nodes.get(id))
                                .cloned();
                            row.nodes.push(binding);
                        }
                        BindingKind::Link => {
                            binding.id = text("id")?;
                            if binding.id.is_none() && slot.alias.is_none() {
                                continue;
                            }
                            if let Some(id) = &binding.id {
                                binding.source = sources.links.get(id).cloned();
                                let missing = || SourceError::Response("null Link endpoint".into());
                                let stored = |d: Direction| -> SourceResult<Vec<String>> {
                                    Ok(vec![
                                        text(d.anchor_column())?.ok_or_else(missing)?,
                                        text(d.next_column())?.ok_or_else(missing)?,
                                    ])
                                };
                                binding.path = match &slot.traversal {
                                    Traversal::Fixed(d) => stored(*d)?,
                                    Traversal::PerRow(key) => {
                                        let reverse = frame
                                            .get_column(key)?
                                            .bool()?
                                            .get(i)
                                            .ok_or_else(missing)?;
                                        stored(if reverse {
                                            Direction::Incoming
                                        } else {
                                            Direction::Outgoing
                                        })?
                                    }
                                    Traversal::PathRecord => {
                                        let endpoint = |field| -> SourceResult<String> {
                                            let id = table
                                                .get_column(field)?
                                                .struct_()?
                                                .field_by_name("id")?;
                                            Ok(id.str()?.get(i).ok_or_else(missing)?.to_owned())
                                        };
                                        vec![endpoint("startNode")?, endpoint("endNode")?]
                                    }
                                };
                            }
                            row.links.push(binding);
                        }
                        BindingKind::Record => {
                            let key = if let Some((uri, index)) = &slot.file {
                                binding.data_source = frame
                                    .dataframe()
                                    .column(uri)?
                                    .str()?
                                    .get(i)
                                    .map(str::to_owned);
                                index.as_str()
                            } else {
                                binding.data_source = self.load_name.clone();
                                self.load_index.as_deref().expect("LOAD index")
                            };
                            let index =
                                frame
                                    .dataframe()
                                    .column(key)?
                                    .u32()?
                                    .get(i)
                                    .ok_or_else(|| {
                                        SourceError::Response("missing LOAD index".into())
                                    })?;
                            binding.source_index = Some(index);
                            if slot.file.is_none() && !self.loaded.is_empty() {
                                binding.source = Some(
                                    self.loaded
                                        .get(index as usize)
                                        .ok_or_else(|| {
                                            SourceError::Response("invalid LOAD index".into())
                                        })?
                                        .clone(),
                                );
                            }
                            row.data_sources.push(binding);
                        }
                    }
                }
            }
        }
        for branch in &self.branches {
            // Every matched group contains at least one row. A left-join miss
            // has null lists and must contribute no synthetic exploded row.
            let first = &branch.columns[0];
            let lists = frame.dataframe().column(first)?.list()?;
            let lengths: Vec<_> = (0..rows.len())
                .map(|i| lists.get_as_series(i).map_or(0, |s| s.len()))
                .collect();
            let mut witnesses = Vec::new();
            if lengths.iter().any(|&n| n != 0) {
                let names: Vec<_> = branch.columns.iter().map(String::as_str).collect();
                let restore: Vec<_> = names
                    .iter()
                    .zip(&branch.inner.hidden)
                    .map(|(key, local)| col(key).alias(local))
                    .collect();
                let flat = frame
                    .select_columns(&names)?
                    .drop_nulls(Some(&[first]))?
                    .explode(&names)?
                    .select(&restore)?;
                if flat.row_count() != lengths.iter().sum::<usize>() {
                    return Err(SourceError::Response(
                        "subquery witness length mismatch".into(),
                    ));
                }
                witnesses = branch.inner.decode_rows(&flat, sources)?;
            }
            let mut witnesses = witnesses.into_iter();
            for (row, length) in rows.iter_mut().zip(lengths) {
                row.subqueries.push(SubqueryTrace {
                    kind: branch.kind,
                    alias: branch.alias.clone(),
                    witnesses: witnesses.by_ref().take(length).collect(),
                });
            }
        }
        Ok(rows)
    }
}

impl Runner {
    /// Walk captured property inputs depth first, starting at depth zero.
    /// Preserve repeated contributions. Exceeding the total visit budget
    /// returns an error instead of presenting a partial explanation.
    pub fn walk_cell_writes(
        &self,
        row: usize,
        column: &str,
        max_visits: usize,
    ) -> SourceResult<Vec<(usize, CellWriteTrace<'_>)>> {
        let mut pending = Vec::new();
        let mut path = Vec::new();
        let mut inputs = self.trace_cell_writes(row, column)?;
        let mut depth = 0;
        loop {
            if inputs.len() > max_visits - path.len() - pending.len() {
                return Err(SourceError::Request(format!(
                    "cell provenance exceeds {max_visits} visits"
                )));
            }
            pending.extend(inputs.into_iter().rev().map(|input| (depth, input)));
            let Some((level, trace)) = pending.pop() else {
                return Ok(path);
            };
            // A writer's projected field belongs to its own LET snapshot.
            // Without a local writer, a LOAD or virtual binding can still
            // point to the query that produced the property.
            inputs = if let Some(writer) = &trace.writer {
                match (&writer.write.origin.input, writer.pointer.as_deref()) {
                    (Some(input), Some(pointer)) => match (&input.source, input.column(pointer)) {
                        (Some(source), Some(name)) => source.trace_snapshot_writes(name)?,
                        _ => Vec::new(),
                    },
                    _ => Vec::new(),
                }
            } else {
                trace.input.trace_source_writes()?.unwrap_or_default()
            };
            path.push((level, trace));
            depth = level + 1;
        }
    }
}
