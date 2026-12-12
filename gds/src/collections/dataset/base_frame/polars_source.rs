//! Polars implementation of FlowQuery's source provider protocol.
//! Plans filter before collect. Paging slices a materialized result; this
//! provider therefore does not advertise incremental streaming or writes.

use super::{graph_source::GraphSources, source_access, source_provider::*};
use crate::collections::dataframe::{pl::SchemaRef, GDSDataFrame, GDSLazyFrame};
use std::sync::Arc;

pub struct PolarsSourceProvider {
    name: String,
    sources: GraphSources,
    graph: bool,
}
impl PolarsSourceProvider {
    pub fn new(sources: GraphSources) -> Self {
        Self {
            name: "Polars graph sources".into(),
            sources,
            graph: false,
        }
    }
    pub(crate) fn for_graph(name: String, sources: GraphSources) -> Self {
        Self {
            name,
            sources,
            graph: true,
        }
    }
    fn base(&self) -> BaseSourceCapabilities {
        BaseSourceCapabilities {
            cacheable: true,
            predicates: Some(PredicateCapabilities {
                operators: vec![
                    PredicateOperator::Eq,
                    PredicateOperator::In,
                    PredicateOperator::Gt,
                    PredicateOperator::Gte,
                    PredicateOperator::Lt,
                    PredicateOperator::Lte,
                ],
                properties: None,
                string_ordering: Some(StringOrdering::Codepoint),
            }),
            ..BaseSourceCapabilities::default()
        }
    }
    fn sources<'a>(&self, context: &'a SourceReadContext) -> SourceResult<&'a GraphSources> {
        context.signal.check()?;
        context
            .snapshot
            .downcast_ref::<GraphSources>()
            .ok_or_else(|| {
                SourceError::Response("Polars provider received a foreign snapshot".into())
            })
    }
    fn pages(
        &self,
        plan: GDSLazyFrame,
        options: ReadOptions,
        context: SourceReadContext,
        node: Option<NodeScanRequest>,
        graph_link: bool,
    ) -> SourceResult<SourcePages> {
        options.validate()?;
        context.signal.check()?;
        let plan = source_access::predicate(plan, &options)?;
        Ok(Box::new(PolarsPages {
            plan: Some(plan),
            records: None,
            offset: 0,
            page_size: options.page_size,
            context,
            node,
            graph_link,
            finished: false,
        }))
    }
}
impl SourceProvider for PolarsSourceProvider {
    fn name(&self) -> &str {
        &self.name
    }
    /// Snapshot the immutable plan binding. This does not claim transactional
    /// snapshot isolation for external files referenced by those plans.
    fn open_read_context(&self) -> SourceResult<ReadSnapshot> {
        Ok(Arc::new(self.sources.clone()))
    }
}
impl NodeSourceProvider for PolarsSourceProvider {
    fn capabilities(&self) -> NodeSourceCapabilities {
        NodeSourceCapabilities {
            base: self.base(),
            lookup: true,
        }
    }
    fn scan(
        &self,
        request: NodeScanRequest,
        context: SourceReadContext,
    ) -> SourceResult<SourcePages> {
        let plan = self.sources(&context)?.nodes.scan();
        self.pages(plan, request.options.clone(), context, Some(request), false)
    }
    fn lookup(
        &self,
        request: NodeLookupRequest,
        context: SourceReadContext,
    ) -> SourceResult<SourcePages> {
        let plan = source_access::ids(self.sources(&context)?.nodes.scan(), "id", &request.ids);
        self.pages(
            plan,
            request.scan.options.clone(),
            context,
            Some(request.scan),
            false,
        )
    }
}
impl LinkSourceProvider for PolarsSourceProvider {
    fn link_schema(&self) -> SourceResult<Option<SchemaRef>> {
        let schema = self.sources.links.scan().collect_schema()?;
        if self.graph && schema.get("kind").is_none() {
            return Err(SourceError::Response("graph Link lacks kind".into()));
        }
        Ok(Some(schema))
    }

    fn expansion_preserves_scan_order(&self) -> bool {
        // Expansion filters the same lazy scan without grouping by ID.
        true
    }

    fn capabilities(&self) -> LinkSourceCapabilities {
        LinkSourceCapabilities {
            base: self.base(),
            expand_source: true,
            expand_target: true,
        }
    }
    fn scan(
        &self,
        request: LinkScanRequest,
        context: SourceReadContext,
    ) -> SourceResult<SourcePages> {
        let plan = source_access::link_kind(self.sources(&context)?.links.scan(), &request)?;
        self.pages(plan, request.options, context, None, self.graph)
    }
    fn expand(
        &self,
        request: LinkExpandRequest,
        context: SourceReadContext,
    ) -> SourceResult<SourcePages> {
        let plan = source_access::ids(
            self.sources(&context)?.links.scan(),
            request.side.column(),
            &request.ids,
        );
        let plan = source_access::link_kind(plan, &request.scan)?;
        self.pages(plan, request.scan.options, context, None, self.graph)
    }
}
struct PolarsPages {
    plan: Option<GDSLazyFrame>,
    records: Option<GDSDataFrame>,
    offset: usize,
    page_size: usize,
    context: SourceReadContext,
    node: Option<NodeScanRequest>,
    graph_link: bool,
    finished: bool,
}
impl PolarsPages {
    fn next_page(&mut self) -> SourceResult<Option<GDSDataFrame>> {
        self.context.signal.check()?;
        if let Some(plan) = self.plan.take() {
            let mut records = GDSDataFrame::new(plan.collect()?);
            self.context.signal.check()?;
            if let Some(request) = &self.node {
                records = source_access::node_labels(records, request)?;
            }
            if self.graph_link {
                let kind = records
                    .dataframe()
                    .column("kind")
                    .map_err(|_| SourceError::Response("graph Link lacks kind".into()))?;
                if kind.null_count() != 0 {
                    return Err(SourceError::Response("graph Link has null kind".into()));
                }
            }
            self.records = Some(records);
        }
        let records = self.records.as_ref().expect("materialized");
        // One typed empty page retains the schema without inventing a row.
        if self.offset == 0 && records.row_count() == 0 {
            self.finished = true;
            return Ok(Some(records.clone()));
        }
        if self.offset >= records.row_count() {
            self.finished = true;
            return Ok(None);
        }
        let page = records.slice(self.offset as i64, self.page_size);
        self.offset += page.row_count();
        Ok(Some(page))
    }
}
impl Iterator for PolarsPages {
    type Item = SourceResult<GDSDataFrame>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.finished {
            return None;
        }
        match self.next_page() {
            Ok(Some(page)) => Some(Ok(page)),
            Ok(None) => None,
            Err(error) => {
                self.finished = true;
                Some(Err(error))
            }
        }
    }
}
