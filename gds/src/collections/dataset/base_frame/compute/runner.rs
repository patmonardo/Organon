//! The initial native slice of FQ compute/runner.ts: an existing AST, arguments,
//! cancellation and results. No external parser or second pipeline is added.
//! Adapted in part from Microsoft FlowQuery; MIT notice: ../../node/FLOWQUERY-LICENSE.

use super::super::BaseFrame;
use super::super::{
    bindings::{BindingFrames, BindingValue, Bindings},
    gql_match::{LoadFrames, MatchError},
    kg::KnowledgeGraph,
    source_context::{SourceContext, SourceStats},
    source_provider::*,
    statement::Statement,
    write_set::{
        FrameTransaction, PropertyOrigin, TargetHistory, WriteAction, WriteChange, WriteResult,
        WriteSet, WriteTargets,
    },
};
use super::{provenance::Capture, Provenance, RunnerMetadata, WriteProvenance};
use crate::collections::dataframe::{GDSDataFrame, GDSPlan};
use crate::collections::dataset::node::component::Node;
use crate::collections::dataset::{link::component::Link, path::component::Path};

use super::super::gql_expression::ExpressionInputs;
use super::metadata::Dependencies;
use crate::collections::dataframe::{lit, pl::NULL, GDSExpr};
use serde_json::Value;
use std::{borrow::Cow, collections::BTreeMap};

fn scalar_literal(name: &str, value: &Value) -> SourceResult<GDSExpr> {
    match value {
        Value::Null => Ok(lit(NULL)),
        Value::Bool(v) => Ok(lit(*v)),
        Value::String(v) => Ok(lit(v.clone())),
        Value::Number(v) => {
            if let Some(n) = v.as_i64() {
                return Ok(lit(n));
            }
            if let Some(n) = v.as_u64() {
                return Ok(lit(n));
            }
            v.as_f64()
                .map(lit)
                .ok_or_else(|| SourceError::Request(format!("Invalid number for binding '{name}'")))
        }
        _ => Err(SourceError::Unsupported(format!(
            "Binding '{name}' requires a scalar value"
        ))),
    }
}

/// FlowQuery permits binding operations before a program's final retrieval.
/// Query-valued LET keeps the original Statement for subsequent timed refresh.
#[derive(Clone)]
pub enum BindingOperation {
    /// An ordered Frame change, executable only through Runner::run_on.
    Write(WriteChange),
    WriteEach {
        name: String,
        template: WriteChange,
    },
    Let {
        name: String,
        query: Box<Statement>,
        refresh_every_ms: Option<u64>,
    },
    Json {
        name: String,
        value: Value,
    },
    Scalar {
        name: String,
        value: Value,
    },
    Refresh(String),
    Drop(String),
}

impl BindingOperation {
    /// Stage one change per record in binding order. A singleton
    /// `{"$column":"form"}` reads a scalar column. Keep `op` literal and
    /// supply a distinct `ref` per row for creates and merges.
    pub fn write_each(name: impl Into<String>, template: WriteChange) -> Self {
        Self::WriteEach {
            name: name.into(),
            template,
        }
    }

    /// Store an in-memory value for LOAD without parsing text or fetching URLs.
    pub fn json(name: impl Into<String>, value: Value) -> Self {
        Self::Json {
            name: name.into(),
            value,
        }
    }
    /// Assign a JSON scalar before the next statement. Collections require LOAD.
    pub fn scalar(name: impl Into<String>, value: impl Into<Value>) -> Self {
        Self::Scalar {
            name: name.into(),
            value: value.into(),
        }
    }
    pub fn bind(name: impl Into<String>, query: Statement) -> Self {
        Self::Let {
            name: name.into(),
            query: Box::new(query),
            refresh_every_ms: None,
        }
    }
    pub fn refreshable(name: impl Into<String>, query: Statement, every_ms: u64) -> Self {
        Self::Let {
            name: name.into(),
            query: Box::new(query),
            refresh_every_ms: Some(every_ms),
        }
    }
}

struct Lowered {
    link: Link,
    capture: Option<Capture>,
}

