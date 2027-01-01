//! An executable definition built from the existing internal graph-query AST.
//! FQ Runner(null, ast, args) correspondence: parser-independent construction,
//! lowered through Link and executed through Path on Polars.

use super::compute::Runner;
use super::BaseFrame;
use super::{
    database::Database,
    gql_expression::ExpressionInputs,
    gql_ir::{AstNode, BindingKind},
    graph_source::{GraphSources, LinkSource, NodeSource},
    source_access::{LinkSourceAccess, NodeSourceAccess},
    source_context::SourceContext,
    source_provider::*,
    source_where::{AnchorResolution, ScanPlan},
};
use crate::collections::dataframe::{GDSDataFrame, GDSLazyFrame};
use std::{
    borrow::Cow,
    collections::{HashMap, HashSet},
    sync::Arc,
};

#[derive(Clone)]
pub struct Statement {
    pub(super) write_snapshot: Option<Arc<super::compute::WriteSnapshot>>,
    ast: AstNode,
    sources: GraphSources,
    nodes: Vec<Arc<dyn NodeSourceProvider>>,
    links: Vec<Arc<dyn LinkSourceProvider>>,
    // Provider index in authored traversal order, independent of direction.
    hop_providers: Vec<usize>,
}
impl Statement {
    pub fn new(ast: AstNode, sources: GraphSources) -> Self {
        Self {
            write_snapshot: None,
            ast,
            sources,
            nodes: Vec::new(),
            links: Vec::new(),
            hop_providers: Vec::new(),
        }
    }
    /// Rebind only local plans. Explicit provider overrides retain their scope.
    pub(super) fn on_graph(&self, sources: GraphSources) -> Self {
        Self {
            write_snapshot: None,
            sources,
            ..self.clone()
        }
    }
    pub(super) fn reads_local(&self, kind: BindingKind) -> bool {
        match kind {
            BindingKind::Node => self.nodes.is_empty(),
            BindingKind::Link => self.links.is_empty(),
            BindingKind::Record => false,
        }
    }

    /// Override the local Node plan for MATCH reads at execution time.
    pub fn with_node_provider(mut self, provider: Arc<dyn NodeSourceProvider>) -> Self {
        self.nodes = vec![provider];
        self
    }
    /// Override the local Link plan for traversals and optional links.
    pub fn with_link_provider(mut self, provider: Arc<dyn LinkSourceProvider>) -> Self {
        self.links = vec![provider];
        self.hop_providers.clear();
        self
    }
    /// Bind each explicit MATCH label to its registered statement. Repeated
    /// labels share one scan, including references in nested branches.
    pub fn with_virtual_node(mut self, database: &Database) -> SourceResult<Self> {
        if !self.nodes.is_empty() {
            return Err(SourceError::Request(
                "Statement already has a Node provider".into(),
            ));
        }
        let mut labels = HashSet::new();
        let mut pending = vec![&self.ast];
        while let Some(input) = pending.pop() {
            if matches!(
                input,
                AstNode::MatchRange { .. }
                    | AstNode::MatchRanges { .. }
                    | AstNode::OptionalPath { .. }
            ) {
                return Err(SourceError::Unsupported(
                    "bounded and optional Paths require a shared Node source".into(),
                ));
            }
            if let AstNode::Match { start, links } | AstNode::MatchNext { start, links, .. } = input
            {
                for node in std::iter::once(start).chain(links.iter().map(|hop| &hop.target)) {
                    let label = node.label.as_deref().ok_or_else(|| {
                        SourceError::Request(format!(
                            "virtual Node binding requires a label on {}",
                            node.variable
                        ))
                    })?;
                    if labels.insert(label) {
                        self.nodes
                            .push(database.virtual_node(label)?.statement_provider());
                    }
                }
            }
            pending.extend(input.children());
        }
        if self.nodes.is_empty() {
            return Err(SourceError::Request(
                "virtual Node binding requires a MATCH".into(),
            ));
        }
        Ok(self)
    }

