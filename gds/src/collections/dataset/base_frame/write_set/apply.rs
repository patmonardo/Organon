//! Apply a complete query batch to the existing Polars graph Frames.
//!
//! Layer: Kernel. Target: empirical adequacy and conceptual validity. The
//! published graph and collector change only after validation succeeds.
//! Polars clones share column buffers; changed columns/filters can allocate.
//! No second record store, file IO or durable transaction is introduced here.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value};

use super::{canonical_key, replace_refs, WriteResponse, WriteResult, WriteSet};
use crate::collections::dataframe::{
    col, lit,
    pl::{AnyValue, DataFrame, DataType, NamedFrom, Series},
    when, GDSDataFrame, GDSExpr, GDSLazyFrame,
};
use crate::collections::dataset::base_frame::{
    gql_ir::{AstNode, BindingKind},
    kg::KnowledgeGraph,
    source_provider::{CancellationToken, SourceArguments, SourceError, SourceResult},
    statement::Statement,
};
use crate::collections::dataset::node::object::property_equality;

/// How a successful operation reached a graph element. A matched MERGE
/// can also apply onMatch properties, or leave the element unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WriteAction {
    Created,
    Matched,
    Updated,
}

pub(in crate::collections::dataset::base_frame) type WriteTargets =
    BTreeMap<BindingKind, BTreeMap<String, TargetHistory>>;

#[derive(Default)]
pub(in crate::collections::dataset::base_frame) struct TargetHistory {
    pub writes: Vec<(usize, WriteAction)>,
    pub properties: BTreeMap<String, PropertyOrigin>,
}

#[derive(Clone, Copy)]
pub(in crate::collections::dataset::base_frame) struct PropertyOrigin {
    pub index: usize,
    pub action: WriteAction,
    pub section: Option<&'static str>,
    pub cleared: bool,
}

impl TargetHistory {
    // Inspect the schema immediately after application. A later operation can
    // add a column that an earlier replacement could not have cleared.
    fn record(
        &mut self,
        index: usize,
        action: WriteAction,
        change: &Value,
        frame: &GDSDataFrame,
        link: bool,
    ) {
        self.writes.push((index, action));
        let op = change["op"].as_str().expect("validated write operation");
        if op == "replaceProperties" {
            for name in frame.column_names() {
                if !metadata(&name, link) {
                    self.properties.insert(
                        name,
                        PropertyOrigin {
                            index,
                            action,
                            section: None,
                            cleared: true,
                        },
                    );
                }
            }
        }
        // Same precedence as Batch::apply. Temporary ID resolution preserves
        // map keys and the distinction between a scalar and null.
        let sections: &[&'static str] = match (op, action) {
            (_, WriteAction::Matched) => &["onMatch"],
            ("mergeNode" | "mergeRelationship", WriteAction::Created) => &["key", "onCreate"],
            ("createNode" | "createRelationship" | "setProperties" | "replaceProperties", _) => {
                &["properties"]
            }
            _ => &[],
        };
        for &section in sections {
            if let Some(fields) = change.get(section).and_then(Value::as_object) {
                for (name, value) in fields {
                    if value.is_null() && action == WriteAction::Created {
                        // A null onCreate can suppress a key before insertion.
                        self.properties.remove(name);
                        continue;
                    }
                    if value.is_null() && frame.dataframe().column(name).is_err() {
                        continue;
                    }
                    self.properties.insert(
                        name.clone(),
                        PropertyOrigin {
                            index,
                            action,
                            section: Some(section),
                            cleared: value.is_null(),
                        },
                    );
                }
            }
        }
    }
}

impl WriteSet {
    /// Atomically publish one complete batch to an in-memory graph. This is
    /// not a disk commit or a Runner-managed provider transaction. On error,
    /// the graph, pending changes, counters and ID bindings remain unchanged.
    pub fn apply_to(&mut self, graph: &mut KnowledgeGraph) -> SourceResult<WriteResult> {
        self.begin_on(graph)?.commit()
    }

