//! FQ VirtualStatement: backing AST, static cache and refresh policy.
//! Adapted from Microsoft FlowQuery; MIT notice: ../node/FLOWQUERY-LICENSE.
//! Native statement execution is eager; stream/quiesce/RowChannel are pending.

use super::{source_provider::*, statement::Statement};
use crate::collections::dataframe::GDSDataFrame;
use std::time::{Duration, Instant};

#[derive(Default)]
pub struct VirtualStatement {
    statement: Option<Statement>,
    is_static: bool,
    refresh_every_ms: Option<u64>,
    cache: Option<GDSDataFrame>,
    cached_at: Option<Instant>,
    executions: usize,
}
impl Clone for VirtualStatement {
    fn clone(&self) -> Self {
        Self {
            statement: self.statement.clone(),
            is_static: self.is_static,
            refresh_every_ms: self.refresh_every_ms,
            ..Self::default()
        }
    }
}
impl VirtualStatement {
    pub fn statement(&self) -> Option<&Statement> {
        self.statement.as_ref()
    }
    pub fn set_statement(&mut self, statement: Option<Statement>) {
        self.statement = statement;
        self.invalidate_cache();
    }
    pub fn is_static(&self) -> bool {
        self.is_static
    }
    pub fn set_is_static(&mut self, value: bool) {
        self.is_static = value;
    }
    pub fn refresh_every_ms(&self) -> Option<u64> {
        self.refresh_every_ms
    }
    pub fn set_refresh_every_ms(&mut self, value: Option<u64>) {
        self.refresh_every_ms = value;
    }
    pub fn execution_count(&self) -> usize {
        self.executions
    }
    pub fn invalidate_cache(&mut self) {
        self.cache = None;
        self.cached_at = None;
    }
    fn is_cache_fresh(&self) -> bool {
        match (self.cached_at, self.refresh_every_ms) {
            (Some(at), Some(ms)) => at.elapsed() < Duration::from_millis(ms),
            (Some(_), None) => true,
            _ => false,
        }
    }
    pub fn data(
        &mut self,
        args: Option<&SourceArguments>,
        provenance: bool,
        signal: Option<&CancellationToken>,
    ) -> SourceResult<GDSDataFrame> {
        if let Some(signal) = signal {
            signal.check()?;
        }
        if provenance {
            return Err(SourceError::Unsupported(
                "virtual row provenance is not implemented".into(),
            ));
        }
        let cacheable = args.is_none() && self.is_static;
        if cacheable && self.is_cache_fresh() {
            if let Some(cache) = &self.cache {
                return Ok(cache.clone());
            }
        }
        let result = self.run_inner(args, signal)?;
        if cacheable {
            self.cache = Some(result.clone());
            self.cached_at = Some(Instant::now());
        }
        Ok(result)
    }
    fn run_inner(
        &mut self,
        args: Option<&SourceArguments>,
        signal: Option<&CancellationToken>,
    ) -> SourceResult<GDSDataFrame> {
        self.begin_execution()?.run(args, signal)
    }
    pub(super) fn begin_execution(&mut self) -> SourceResult<&Statement> {
        let statement = self
            .statement
            .as_ref()
            .ok_or_else(|| SourceError::Request("Statement is null".into()))?;
        self.executions += 1;
        Ok(statement)
    }
    pub fn streamable(&self) -> bool {
        false
    }
    /// FQ request executes afresh rather than using the static data cache.
    /// Only scan requests are exposed until $request AST expressions are ported.
    pub fn request(
        &mut self,
        options: &ReadOptions,
        context: &SourceReadContext,
    ) -> SourceResult<GDSDataFrame> {
        options.validate()?;
        context.signal.check()?;
        self.run_inner(options.args.as_ref(), Some(&context.signal))
    }
}
