//! An executable definition built from the existing internal graph-query AST.
//! FQ Runner(null, ast, args) correspondence: parser-independent construction,
//! lowered through Link and executed through Path on Polars.

use super::compute::Runner;
use super::BaseFrame;
use super::{gql_ir::AstNode, graph_source::GraphSources, source_provider::*};
use crate::collections::dataframe::GDSDataFrame;

#[derive(Clone)]
pub struct Statement {
    ast: AstNode,
    sources: GraphSources,
}
impl Statement {
    pub fn new(ast: AstNode, sources: GraphSources) -> Self {
        Self { ast, sources }
    }
    pub fn ast(&self) -> &AstNode {
        &self.ast
    }
    pub fn sources(&self) -> &GraphSources {
        &self.sources
    }
    pub fn run(
        &self,
        args: Option<&SourceArguments>,
        signal: Option<&CancellationToken>,
    ) -> SourceResult<GDSDataFrame> {
        self.run_base(args, signal).map(BaseFrame::into_dataframe)
    }
    /// Execute through the same Runner, retaining Node, Link and Path together.
    pub fn run_base(
        &self,
        args: Option<&SourceArguments>,
        signal: Option<&CancellationToken>,
    ) -> SourceResult<BaseFrame> {
        let mut runner = Runner::new(self.clone(), args.cloned());
        if let Some(signal) = signal {
            runner = runner.with_signal(signal.clone());
        }
        runner.run()?;
        runner.into_base()
    }
    pub fn run_with_bindings(
        &self,
        args: Option<&SourceArguments>,
        signal: Option<&CancellationToken>,
        bindings: &mut super::bindings::Bindings,
    ) -> SourceResult<GDSDataFrame> {
        let mut runner = Runner::new(self.clone(), args.cloned());
        if let Some(signal) = signal {
            runner = runner.with_signal(signal.clone());
        }
        runner.run_with_bindings(bindings)?;
        runner.into_results()
    }
}
