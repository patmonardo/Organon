//! The initial native slice of FQ compute/runner.ts: an existing AST, arguments,
//! cancellation and results. No external parser or second pipeline is added.
//! Adapted in part from Microsoft FlowQuery; MIT notice: ../../node/FLOWQUERY-LICENSE.

use super::super::BaseFrame;
use super::super::{
    bindings::{BindingFrames, BindingValue, Bindings},
    gql_match::{LoadFrames, MatchError},
    source_context::{SourceContext, SourceStats},
    source_provider::*,
    statement::Statement,
};
use super::{provenance::Capture, Provenance, RunnerMetadata};
use crate::collections::dataframe::{GDSDataFrame, GDSPlan};
use crate::collections::dataset::node::component::Node;
use crate::collections::dataset::{link::component::Link, path::component::Path};

use super::super::gql_expression::ExpressionInputs;
use super::metadata::Dependencies;
use crate::collections::dataframe::{lit, pl::NULL, GDSExpr};
use serde_json::Value;
use std::collections::BTreeMap;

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
                    BindingOperation::Json { .. }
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
            plan: None,
            base: None,
        }
    }
    /// Capture the records contributing to each result in the same execution.
    pub fn with_provenance(mut self) -> Self {
        if !self.capture {
            self.capture = true;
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
        let (base, provenance) = self.run_scoped(bindings, false, |lowered, link, path, _| {
            let (records, provenance) = lowered.collect()?;
            Ok((
                BaseFrame::from_components(Node::new(records), link, path),
                provenance,
            ))
        })?;
        self.provenance = provenance;
        self.base = Some(base);
        Ok(())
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
        self.run_scoped(bindings, true, |_, _, path, signal| {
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
        finish: impl FnOnce(Lowered, Link, Path, &CancellationToken) -> SourceResult<T>,
    ) -> SourceResult<T> {
        self.base = None;
        self.provenance.clear();
        self.plan = None;
        let mut scope = SourceContext::for_run(&self.signal).with_bindings(bindings);
        let context = &mut scope.context;
        context.capture = self.capture;
        self.stats = SourceStats::default();
        if streaming && self.capture {
            return Err(SourceError::Unsupported(
                "runtime provenance requires collected results".into(),
            ));
        }
        let result = self.run_program(context).and_then(|lowered| {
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

    fn run_program(&mut self, context: &mut SourceContext) -> SourceResult<Lowered> {
        for (op, dependencies) in &self.operations {
            context.signal().check()?;
            match op {
                BindingOperation::Let {
                    name,
                    query,
                    refresh_every_ms,
                } => {
                    let (records, provenance) = context.capture_binding(|context| {
                        Self::collect_records(query, dependencies, self.args.as_ref(), context)
                    })?;
                    if let Some(ms) = refresh_every_ms {
                        context.bindings.register_refreshable(
                            name,
                            records,
                            query.as_ref().clone(),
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
        Self::lower(
            &self.statement,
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
        let frames = LoadFrames {
            file: file.as_ref(),
            bindings: Some(&records),
            signal: Some(&signal),
            file_fields: Some(&dependencies.file_fields),
        };
        let sources = statement.resolve_sources(context, args)?;
        signal.check()?;
        if let Some(capture) = &mut capture {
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