    fn read_nodes(
        &self,
        context: &mut SourceContext,
        mut request: NodeScanRequest,
    ) -> SourceResult<GDSDataFrame> {
        if let [provider] = self.nodes.as_slice() {
            return NodeSourceAccess::new(provider.clone())?.start(context, &request, None);
        }

        // Predicates belong to the aligned table. Check identities before
        // filtering because captured inner rows also use the unfiltered IDs.
        let predicate = request.options.predicate.take();
        let mut frames = Vec::with_capacity(self.nodes.len());
        for provider in &self.nodes {
            let frame = NodeSourceAccess::new(provider.clone())?.scan(context, &request, None)?;
            if frame.dataframe().column("_labels").is_ok() {
                return Err(SourceError::Response(format!(
                    "{} projects _labels, which would shadow registered Node labels",
                    provider.name()
                )));
            }
            frames.push(frame);
        }
        Self::merge_records(frames, &["id"], "Node", predicate)
    }

    fn merge_records(
        frames: Vec<GDSDataFrame>,
        keys: &[&str],
        element: &str,
        predicate: Option<SourcePredicate>,
    ) -> SourceResult<GDSDataFrame> {
        let records = super::data_resolver::union_records(frames, keys)?;
        let mut ids = HashSet::new();
        for id in records
            .dataframe()
            .column("id")?
            .str()?
            .iter()
            .flatten()
        {
            if !ids.insert(id) {
                return Err(SourceError::Response(format!(
                    "ambiguous virtual {element} identity {id}"
                )));
            }
        }
        if let Some(predicate) = predicate {
            let mut plan = records.lazy();
            let filter = predicate.expression(&mut plan)?;
            return Ok(plan.filter(filter).collect()?.into());
        }
        Ok(records)
    }

    /// Bind each typed hop by its stored endpoints. Repeated uses of the
    /// same definition share a provider, even across traversal directions.
    pub fn with_virtual_link(mut self, database: &Database) -> SourceResult<Self> {
        if !self.links.is_empty() {
            return Err(SourceError::Request(
                "Statement already has a Link provider".into(),
            ));
        }
        let invalid =
            || SourceError::Request("virtual Link binding requires a MATCH with typed hops".into());
        // The query tree runs from the projection back to the first MATCH.
        // Number provider slots in the same forward order as the witnesses.
        let mut patterns = Vec::new();
        let mut input = &self.ast;
        loop {
            match input {
                AstNode::Match { start, links } => {
                    patterns.push((start, links));
                    break;
                }
                AstNode::MatchNext { start, links, .. } => patterns.push((start, links)),
                AstNode::OptionalLink { .. } | AstNode::OptionalPath { .. } => {
                    return Err(invalid())
                }
                _ => {}
            }
            let mut children = input.children();
            input = children.next().ok_or_else(invalid)?;
            if children.next().is_some() {
                return Err(invalid());
            }
        }
        let mut selected = HashMap::new();
        for (mut previous, hops) in patterns.into_iter().rev() {
            for hop in hops {
                let kind = hop.label.as_deref().ok_or_else(invalid)?;
                let definition = database.virtual_link(
                    kind,
                    previous.label.as_deref(),
                    hop.target.label.as_deref(),
                    hop.direction,
                )?;
                let index = selected.entry(Arc::as_ptr(&definition)).or_insert_with(|| {
                    self.links.push(definition.statement_provider());
                    self.links.len() - 1
                });
                self.hop_providers.push(*index);
                previous = &hop.target;
            }
        }
        if self.hop_providers.is_empty() {
            return Err(invalid());
        }
        Ok(self)
    }

    fn read_virtual_links(
        &self,
        context: &mut SourceContext,
        mut request: LinkScanRequest,
    ) -> SourceResult<(GDSDataFrame, Vec<GDSLazyFrame>)> {
        // Align sparse columns before filtering. union_records stacks frames
        // in provider order, so each definition occupies one contiguous slice.
        let predicate = request.options.predicate.take();
        let mut frames = Vec::with_capacity(self.links.len());
        let mut ranges = Vec::with_capacity(self.links.len());
        let mut offset = 0;
        for provider in &self.links {
            let frame = LinkSourceAccess::new(provider.clone())?.scan(context, &request)?;
            LinkSource::from_lazy(frame.clone().lazy())?;
            ranges.push((offset, frame.row_count()));
            offset += frame.row_count() as i64;
            frames.push(frame);
        }
        let records = Self::merge_records(frames, &["id", "source", "target"], "Link", None)?;
        request.options.predicate = predicate;
        let plans = ranges
            .into_iter()
            .map(|(offset, length)| {
                super::source_access::predicate(
                    records.slice(offset, length).lazy(),
                    &request.options,
                )
            })
            .collect::<SourceResult<Vec<_>>>()?;
        let hops = self
            .hop_providers
            .iter()
            .map(|&i| plans[i].clone())
            .collect();
        Ok((records, hops))
    }