    /// Stage one or more batches on a private copy of the graph Frames.
    /// An explicit rollback or dropping the transaction restores the collector.
    pub fn begin_on<'a>(
        &'a mut self,
        graph: &'a mut KnowledgeGraph,
    ) -> SourceResult<FrameTransaction<'a>> {
        if self.sent
            || self.committed
            || self.pending.len() != self.changes.len()
            || !self.ids.is_empty()
            || !self.stats.is_empty()
        {
            return Err(request("Frame writes require a fresh, undrained WriteSet"));
        }
        if self.backend.is_some() || !self.routes.is_empty() {
            return Err(SourceError::Unsupported(
                "Frame writes take an explicit graph; backend-routed writes require a provider executor".into(),
            ));
        }
        let batch = Batch {
            nodes: graph.nodes().clone(),
            links: graph.links().clone(),
            response: WriteResponse::default(),
            deleted: BTreeSet::new(),
        };
        Ok(FrameTransaction {
            initial_len: self.pending.len(),
            initial_next: self.next,
            writes: self,
            graph,
            batch,
            staged: None,
            flushed: 0,
            failed: false,
            signal: CancellationToken::default(),
            program_refs: BTreeSet::new(),
            targets: None,
        })
    }
}

/// In-memory counterpart of FlowQuery flushWrites, commitWrites and
/// rollbackWrites. Only commit publishes the staged graph and ID callbacks.
#[must_use = "dropping an uncommitted Frame transaction rolls it back"]
pub struct FrameTransaction<'a> {
    writes: &'a mut WriteSet,
    graph: &'a mut KnowledgeGraph,
    initial_len: usize,
    initial_next: u64,
    batch: Batch,
    staged: Option<KnowledgeGraph>,
    flushed: usize,
    failed: bool,
    signal: CancellationToken,
    program_refs: BTreeSet<String>,
    targets: Option<WriteTargets>,
}