impl Lowered {
    fn public_link(&self) -> Link {
        match &self.capture {
            None => self.link.clone(),
            Some(capture) => {
                let hidden = capture
                    .hidden
                    .iter()
                    .map(String::as_str)
                    .collect::<Vec<_>>();
                Link::new(self.link.lazyframe().clone().drop(&hidden, true))
            }
        }
    }
    fn collect(self) -> SourceResult<(GDSDataFrame, Provenance)> {
        let records = Path::from_link(&self.link).collect()?.into_dataframe();
        match self.capture {
            None => Ok((records, Vec::new())),
            Some(capture) => capture.split(records),
        }
    }
}

/// One committed operation targeting a local Node or Link in a final result.
pub struct WriteTrace<'a> {
    pub index: usize,
    pub id: &'a str,
    pub action: WriteAction,
    pub change: &'a WriteChange,
    pub origin: &'a WriteProvenance,
}

/// The last operation assigning or clearing one property of a final witness.
pub struct PropertyWriteTrace<'a> {
    pub write: WriteTrace<'a>,
    /// JSON pointer in the change. Omitted properties cleared by replacement
    /// have no authored field.
    pub pointer: Option<String>,
    pub cleared: bool,
}

impl<'a> PropertyWriteTrace<'a> {
    pub(super) fn new(write: WriteTrace<'a>, origin: &PropertyOrigin, property: &str) -> Self {
        Self {
            write,
            pointer: origin.section.map(|section| {
                let key = property.replace('~', "~0").replace('/', "~1");
                format!("/{section}/{key}")
            }),
            cleared: origin.cleared,
        }
    }

    /// Follow a row-driven assignment into its producing LET projection.
    pub fn trace_source(&self) -> SourceResult<Option<super::CellTrace<'a>>> {
        match (&self.write.origin.input, &self.pointer) {
            (Some(input), Some(pointer)) => input.trace_field(pointer),
            _ => Ok(None),
        }
    }
}

/// One property occurrence in a RETURN cell, retaining reducer input order.
pub struct CellWriteTrace<'a> {
    pub input: super::CellBindingTrace<'a>,
    /// Absent for inherited values, LOAD records and provider identities.
    pub writer: Option<PropertyWriteTrace<'a>>,
}

pub struct Runner {
    capture: bool,
    provenance: Provenance,
    operations: Vec<(BindingOperation, Dependencies)>,
    final_dependencies: Dependencies,
    statement: Statement,
    metadata: RunnerMetadata,
    args: Option<SourceArguments>,
    signal: CancellationToken,
    stats: SourceStats,
    write_result: Option<WriteResult>,
    write_provenance: Vec<WriteProvenance>,
    write_targets: WriteTargets,
    plan: Option<GDSPlan>,
    base: Option<BaseFrame>,
}
impl Runner {
    /// Rust requires a statement; FQ's string-or-AST constructor can reject
    /// missing input at runtime. Text parsing remains GraphFrame's concern.
    pub fn new(statement: Statement, args: Option<SourceArguments>) -> Self {
        Self::program([], statement, args)
    }
    /// Execute binding operations in order, then return the final query's BaseFrame.
    /// Use run_with_bindings to retain registry changes across runs.
    pub fn program(
        operations: impl IntoIterator<Item = BindingOperation>,
        statement: Statement,
        args: Option<SourceArguments>,
    ) -> Self {
        let mut metadata = RunnerMetadata::default();
        let operations = operations
            .into_iter()
            .map(|op| {
                let dependencies = match &op {
                    BindingOperation::Let { query, .. } => metadata.inspect(query.ast()),
                    BindingOperation::WriteEach { name, .. } => {
                        metadata.binding_names.insert(name.clone());
                        Dependencies::default()
                    }
                    BindingOperation::Write(_)
                    | BindingOperation::Json { .. }
                    | BindingOperation::Scalar { .. }
                    | BindingOperation::Refresh(_)
                    | BindingOperation::Drop(_) => Dependencies::default(),
                };
                (op, dependencies)
            })
            .collect();
        let final_dependencies = metadata.inspect(statement.ast());
        Self {
            capture: false,
            provenance: Vec::new(),
            operations,
            final_dependencies,
            metadata,
            statement,
            args,
            signal: CancellationToken::default(),
            stats: SourceStats::default(),
            write_result: None,
            write_provenance: Vec::new(),
            write_targets: WriteTargets::new(),
            plan: None,
            base: None,
        }
    }
    /// Capture the records contributing to each result in the same execution.
    pub fn with_provenance(mut self) -> Self {
        if !self.capture {
            self.capture = true;
            self.write_result = None;
            self.write_provenance.clear();
            self.write_targets.clear();
            self.base = None;
            self.plan = None;
        }
        self
    }
    pub fn provenance(&self) -> &Provenance {
        &self.provenance
    }
    pub fn with_signal(mut self, signal: CancellationToken) -> Self {
        self.signal = signal;
        self
    }
    /// The final retrieval, whose projection determines the result schema.
    pub fn statement(&self) -> &Statement {
        &self.statement
    }
    /// Structural metadata remains available across argument changes and failed runs.
    pub fn metadata(&self) -> &RunnerMetadata {
        &self.metadata
    }
    pub fn args(&self) -> Option<&SourceArguments> {
        self.args.as_ref()
    }
    pub fn set_args(&mut self, args: Option<SourceArguments>) {
        self.args = args;
        self.write_result = None;
        self.write_provenance.clear();
        self.write_targets.clear();
        self.plan = None;
        self.base = None;
        self.provenance.clear();
    }
    pub fn signal(&self) -> CancellationToken {
        self.signal.clone()
    }
    pub fn cancel(&self) {
        self.signal.cancel();
    }
    /// Provider counters for the last top-level attempt, including nested reads.
    pub fn source_stats(&self) -> SourceStats {
        self.stats
    }
    pub fn plan(&self) -> Option<&GDSPlan> {
        self.plan.as_ref()
    }
    pub fn results(&self) -> Option<&GDSDataFrame> {
        self.base.as_ref().map(BaseFrame::dataframe)
    }
    /// The executed Node, deferred Link and replayable Path travel together.
    pub fn base(&self) -> Option<&BaseFrame> {
        self.base.as_ref()
    }
    pub fn into_base(self) -> SourceResult<BaseFrame> {
        self.base
            .ok_or_else(|| SourceError::Request("statement has not completed successfully".into()))
    }
    pub fn run(&mut self) -> SourceResult<()> {
        self.run_with_bindings(&mut Bindings::default())
    }
    /// FQ refreshes referenced LET values before running a statement. The
    /// registry is explicit here rather than a process-global singleton.
    pub fn run_with_bindings(&mut self, bindings: &mut Bindings) -> SourceResult<()> {
        let (base, provenance) = self.collect_program(bindings, None)?;
        self.provenance = provenance;
        self.base = Some(base);
        Ok(())
    }