    pub(super) fn take_provenance(
        &self,
        context: &mut SourceContext,
        capture: &mut super::compute::provenance::Capture,
    ) {
        for provider in &self.nodes {
            let key = Arc::as_ptr(provider) as *const () as usize;
            if let Some(rows) = context.virtual_rows.remove(&key) {
                capture.nodes.extend(rows);
            }
        }
        for provider in &self.links {
            let key = Arc::as_ptr(provider) as *const () as usize;
            if let Some(rows) = context.virtual_rows.remove(&key) {
                capture.links.extend(rows);
            }
        }
    }
    pub(super) fn resolve_sources(
        &self,
        context: &mut SourceContext,
        inputs: ExpressionInputs<'_>,
    ) -> SourceResult<(Cow<'_, GraphSources>, Vec<GDSLazyFrame>)> {
        let mut sources = Cow::Borrowed(&self.sources);
        if self.nodes.is_empty() && self.links.is_empty() {
            return Ok((sources, Vec::new()));
        }
        let plan = ScanPlan::for_statement(&self.ast, inputs);
        let mut no_match = false;
        if plan.nodes && !self.nodes.is_empty() {
            let mut request = NodeScanRequest::default();
            request.options.args = inputs.args.cloned();
            if !plan.node_terms.is_empty() {
                request.options.predicate = Some(SourcePredicate::And(plan.node_terms));
            }
            let frame = self.read_nodes(context, request)?;
            no_match = plan.requires_node_match && frame.row_count() == 0;
            sources.to_mut().nodes = NodeSource::from_lazy(frame.lazy())?;
        }
        if plan.links && !self.links.is_empty() {
            let mut request = LinkScanRequest::default();
            request.options.args = inputs.args.cloned();
            if !plan.link_terms.is_empty() {
                request.options.predicate = Some(SourcePredicate::And(plan.link_terms));
            }
            let [provider] = self.links.as_slice() else {
                let (frame, hops) = self.read_virtual_links(context, request)?;
                sources.to_mut().links = LinkSource::from_lazy(frame.lazy())?;
                return Ok((sources, hops));
            };
            let access = LinkSourceAccess::new(provider.clone())?;
            // LeftRight joins restore start-node order. At the far end,
            // grouping by anchor can reorder Links within a single start.
            let batch = context.batch_size(provider.capabilities().base.max_batch_size);
            let snapshot = (!self.nodes.is_empty()).then_some(&sources.nodes);
            let mut best = None;
            let mut smallest = usize::MAX;
            for candidate in plan.link_anchors {
                if no_match {
                    break;
                }
                let anchors = match candidate.resolve(snapshot, batch)? {
                    AnchorResolution::Unknown => continue,
                    AnchorResolution::Empty => {
                        no_match = true;
                        break;
                    }
                    AnchorResolution::Candidates(anchors) => anchors,
                };
                if !access.can_expand(anchors.side) {
                    continue;
                }
                let count = anchors.ids.len();
                if count < smallest
                    && (count == 1
                        || anchors.starts_every_hop
                        || (count <= batch && provider.expansion_preserves_scan_order()))
                {
                    smallest = count;
                    best = Some(anchors);
                }
            }
            // Keep lowering the original query, including property validation,
            // aggregates and provenance, against the provider's own schema.
            let schema = if no_match {
                context.signal().check()?;
                provider.link_schema()?
            } else {
                None
            };
            let frame = match (schema, best) {
                (Some(schema), _) => GDSDataFrame::empty_with_schema(&schema),
                (None, Some(anchors)) => {
                    access.expand(context, &anchors.ids, anchors.side, &request, None)?
                }
                (None, None) => access.scan(context, &request)?,
            };
            sources.to_mut().links = LinkSource::from_lazy(frame.lazy())?;
        }
        Ok((sources, Vec::new()))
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
    /// Statement-oriented spelling of [`BaseFrame::gql`].
    pub fn run_base(
        &self,
        args: Option<&SourceArguments>,
        signal: Option<&CancellationToken>,
    ) -> SourceResult<BaseFrame> {
        BaseFrame::gql(self, args, signal)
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