impl FrameTransaction<'_> {
    pub(in crate::collections::dataset::base_frame) fn for_runner(
        mut self,
        signal: CancellationToken,
        capture: bool,
    ) -> Self {
        self.targets = capture.then(WriteTargets::default);
        self.signal = signal;
        self
    }

    pub(in crate::collections::dataset::base_frame) fn snapshot(
        &mut self,
    ) -> SourceResult<&KnowledgeGraph> {
        self.flush()?;
        Ok(self.staged.as_ref().unwrap_or(self.graph))
    }

    /// Only the prefix visible in the last validated graph snapshot.
    pub(in crate::collections::dataset::base_frame) fn captured_writes(
        &self,
    ) -> Option<(&WriteTargets, &[Value])> {
        Some((
            self.targets.as_ref()?,
            &self.writes.changes()[..self.flushed],
        ))
    }

    pub fn signal(&self) -> CancellationToken {
        self.signal.clone()
    }

    fn check(&self) -> SourceResult<()> {
        self.signal.check()?;
        if self.failed {
            return Err(request("cannot continue a failed Frame transaction"));
        }
        Ok(())
    }

    pub fn new_ref(&mut self) -> String {
        self.writes.new_ref()
    }

    /// Program operations declare their own temporary references instead
    /// of calling new_ref on the transaction at construction time.
    pub(in crate::collections::dataset::base_frame) fn add_program_change(
        &mut self,
        change: Value,
    ) -> SourceResult<()> {
        if let Some(reference) = change
            .get("ref")
            .and_then(Value::as_str)
            .filter(|r| r.starts_with('$'))
        {
            self.program_refs.insert(reference.to_owned());
        }
        self.add(change)
    }

    pub fn add(&mut self, change: Value) -> SourceResult<()> {
        self.check()?;
        let result = self.writes.add(change);
        self.failed = result.is_err();
        result
    }

    /// Validate only the unsent suffix, retaining earlier IDs and counters.
    /// A failed flush makes the transaction ineligible for commit.
    pub fn flush(&mut self) -> SourceResult<&WriteResponse> {
        self.check()?;
        if self.flushed == self.writes.pending.len() {
            return Ok(&self.batch.response);
        }
        self.failed = true;
        if self.flushed == 0 {
            self.batch.check_namespaces()?;
        }
        // Only references resolved by *previous* flushes are substituted
        // recursively. Within this batch the operation resolves endpoints.
        let prior = (self.flushed != 0).then(|| {
            let mut refs = self.writes.refs();
            refs.extend(self.program_refs.iter().cloned());
            (refs, self.batch.response.ids.clone())
        });
        for (index, change) in self.writes.pending.iter().enumerate().skip(self.flushed) {
            self.signal.check()?;
            let target = if let Some((refs, ids)) = &prior {
                let mut resolved = change.clone();
                if let Some(fields) = resolved.as_object_mut() {
                    for (key, value) in fields {
                        // A declaration must reach Batch::bind unchanged so
                        // duplicate temporary identities are still rejected.
                        if key != "ref" {
                            replace_refs(value, ids, refs);
                        }
                    }
                }
                self.batch.apply(&resolved)?
            } else {
                self.batch.apply(change)?
            };
            if let (Some(targets), Some((kind, id, action))) = (&mut self.targets, target) {
                let link = kind == BindingKind::Link;
                let frame = if link {
                    &self.batch.links
                } else {
                    &self.batch.nodes
                };
                targets
                    .entry(kind)
                    .or_default()
                    .entry(id)
                    .or_default()
                    .record(index, action, change, frame, link);
            }
        }
        self.staged = Some(
            KnowledgeGraph::new(self.batch.nodes.clone(), self.batch.links.clone())
                .map_err(|error| request(error.to_string()))?,
        );
        self.signal.check()?;
        self.flushed = self.writes.pending.len();
        self.failed = false;
        Ok(&self.batch.response)
    }

    /// Run a fresh Statement against the latest validated Frames. A read
    /// error aborts the transaction even if the caller handles the error.
    pub fn read(
        &mut self,
        query: AstNode,
        args: Option<&SourceArguments>,
    ) -> SourceResult<GDSDataFrame> {
        let sources = self.snapshot()?.sources();
        let result = Statement::new(query, sources).run(args, Some(&self.signal));
        self.failed = result.is_err();
        result
    }

    pub fn commit(self) -> SourceResult<WriteResult> {
        Ok(self.commit_with_targets()?.0)
    }

    pub(in crate::collections::dataset::base_frame) fn commit_with_targets(
        mut self,
    ) -> SourceResult<(WriteResult, WriteTargets)> {
        self.flush()?;
        self.signal.check()?;
        if let Some(updated) = self.staged.take() {
            *self.graph = updated;
            self.writes.pending.clear();
            self.writes.sent = true;
            self.writes.committed = true;
            self.writes.absorb(std::mem::take(&mut self.batch.response));
        }
        Ok((
            self.writes.result(),
            self.targets.take().unwrap_or_default(),
        ))
    }

    /// Discard private Frames and changes added since begin_on.
    pub fn rollback(self) {}
}

impl Drop for FrameTransaction<'_> {
    fn drop(&mut self) {
        if !self.writes.committed {
            self.writes.pending.truncate(self.initial_len);
            self.writes.changes.truncate(self.initial_len);
            self.writes.next = self.initial_next;
        }
    }
}

struct Batch {
    nodes: GDSDataFrame,
    links: GDSDataFrame,
    response: WriteResponse,
    deleted: BTreeSet<(bool, String)>,
}

impl Batch {
    fn count(&mut self, key: &str, amount: usize) {
        *self.response.stats.entry(key.into()).or_default() += amount as f64;
    }

    fn check_namespaces(&self) -> SourceResult<()> {
        for frame in [&self.nodes, &self.links] {
            if let Ok(graphs) = frame.get_column("_graph") {
                if graphs
                    .str()?
                    .into_iter()
                    .any(|name| name != Some("default"))
                {
                    return Err(SourceError::Unsupported(
                        "apply_to currently serves one default graph".into(),
                    ));
                }
            }
            if frame.column_names().iter().any(|name| {
                [
                    "_leftGraph",
                    "_rightGraph",
                    "left_graph",
                    "right_graph",
                    "_properties",
                    "_type",
                ]
                .contains(&name.as_str())
            }) {
                return Err(SourceError::Unsupported("cross-graph endpoints and nested property records are not supported by flat Frame writes".into()));
            }
        }
        Ok(())
    }