    /// Apply ordered changes to a private Frame transaction, committing
    /// only after collection, provenance capture and context cleanup.
    pub fn run_on(&mut self, graph: &mut KnowledgeGraph) -> SourceResult<()> {
        self.run_on_with_bindings(graph, &mut Bindings::default())
    }

    pub fn run_on_with_bindings(
        &mut self,
        graph: &mut KnowledgeGraph,
        bindings: &mut Bindings,
    ) -> SourceResult<()> {
        let mut writes = WriteSet::default();
        let mut tx = writes
            .begin_on(graph)?
            .for_runner(self.signal.clone(), self.capture);
        let mut staged = bindings.clone();
        let result = self
            .collect_program(&mut staged, Some(&mut tx))
            .and_then(|output| Ok((output, tx.commit_with_targets()?)));
        let ((base, provenance), (outcome, targets)) = match result {
            Ok(value) => value,
            Err(error) => {
                self.write_provenance.clear();
                self.write_targets.clear();
                // Never expose a replay plan for a discarded graph.
                self.plan = None;
                return Err(error);
            }
        };
        *bindings = staged;
        self.write_targets = targets;
        self.write_result = (!outcome.changes.is_empty()).then_some(outcome);
        self.provenance = provenance;
        self.base = Some(base);
        Ok(())
    }

    /// Committed Frame changes from the last successful writing run.
    pub fn write_result(&self) -> Option<&WriteResult> {
        self.write_result.as_ref()
    }

    /// With capture enabled, one origin per committed change in WriteResult order.
    pub fn write_provenance(&self) -> &[WriteProvenance] {
        &self.write_provenance
    }

