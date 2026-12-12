//! An executable definition built from the existing internal graph-query AST.
//! FQ Runner(null, ast, args) correspondence: parser-independent construction,
//! lowered through Link and executed through Path on Polars.

use super::compute::Runner;
use super::BaseFrame;
use super::{
    gql_ir::AstNode,
    graph_source::{GraphSources, LinkSource, NodeSource},
    source_access::{LinkSourceAccess, NodeSourceAccess},
    source_context::SourceContext,
    source_provider::*,
};
use crate::collections::dataframe::GDSDataFrame;
use std::{borrow::Cow, sync::Arc};

#[derive(Clone)]
pub struct Statement {
    ast: AstNode,
    sources: GraphSources,
    nodes: Option<Arc<dyn NodeSourceProvider>>,
    links: Option<Arc<dyn LinkSourceProvider>>,
}
impl Statement {
    pub fn new(ast: AstNode, sources: GraphSources) -> Self {
        Self {
            ast,
            sources,
            nodes: None,
            links: None,
        }
    }
    /// Override the local Node plan for MATCH reads at execution time.
    pub fn with_node_provider(mut self, provider: Arc<dyn NodeSourceProvider>) -> Self {
        self.nodes = Some(provider);
        self
    }
    /// Override the local Link plan for traversals and optional links.
    pub fn with_link_provider(mut self, provider: Arc<dyn LinkSourceProvider>) -> Self {
        self.links = Some(provider);
        self
    }
    pub(super) fn take_provenance(
        &self,
        context: &mut SourceContext,
        capture: &mut super::compute::provenance::Capture,
    ) {
        if let Some(provider) = &self.nodes {
            capture.nodes = context
                .virtual_rows
                .remove(&(Arc::as_ptr(provider) as *const () as usize))
                .unwrap_or_default();
        }
        if let Some(provider) = &self.links {
            capture.links = context
                .virtual_rows
                .remove(&(Arc::as_ptr(provider) as *const () as usize))
                .unwrap_or_default();
        }
    }
    pub(super) fn resolve_sources(
        &self,
        context: &mut SourceContext,
        args: Option<&SourceArguments>,
    ) -> SourceResult<Cow<'_, GraphSources>> {
        let mut sources = Cow::Borrowed(&self.sources);
        if self.nodes.is_none() && self.links.is_none() {
            return Ok(sources);
        }
        // A local collection branch needs no graph scan of its own.
        // Descendant MATCH operations still share this statement's providers.
        let mut needs_nodes = false;
        let mut needs_links = false;
        let mut pending = vec![&self.ast];
        while let Some(ast) = pending.pop() {
            match ast {
                AstNode::Match { links, .. } => {
                    needs_nodes = true;
                    needs_links |= !links.is_empty();
                }
                AstNode::OptionalLink { .. } => needs_links = true,
                _ => {}
            }
            pending.extend(ast.children());
        }
        if let Some(provider) = self.nodes.as_ref().filter(|_| needs_nodes) {
            let mut request = NodeScanRequest::default();
            request.options.args = args.cloned();
            let frame = NodeSourceAccess::new(provider.clone())?.scan(context, &request, None)?;
            sources.to_mut().nodes = NodeSource::from_lazy(frame.lazy())?;
        }
        if let Some(provider) = self.links.as_ref().filter(|_| needs_links) {
            let mut request = LinkScanRequest::default();
            request.options.args = args.cloned();
            let frame = LinkSourceAccess::new(provider.clone())?.scan(context, &request)?;
            sources.to_mut().links = LinkSource::from_lazy(frame.lazy())?;
        }
        Ok(sources)
    }
    pub fn ast(&self) -> &AstNode {
        &self.ast
    }
    /// Authored local plans, before any per-run provider overrides.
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