    fn resolve(&self, value: &Value) -> SourceResult<String> {
        let value = value
            .as_str()
            .ok_or_else(|| request("graph IDs must be strings"))?;
        Ok(self
            .response
            .ids
            .get(value)
            .and_then(Value::as_str)
            .unwrap_or(value)
            .to_owned())
    }

    fn bind(&mut self, change: &Value, id: &str) -> SourceResult<()> {
        let reference = text(change, "ref")?;
        if self
            .response
            .ids
            .insert(reference.into(), Value::String(id.into()))
            .is_some()
        {
            return Err(request(format!(
                "duplicate temporary reference {reference}"
            )));
        }
        Ok(())
    }

    fn apply(
        &mut self,
        change: &Value,
    ) -> SourceResult<Option<(BindingKind, String, WriteAction)>> {
        for field in ["graphName", "startGraph", "endGraph"] {
            if let Some(value) = change.get(field).filter(|v| !v.is_null()) {
                if value.as_str() != Some("default") {
                    return Err(SourceError::Unsupported(format!(
                        "{field}: only the default graph is supported"
                    )));
                }
            }
        }
        match text(change, "op")? {
            "createNode" | "mergeNode" => {
                let merge = text(change, "op")? == "mergeNode";
                let labels = labels(change)?;
                let key = properties(change, "key")?;
                if merge {
                    let mut candidates = self.nodes.lazy();
                    for label in &labels {
                        candidates = filter_label(candidates, &self.nodes, label)?;
                    }
                    if let Some(id) = find(candidates, &key)? {
                        let props = properties(change, "onMatch")?;
                        set_properties(&mut self.nodes, &id, &props, false, false)?;
                        self.count("propertiesSet", props.len());
                        self.bind(change, &id)?;
                        return Ok(Some((BindingKind::Node, id, WriteAction::Matched)));
                    }
                }
                let mut props = if merge {
                    key
                } else {
                    properties(change, "properties")?
                };
                if merge {
                    props.extend(properties(change, "onCreate")?);
                }
                let id = self.fresh_id();
                let mut row = property_row(&self.nodes, &props)?;
                row.insert("id".into(), Series::new("id".into(), [id.as_str()]));
                let label_name = prepare_labels(&mut self.nodes, labels.len() > 1)?;
                row.insert(
                    label_name.clone(),
                    label_series(
                        &label_name,
                        &labels,
                        self.nodes.get_column(&label_name)?.dtype(),
                    )?,
                );
                add_graph_metadata(&self.nodes, &mut row);
                append(&mut self.nodes, row)?;
                self.count("nodesCreated", 1);
                self.count("propertiesSet", props.len());
                self.bind(change, &id)?;
                Ok(Some((BindingKind::Node, id, WriteAction::Created)))
            }
            "createRelationship" | "mergeRelationship" => {
                let source = self.resolve(required(change, "start")?)?;
                let target = self.resolve(required(change, "end")?)?;
                require_id(&self.nodes, &source)?;
                require_id(&self.nodes, &target)?;
                let kind = text(change, "type")?;
                let merge = text(change, "op")? == "mergeRelationship";
                let key = properties(change, "key")?;
                if merge {
                    let candidates = self.links.lazy().filter(
                        col("source")
                            .eq(lit(source.clone()))
                            .and(col("target").eq(lit(target.clone())))
                            .and(col("kind").eq(lit(kind.to_owned()))),
                    );
                    if let Some(id) = find(candidates, &key)? {
                        let props = properties(change, "onMatch")?;
                        set_properties(&mut self.links, &id, &props, false, true)?;
                        self.count("propertiesSet", props.len());
                        self.bind(change, &id)?;
                        return Ok(Some((BindingKind::Link, id, WriteAction::Matched)));
                    }
                }
                let mut props = if merge {
                    key
                } else {
                    properties(change, "properties")?
                };
                if merge {
                    props.extend(properties(change, "onCreate")?);
                }
                let id = self.fresh_id();
                let mut row = property_row(&self.links, &props)?;
                for (name, value) in [
                    ("id", id.as_str()),
                    ("source", source.as_str()),
                    ("target", target.as_str()),
                    ("kind", kind),
                ] {
                    row.insert(name.into(), Series::new(name.into(), [value]));
                }
                // Readers prefer FQ metadata when present; keep it synchronized.
                if self.links.column_names().iter().any(|name| name == "_type") {
                    row.insert("_type".into(), Series::new("_type".into(), [kind]));
                }
                add_graph_metadata(&self.links, &mut row);
                append(&mut self.links, row)?;
                self.count("relationshipsCreated", 1);
                self.count("propertiesSet", props.len());
                self.bind(change, &id)?;
                Ok(Some((BindingKind::Link, id, WriteAction::Created)))
            }
            "setProperties" | "replaceProperties" => {
                let link = change.get("type").is_some() && change.get("label").is_none();
                let id = self.target(change, link)?;
                let props = properties(change, "properties")?;
                let replace = text(change, "op")? == "replaceProperties";
                set_properties(
                    if link {
                        &mut self.links
                    } else {
                        &mut self.nodes
                    },
                    &id,
                    &props,
                    replace,
                    link,
                )?;
                self.count("propertiesSet", props.len());
                let kind = if link {
                    BindingKind::Link
                } else {
                    BindingKind::Node
                };
                Ok(Some((kind, id, WriteAction::Updated)))
            }
            "addLabels" | "removeLabels" => {
                let id = self.target(change, false)?;
                let requested = labels(change)?;
                let mut current = row_labels(&self.nodes, &id)?;
                let add = text(change, "op")? == "addLabels";
                let mut count = 0;
                for label in requested {
                    if add && !current.contains(&label) {
                        current.push(label);
                        count += 1;
                    } else if !add {
                        if let Some(position) = current.iter().position(|value| value == &label) {
                            current.remove(position);
                            count += 1;
                        }
                    }
                }
                let name = prepare_labels(&mut self.nodes, current.len() > 1)?;
                let value = label_series(&name, &current, self.nodes.get_column(&name)?.dtype())?;
                replace_column_value(&mut self.nodes, &id, &name, value)?;
                self.count(if add { "labelsAdded" } else { "labelsRemoved" }, count);
                Ok(Some((BindingKind::Node, id, WriteAction::Updated)))
            }
            "deleteNode" | "deleteRelationship" => {
                let link = text(change, "op")? == "deleteRelationship";
                let raw = required(change, "target")?;
                let resolved = if raw.is_string() {
                    self.resolve(raw)?
                } else {
                    canonical_key(raw)
                };
                if self.deleted.contains(&(link, resolved.clone())) {
                    return Ok(None);
                }
                let id = self.target(change, link)?;
                if link {
                    self.links = self.links.filter(col("id").neq(lit(id.clone())))?;
                    self.count("relationshipsDeleted", 1);
                } else {
                    let incident = col("source")
                        .eq(lit(id.clone()))
                        .or(col("target").eq(lit(id.clone())));
                    let remaining = self.links.filter(incident.not())?;
                    let count = self.links.row_count() - remaining.row_count();
                    let detach = match change.get("detach") {
                        None => false,
                        Some(Value::Bool(value)) => *value,
                        _ => return Err(request("detach must be boolean")),
                    };
                    if count > 0 && !detach {
                        return Err(request(format!(
                            "node {id} still has links; detach is required"
                        )));
                    }
                    self.links = remaining;
                    self.nodes = self.nodes.filter(col("id").neq(lit(id.clone())))?;
                    self.count("relationshipsDeleted", count);
                    self.count("nodesDeleted", 1);
                }
                self.deleted.insert((link, resolved));
                Ok(None)
            }
            operation => Err(SourceError::Unsupported(format!(
                "graph write operation {operation}"
            ))),
        }
    }