    /// Follow a final MATCH alias to its local writes in change order.
    /// Repeated witnesses of the same change in a group count once.
    /// Explicit providers, LOAD records and untouched elements have no local writes.
    pub fn trace_writes(&self, row: usize, alias: &str) -> SourceResult<Vec<WriteTrace<'_>>> {
        let mut traces = BTreeMap::new();
        for (id, history) in self.histories(row, alias)? {
            for &(index, action) in &history.writes {
                traces
                    .entry(index)
                    .or_insert_with(|| self.write_trace(id, index, action));
            }
        }
        Ok(traces.into_values().collect())
    }

    /// Return the last writer per contributing local element, in change order.
    /// Properties inherited from before the run have no entry.
    pub fn trace_property_writes(
        &self,
        row: usize,
        alias: &str,
        property: &str,
    ) -> SourceResult<Vec<PropertyWriteTrace<'_>>> {
        let mut traces = BTreeMap::new();
        for (id, history) in self.histories(row, alias)? {
            if let Some(trace) = self.property_writer(id, history, property) {
                traces.entry(trace.write.index).or_insert(trace);
            }
        }
        Ok(traces.into_values().collect())
    }

    /// Trace one projected cell to its property occurrences and local last writers.
    /// Captured CASE paths select tested predicates and the chosen arm. Otherwise
    /// the references are structural, as in trace_row.
    pub fn trace_cell_writes(
        &self,
        row: usize,
        column: &str,
    ) -> SourceResult<Vec<CellWriteTrace<'_>>> {
        if !self.capture {
            return Err(SourceError::Request(
                "write tracing requires with_provenance".into(),
            ));
        }
        let runtime = self
            .provenance
            .get(row)
            .ok_or_else(|| SourceError::Request(format!("trace row {row} out of bounds")))?;
        runtime.cell_writers(column, |binding, property| {
            self.history(binding)
                .and_then(|(id, history)| self.property_writer(id, history, property))
        })
    }

    fn property_writer<'a>(
        &'a self,
        id: &'a str,
        history: &TargetHistory,
        property: &str,
    ) -> Option<PropertyWriteTrace<'a>> {
        let origin = history.properties.get(property)?;
        Some(PropertyWriteTrace::new(
            self.write_trace(id, origin.index, origin.action),
            origin,
            property,
        ))
    }

    fn write_trace<'a>(&'a self, id: &'a str, index: usize, action: WriteAction) -> WriteTrace<'a> {
        WriteTrace {
            index,
            id,
            action,
            change: &self
                .write_result
                .as_ref()
                .expect("committed write history")
                .changes[index],
            origin: &self.write_provenance[index],
        }
    }

    fn histories<'a>(
        &'a self,
        row: usize,
        alias: &str,
    ) -> SourceResult<Vec<(&'a str, &'a TargetHistory)>> {
        if !self.capture {
            return Err(SourceError::Request(
                "write tracing requires with_provenance".into(),
            ));
        }
        let witnesses = self
            .provenance
            .get(row)
            .ok_or_else(|| SourceError::Request(format!("trace row {row} out of bounds")))?;
        Ok(witnesses
            .nodes
            .iter()
            .chain(&witnesses.links)
            .filter(|binding| binding.alias.as_deref() == Some(alias))
            .filter_map(|binding| self.history(binding))
            .collect())
    }

    fn history<'a>(
        &'a self,
        binding: &'a super::RuntimeBinding,
    ) -> Option<(&'a str, &'a TargetHistory)> {
        if !self.statement.reads_local(binding.kind) {
            return None;
        }
        let id = binding.id.as_deref()?;
        Some((id, self.write_targets.get(&binding.kind)?.get(id)?))
    }

    fn collect_program(
        &mut self,
        bindings: &mut Bindings,
        tx: Option<&mut FrameTransaction<'_>>,
    ) -> SourceResult<(BaseFrame, Provenance)> {
        self.run_scoped(bindings, false, tx, |lowered, link, path, _| {
            let (records, provenance) = lowered.collect()?;
            Ok((
                BaseFrame::from_components(Node::new(records), link, path),
                provenance,
            ))
        })
    }

    /// Deliver each final RETURN row as a typed one-row table. The sink is
    /// borrowed for this run only. The Runner keeps the plan but no result rows.
    pub fn run_with_row_sink(
        &mut self,
        sink: impl FnMut(&GDSDataFrame) -> SourceResult<()>,
    ) -> SourceResult<usize> {
        self.run_with_bindings_and_row_sink(&mut Bindings::default(), sink)
    }

    /// LET queries still collect records. Only the final projection feeds the sink.
    pub fn run_with_bindings_and_row_sink(
        &mut self,
        bindings: &mut Bindings,
        mut sink: impl FnMut(&GDSDataFrame) -> SourceResult<()>,
    ) -> SourceResult<usize> {
        self.run_scoped(bindings, true, None, |_, _, path, signal| {
            let mut count = 0;
            path.plan()
                .lazy()
                .try_for_each_batch(true, None, |batch| -> SourceResult<()> {
                    let batch = GDSDataFrame::new(batch);
                    for offset in 0..batch.row_count() {
                        signal.check()?;
                        sink(&batch.slice(offset as i64, 1))?;
                        count += 1;
                        signal.check()?;
                    }
                    Ok(())
                })?;
            Ok(count)
        })
    }

    fn run_scoped<T>(
        &mut self,
        bindings: &mut Bindings,
        streaming: bool,
        tx: Option<&mut FrameTransaction<'_>>,
        finish: impl FnOnce(Lowered, Link, Path, &CancellationToken) -> SourceResult<T>,
    ) -> SourceResult<T> {
        self.base = None;
        self.provenance.clear();
        self.plan = None;
        self.write_result = None;
        self.write_provenance.clear();
        self.write_targets.clear();
        self.stats = SourceStats::default();
        if tx.is_none()
            && self.operations.iter().any(|(op, _)| {
                matches!(
                    op,
                    BindingOperation::Write(_) | BindingOperation::WriteEach { .. }
                )
            })
        {
            return Err(SourceError::Request(
                "write programs require Runner::run_on".into(),
            ));
        }
        let mut scope = SourceContext::for_run(&self.signal).with_bindings(bindings);
        let context = &mut scope.context;
        context.capture = self.capture;
        if streaming && self.capture {
            return Err(SourceError::Unsupported(
                "runtime provenance requires collected results".into(),
            ));
        }
        let result = self.run_program(context, tx).and_then(|lowered| {
            let link = lowered.public_link();
            let path = Path::from_link(&link);
            self.plan = Some(path.plan().clone());
            let signal = context.signal();
            signal.check()?;
            let output = finish(lowered, link, path, &signal)?;
            signal.check()?;
            Ok(output)
        });
        self.stats = context.stats();
        // Always close. An execution failure takes precedence over cleanup failure.
        let closed = context.close();
        let output = result?;
        closed?;
        self.signal.check()?;
        Ok(output)
    }

    /// A nested statement borrows the outer snapshots, counters and cancellation.
    pub(in crate::collections::dataset::base_frame) fn run_nested(
        statement: &Statement,
        args: Option<&SourceArguments>,
        context: &mut SourceContext,
    ) -> SourceResult<(GDSDataFrame, Provenance)> {
        let dependencies = RunnerMetadata::default().inspect(statement.ast());
        Self::collect_records(statement, &dependencies, args, context)
    }

    fn collect_records(
        statement: &Statement,
        dependencies: &Dependencies,
        args: Option<&SourceArguments>,
        context: &mut SourceContext,
    ) -> SourceResult<(GDSDataFrame, Provenance)> {
        let records = Self::lower(statement, dependencies, args, context)?.collect()?;
        context.signal().check()?;
        Ok(records)
    }

    fn run_program(
        &mut self,
        context: &mut SourceContext,
        mut tx: Option<&mut FrameTransaction<'_>>,
    ) -> SourceResult<Lowered> {
        fn scheduled<'a>(
            query: &'a Statement,
            tx: Option<&mut FrameTransaction<'_>>,
        ) -> SourceResult<Cow<'a, Statement>> {
            match tx {
                Some(tx) => Ok(Cow::Owned(query.on_graph(tx.snapshot()?.sources()))),
                None => Ok(Cow::Borrowed(query)),
            }
        }
        for (operation, (op, dependencies)) in self.operations.iter().enumerate() {
            context.signal().check()?;
            match op {
                BindingOperation::WriteEach { name, template } => {
                    super::write_rows::stage(
                        context,
                        tx.as_deref_mut().expect("write program preflight"),
                        name,
                        template,
                        operation,
                        &mut self.write_provenance,
                    )?;
                }
                BindingOperation::Write(change) => {
                    tx.as_deref_mut()
                        .expect("write program preflight")
                        .add_program_change(change.clone())?;
                    if context.capture {
                        self.write_provenance.push(WriteProvenance {
                            operation,
                            input: None,
                        });
                    }
                }
                BindingOperation::Let {
                    name,
                    query,
                    refresh_every_ms,
                } => {
                    let mut query = scheduled(query, tx.as_deref_mut())?;
                    if let (Cow::Owned(query), Some(tx)) = (&mut query, tx.as_deref()) {
                        query.write_snapshot =
                            super::WriteSnapshot::capture(query, tx, &self.write_provenance);
                    }
                    let (records, provenance) = context.capture_binding(|context| {
                        Self::collect_records(&query, dependencies, self.args.as_ref(), context)
                    })?;
                    if let Some(ms) = refresh_every_ms {
                        context.bindings.register_refreshable(
                            name,
                            records,
                            query.into_owned(),
                            *ms,
                        )?;
                    } else {
                        context.bindings.set(name, records)?;
                    }
                    context.bindings.set_provenance(name, provenance);
                }
                BindingOperation::Json { name, value } => {
                    context.bindings.set(name, value.clone())?
                }
                BindingOperation::Scalar { name, value } => {
                    let _ = scalar_literal(name, value)?;
                    context.bindings.set(name, value.clone())?;
                }
                BindingOperation::Refresh(name) => context.bindings.invalidate(name),
                BindingOperation::Drop(name) => {
                    context.bindings.delete(name);
                }
            }
        }
        let statement = scheduled(&self.statement, tx)?;
        Self::lower(
            &statement,
            &self.final_dependencies,
            self.args.as_ref(),
            context,
        )
    }

    fn lower(
        statement: &Statement,
        dependencies: &Dependencies,
        args: Option<&SourceArguments>,
        context: &mut SourceContext,
    ) -> SourceResult<Lowered> {
        let signal = context.signal();
        signal.check()?;
        let mut records = BindingFrames::new();
        let mut capture = context.capture.then(Capture::default);
        for name in &dependencies.records {
            context.materialize_binding(name)?;
            if let Some(capture) = &mut capture {
                if let Some(entry) = context.bindings.get_entry(name) {
                    capture.loaded = entry.provenance.clone();
                }
            }
            let value = context
                .bindings
                .get(name)
                .ok_or_else(|| SourceError::Request(format!("Binding '{name}' is not defined")))?;
            let frame = match value {
                BindingValue::Records(frame) => frame.clone(),
                BindingValue::Json(value) => {
                    super::json_load::records(name, value, &dependencies.record_fields, &signal)?
                }
            };
            records.insert(name.clone(), frame);
        }
        let mut scalars = BTreeMap::new();
        for name in &dependencies.scalars {
            let value = context
                .bindings
                .get(name)
                .ok_or_else(|| SourceError::Request(format!("Binding '{name}' is not defined")))?;
            let value = value.json().ok_or_else(|| {
                SourceError::Unsupported(format!("Binding '{name}' contains records; use LOAD"))
            })?;
            scalars.insert(name.clone(), scalar_literal(name, value)?);
        }
        signal.check()?;
        let inputs = ExpressionInputs {
            args,
            scalars: Some(&scalars),
        };
        let file = if let Some((uri, format)) = &dependencies.file {
            let uri = super::file_load::resolve(uri, inputs)?;
            let frame =
                super::file_load::read(&uri, *format, &dependencies.record_fields, &signal)?;
            if let Some(capture) = &mut capture {
                capture.load_name = Some(uri);
            }
            Some(frame)
        } else {
            None
        };
        let (sources, hop_links) = statement.resolve_sources(context, inputs)?;
        let frames = LoadFrames {
            hop_links: &hop_links,
            file: file.as_ref(),
            bindings: Some(&records),
            signal: Some(&signal),
            file_fields: Some(&dependencies.file_fields),
        };
        signal.check()?;
        if let Some(capture) = &mut capture {
            capture.write_snapshot = statement.write_snapshot.clone();
            statement.take_provenance(context, capture);
        }
        let link = super::super::gql_match::lower_with_capture(
            statement.ast(),
            &sources,
            inputs,
            frames,
            capture.as_mut(),
        )
        .map(Link::new)
        .map_err(|error| match error {
            MatchError::DataFrame(error) => SourceError::Backend(error),
            MatchError::Source(error) => error,
            error => SourceError::Request(error.to_string()),
        })?;
        signal.check()?;
        Ok(Lowered { link, capture })
    }
    pub fn into_results(self) -> SourceResult<GDSDataFrame> {
        self.into_base().map(BaseFrame::into_dataframe)
    }
}