    fn fresh_id(&self) -> String {
        loop {
            let id = uuid::Uuid::new_v4().to_string();
            if row_index(&self.nodes, &id).is_none() && row_index(&self.links, &id).is_none() {
                return id;
            }
        }
    }

    fn target(&self, change: &Value, link: bool) -> SourceResult<String> {
        let target = required(change, "target")?;
        let id = if link && target.is_object() {
            let source = self.resolve(required(target, "left_id")?)?;
            let target = self.resolve(required(target, "right_id")?)?;
            find(
                self.links.lazy().filter(
                    col("source")
                        .eq(lit(source))
                        .and(col("target").eq(lit(target))),
                ),
                &Map::new(),
            )?
            .ok_or_else(|| request("link endpoints do not identify an existing link"))?
        } else {
            self.resolve(target)?
        };
        require_id(if link { &self.links } else { &self.nodes }, &id)?;
        Ok(id)
    }
}

fn request(message: impl Into<String>) -> SourceError {
    SourceError::Request(message.into())
}
fn required<'a>(value: &'a Value, name: &str) -> SourceResult<&'a Value> {
    value
        .get(name)
        .ok_or_else(|| request(format!("write operation requires {name}")))
}
fn text<'a>(value: &'a Value, name: &str) -> SourceResult<&'a str> {
    required(value, name)?
        .as_str()
        .ok_or_else(|| request(format!("{name} must be a string")))
}
fn properties(value: &Value, name: &str) -> SourceResult<Map<String, Value>> {
    match value.get(name) {
        None | Some(Value::Null) => Ok(Map::new()),
        Some(Value::Object(map)) => {
            for key in map.keys() {
                check_property(key)?;
            }
            Ok(map.clone())
        }
        _ => Err(request(format!("{name} must be a property map"))),
    }
}
fn labels(value: &Value) -> SourceResult<Vec<String>> {
    match value.get("labels") {
        None | Some(Value::Null) => Ok(value
            .get("label")
            .and_then(Value::as_str)
            .map(|value| vec![value.to_owned()])
            .unwrap_or_default()),
        Some(Value::Array(labels)) => {
            let mut result = Vec::new();
            for label in labels {
                let label = label
                    .as_str()
                    .ok_or_else(|| request("labels must contain strings"))?
                    .to_owned();
                if !result.contains(&label) {
                    result.push(label);
                }
            }
            Ok(result)
        }
        _ => Err(request("labels must be an array")),
    }
}
fn metadata(name: &str, link: bool) -> bool {
    name == "id"
        || name.starts_with('_')
        || if link {
            ["source", "target", "kind"].contains(&name)
        } else {
            ["label", "labels"].contains(&name)
        }
}
fn check_property(name: &str) -> SourceResult<()> {
    if name.is_empty() || metadata(name, false) || metadata(name, true) {
        return Err(SourceError::Unsupported(format!(
            "reserved property name {name:?} in flat graph Frames"
        )));
    }
    Ok(())
}

fn row_index(frame: &GDSDataFrame, id: &str) -> Option<usize> {
    frame
        .get_column("id")
        .ok()?
        .str()
        .ok()?
        .into_iter()
        .position(|value| value == Some(id))
}
fn require_id(frame: &GDSDataFrame, id: &str) -> SourceResult<usize> {
    row_index(frame, id).ok_or_else(|| request(format!("unknown graph entity {id}")))
}

fn scalar(name: &str, value: &Value, dtype: Option<&DataType>) -> SourceResult<Series> {
    let series = match value {
        Value::Null => Series::full_null(name.into(), 1, dtype.unwrap_or(&DataType::Null)),
        Value::String(value) => Series::new(name.into(), [value.as_str()]),
        Value::Bool(value) => Series::new(name.into(), [*value]),
        Value::Number(value) if value.as_i64().is_some() => Series::new(name.into(), [value.as_i64().unwrap()]),
        Value::Number(value) if value.as_u64().is_some() => Series::new(name.into(), [value.as_u64().unwrap()]),
        Value::Number(value) => Series::new(name.into(), [value.as_f64().ok_or_else(|| request("unsupported number"))?]),
        _ => return Err(SourceError::Unsupported("flat graph property writes currently support scalar strings, numbers, booleans and null".into())),
    };
    match dtype {
        Some(dtype) if *dtype != DataType::Null && series.dtype() != dtype => {
            if !series.dtype().is_numeric() || !dtype.is_numeric() {
                return Err(request(format!(
                    "property {name} has type {dtype:?}, not {:?}",
                    series.dtype()
                )));
            }
            if dtype.is_integer() && value.as_f64().is_some_and(|number| number.fract() != 0.0) {
                return Err(request(format!(
                    "property {name} cannot truncate a fractional number"
                )));
            }
            Ok(series.strict_cast(dtype)?)
        }
        _ => Ok(series),
    }
}

fn property_row(
    frame: &GDSDataFrame,
    props: &Map<String, Value>,
) -> SourceResult<BTreeMap<String, Series>> {
    props
        .iter()
        .filter(|(_, value)| !value.is_null())
        .map(|(name, value)| {
            let column = frame.get_column(name).ok();
            Ok((
                name.clone(),
                scalar(name, value, column.as_ref().map(|s| s.dtype()))?,
            ))
        })
        .collect()
}

fn append(frame: &mut GDSDataFrame, row: BTreeMap<String, Series>) -> SourceResult<()> {
    let mut data = frame.dataframe().clone();
    for (name, value) in &row {
        match data.column(name) {
            Ok(column) if column.dtype() == &DataType::Null && value.dtype() != &DataType::Null => {
                data.with_column(column.cast(value.dtype())?)?;
            }
            Err(_) => {
                data.with_column(
                    Series::full_null(name.clone().into(), data.height(), value.dtype()).into(),
                )?;
            }
            _ => {}
        }
    }
    let columns = data
        .columns()
        .iter()
        .map(|column| {
            row.get(column.name().as_str())
                .cloned()
                .unwrap_or_else(|| Series::full_null(column.name().clone(), 1, column.dtype()))
                .into()
        })
        .collect();
    let row = DataFrame::new(1, columns)?;
    *frame = GDSDataFrame::new(data.vstack(&row)?);
    Ok(())
}

fn replace_column_value(
    frame: &mut GDSDataFrame,
    id: &str,
    name: &str,
    value: Series,
) -> SourceResult<()> {
    if frame.get_column(name).is_err() {
        let mut data = frame.dataframe().clone();
        data.with_column(Series::full_null(name.into(), data.height(), value.dtype()).into())?;
        *frame = GDSDataFrame::new(data);
    } else if frame.get_column(name)?.dtype() == &DataType::Null && value.dtype() != &DataType::Null
    {
        *frame = frame.with_columns_exprs(&[col(name).cast(value.dtype().clone())])?;
    }
    let expression = when(col("id").eq(lit(id.to_owned())))
        .then(lit(value))
        .otherwise(col(name))
        .alias(name);
    *frame = frame.with_columns_exprs(&[expression])?;
    Ok(())
}

fn set_properties(
    frame: &mut GDSDataFrame,
    id: &str,
    props: &Map<String, Value>,
    replace: bool,
    link: bool,
) -> SourceResult<()> {
    require_id(frame, id)?;
    if replace {
        for name in frame.column_names() {
            if !metadata(&name, link) {
                let dtype = frame.get_column(&name)?.dtype().clone();
                replace_column_value(
                    frame,
                    id,
                    &name,
                    Series::full_null(name.clone().into(), 1, &dtype),
                )?;
            }
        }
    }
    for (name, value) in props {
        let existing = frame.get_column(name).ok();
        if value.is_null() && existing.is_none() {
            continue;
        }
        let value = scalar(name, value, existing.as_ref().map(|s| s.dtype()))?;
        replace_column_value(frame, id, name, value)?;
    }
    Ok(())
}

fn label_column(frame: &GDSDataFrame) -> Option<&'static str> {
    ["_labels", "_label", "labels", "label"]
        .into_iter()
        .find(|name| frame.get_column(name).is_ok())
}
fn unpack_labels(value: AnyValue<'_>) -> SourceResult<Vec<String>> {
    match value {
        AnyValue::Null => Ok(Vec::new()),
        AnyValue::String(value) => Ok(vec![value.into()]),
        AnyValue::StringOwned(value) => Ok(vec![value.to_string()]),
        AnyValue::List(value) => value
            .str()?
            .into_iter()
            .map(|value| {
                value
                    .map(str::to_owned)
                    .ok_or_else(|| request("null node label"))
            })
            .collect(),
        _ => Err(request("node labels must be strings or string lists")),
    }
}
fn row_labels(frame: &GDSDataFrame, id: &str) -> SourceResult<Vec<String>> {
    let row = require_id(frame, id)?;
    match label_column(frame) {
        Some(name) => unpack_labels(frame.get_column(name)?.get(row)?),
        None => Ok(Vec::new()),
    }
}
fn prepare_labels(frame: &mut GDSDataFrame, multiple: bool) -> SourceResult<String> {
    let name = label_column(frame).unwrap_or("labels");
    let column = frame.get_column(name).ok();
    if column
        .as_ref()
        .is_none_or(|value| value.dtype() == &DataType::Null)
        || multiple && !matches!(column.as_ref().unwrap().dtype(), DataType::List(_))
    {
        let values = (0..frame.row_count())
            .map(|row| {
                let labels = match &column {
                    Some(column) => unpack_labels(column.get(row)?)?,
                    None => Vec::new(),
                };
                Ok(Series::new("".into(), labels))
            })
            .collect::<SourceResult<Vec<_>>>()?;
        let series = if values.is_empty() {
            Series::new_empty(name.into(), &DataType::List(Box::new(DataType::String)))
        } else {
            Series::new(name.into(), values)
        };
        let mut data = frame.dataframe().clone();
        data.with_column(series.into())?;
        *frame = GDSDataFrame::new(data);
    }
    Ok(name.into())
}
fn label_series(name: &str, labels: &[String], dtype: &DataType) -> SourceResult<Series> {
    match dtype {
        DataType::List(inner) if **inner == DataType::String => Ok(Series::new(
            name.into(),
            vec![Series::new("".into(), labels)],
        )),
        DataType::String if labels.len() <= 1 => Ok(Series::new(
            name.into(),
            [labels.first().map(String::as_str)],
        )),
        _ => Err(request("unsupported label column type")),
    }
}

fn filter_label(
    frame: GDSLazyFrame,
    source: &GDSDataFrame,
    label: &str,
) -> SourceResult<GDSLazyFrame> {
    let Some(name) = label_column(source) else {
        return Ok(frame.filter(lit(false)));
    };
    let predicate = match source.get_column(name)?.dtype() {
        DataType::List(_) => col(name).list().contains(lit(label.to_owned()), true),
        DataType::String => col(name).eq(lit(label.to_owned())),
        _ => return Err(request("unsupported label column type")),
    };
    Ok(frame.filter(predicate))
}
fn find(mut frame: GDSLazyFrame, key: &Map<String, Value>) -> SourceResult<Option<String>> {
    for (name, value) in key {
        if value.is_null() {
            return Err(request("merge keys must be non-null scalar values"));
        }
        let expression = lit(scalar(name, value, None)?);
        let predicate: GDSExpr = property_equality(&mut frame, name, &expression)?;
        frame = frame.filter(predicate);
    }
    let found = frame.select_exprs(vec![col("id")]).slice(0, 1).collect()?;
    if found.height() == 0 {
        return Ok(None);
    }
    Ok(found.column("id")?.str()?.get(0).map(str::to_owned))
}
fn add_graph_metadata(frame: &GDSDataFrame, row: &mut BTreeMap<String, Series>) {
    if frame.get_column("_graph").is_ok() {
        row.insert("_graph".into(), Series::new("_graph".into(), ["default"]));
    }
}

#[cfg(test)]
mod tests;
