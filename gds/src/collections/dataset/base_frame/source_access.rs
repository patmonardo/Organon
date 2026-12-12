//! FQ NodeSourceAccess / RelationshipSourceAccess over provider pages.
//! Adapted from Microsoft FlowQuery; MIT notice: ../node/FLOWQUERY-LICENSE.
//! Every optional-operation result is rechecked; only Unsupported falls back.

use super::{source_context::SourceContext, source_provider::*};
use crate::collections::dataframe::{
    col, lit,
    pl::{DataFrame, DataType, NamedFrom, Series},
    GDSDataFrame, GDSLazyFrame,
};
use crate::collections::dataset::node::object::NodeColumn;
use std::{collections::HashSet, sync::Arc};

pub(crate) fn empty_records(link: bool) -> GDSDataFrame {
    let keys: &[&str] = if link {
        &["id", "source", "target"]
    } else {
        &["id"]
    };
    GDSDataFrame::new(
        DataFrame::new(
            0,
            keys.iter()
                .map(|key| Series::new((*key).into(), Vec::<String>::new()).into())
                .collect(),
        )
        .expect("empty identity schema"),
    )
}
pub(crate) fn materialize(pages: SourcePages, link: bool) -> SourceResult<GDSDataFrame> {
    let mut records: Option<GDSDataFrame> = None;
    let mut empty = None;
    for page in pages {
        let page = page?;
        if page.row_count() == 0 {
            if page.dataframe().column("id").is_ok() {
                empty = Some(page);
            }
            continue;
        }
        records = Some(match records {
            Some(records) => records.vstack(&page)?,
            None => page,
        });
    }
    Ok(records.or(empty).unwrap_or_else(|| empty_records(link)))
}
pub(crate) fn predicate(
    mut plan: GDSLazyFrame,
    options: &ReadOptions,
) -> SourceResult<GDSLazyFrame> {
    if let Some(predicate) = &options.predicate {
        let expression = predicate.expression(&mut plan)?;
        plan = plan.filter(expression);
    }
    Ok(plan)
}
pub(crate) fn ids(plan: GDSLazyFrame, column: &str, ids: &[String]) -> GDSLazyFrame {
    let expression = ids
        .iter()
        .fold(lit(false), |p, id| p.or(col(column).eq(lit(id.clone()))));
    plan.filter(expression)
}
pub(crate) fn namespace(
    mut plan: GDSLazyFrame,
    side: Option<EndpointSide>,
    origin: Option<&str>,
) -> SourceResult<GDSLazyFrame> {
    let Some(origin) = origin else {
        return Ok(plan);
    };
    let schema = plan.collect_schema()?;
    let graph = if schema.get("_graph") == Some(&DataType::String) {
        col("_graph").fill_null(lit("virtual"))
    } else {
        lit("virtual")
    };
    let key = side.map(|side| match side {
        EndpointSide::Source => "_leftGraph",
        EndpointSide::Target => "_rightGraph",
    });
    let graph = match key {
        Some(key) if schema.get(key) == Some(&DataType::String) => col(key).fill_null(graph),
        _ => graph,
    };
    Ok(plan.filter(graph.eq(lit(origin.to_owned()))))
}
pub(crate) fn node_labels(
    frame: GDSDataFrame,
    request: &NodeScanRequest,
) -> SourceResult<GDSDataFrame> {
    let wanted = if request.labels.is_empty() {
        request.label.iter().cloned().collect::<Vec<_>>()
    } else {
        request.labels.clone()
    };
    if wanted.is_empty() || frame.row_count() == 0 {
        return Ok(frame);
    }
    let nodes = NodeColumn::from_dataframe(frame.clone());
    let keep: Result<Vec<_>, _> = nodes
        .iter()
        .map(|node| {
            let labels = node.labels()?;
            Ok::<_, SourceError>(wanted.iter().all(|label| labels.contains(label)))
        })
        .collect();
    Ok(GDSDataFrame::new(
        frame
            .dataframe()
            .filter(Series::new("keep".into(), keep?).bool()?)?,
    ))
}
pub(crate) fn link_kind(
    mut plan: GDSLazyFrame,
    request: &LinkScanRequest,
) -> SourceResult<GDSLazyFrame> {
    if let Some(kind) = &request.kind {
        let schema = plan.collect_schema()?;
        // Untagged definition rows inherit their registered type. Graph rows
        // are validated by DefaultGraph's backend and always carry kind.
        let key = if schema.get("_type") == Some(&DataType::String) {
            Some("_type")
        } else if schema.get("kind") == Some(&DataType::String) {
            Some("kind")
        } else {
            None
        };
        if let Some(key) = key {
            plan = plan.filter(col(key).eq(lit(kind.clone())));
        }
    }
    Ok(plan)
}
fn distinct(ids: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    ids.iter()
        .filter(|id| seen.insert((*id).clone()))
        .cloned()
        .collect()
}
fn append(result: &mut Option<GDSDataFrame>, frame: GDSDataFrame) -> SourceResult<()> {
    *result = Some(match result.take() {
        Some(previous) => previous.vstack(&frame)?,
        None => frame,
    });
    Ok(())
}

pub struct NodeSourceAccess {
    provider: Arc<dyn NodeSourceProvider>,
}
impl NodeSourceAccess {
    pub fn new(provider: Arc<dyn NodeSourceProvider>) -> SourceResult<Self> {
        provider.capabilities().base.validate()?;
        Ok(Self { provider })
    }
    pub(super) fn predicates(&self) -> Option<PredicateCapabilities> {
        self.provider.capabilities().base.predicates
    }
    pub fn cacheable(&self) -> bool {
        self.provider.capabilities().base.cacheable
    }
    pub fn can_lookup(&self) -> bool {
        self.provider.capabilities().lookup
    }
    pub fn estimate(&self, request: &NodeScanRequest) -> Option<usize> {
        self.provider.estimate(request)
    }
    pub fn scan(
        &self,
        context: &mut SourceContext,
        request: &NodeScanRequest,
        origin: Option<&str>,
    ) -> SourceResult<GDSDataFrame> {
        let mut pushed = request.clone();
        pushed.options = request.options.pushed(&self.provider.capabilities().base);
        let records = materialize(context.scan_nodes(&self.provider, pushed)?, false)?;
        self.recheck(records, request, None, origin)
    }
    pub fn lookup(
        &self,
        context: &mut SourceContext,
        wanted: &[String],
        request: &NodeScanRequest,
        origin: Option<&str>,
    ) -> SourceResult<GDSDataFrame> {
        context.signal().check()?;
        request.options.validate()?;
        let wanted = distinct(wanted);
        if wanted.is_empty() {
            return Ok(empty_records(false));
        }
        let capabilities = self.provider.capabilities();
        capabilities.base.validate()?;
        if capabilities.lookup {
            let batch = context.batch_size(capabilities.base.max_batch_size);
            let mut result = None;
            for ids in wanted.chunks(batch) {
                let mut pushed = request.clone();
                pushed.options = request.options.pushed(&capabilities.base);
                let records = context
                    .lookup_nodes(
                        &self.provider,
                        NodeLookupRequest {
                            scan: pushed,
                            ids: ids.to_vec(),
                        },
                    )
                    .and_then(|pages| materialize(pages, false));
                match records {
                    Ok(records) => append(
                        &mut result,
                        self.recheck(records, request, Some(ids), origin)?,
                    )?,
                    Err(SourceError::Unsupported(_)) => {
                        return self.scan_lookup(context, &wanted, request, origin)
                    }
                    Err(error) => return Err(error),
                }
            }
            return Ok(result.unwrap_or_else(|| empty_records(false)));
        }
        self.scan_lookup(context, &wanted, request, origin)
    }
    fn scan_lookup(
        &self,
        context: &mut SourceContext,
        wanted: &[String],
        request: &NodeScanRequest,
        origin: Option<&str>,
    ) -> SourceResult<GDSDataFrame> {
        let records = self.scan(context, request, origin)?;
        self.recheck(records, request, Some(wanted), origin)
    }
    fn recheck(
        &self,
        records: GDSDataFrame,
        request: &NodeScanRequest,
        wanted: Option<&[String]>,
        origin: Option<&str>,
    ) -> SourceResult<GDSDataFrame> {
        let mut plan = namespace(records.lazy(), None, origin)?;
        if let Some(wanted) = wanted {
            plan = ids(plan, "id", wanted);
        }
        let frame = predicate(plan, &request.options)?.collect()?.into();
        node_labels(frame, request)
    }
    /// FQ start chooses lookup when an identity equality pins a node.
    pub fn start(
        &self,
        context: &mut SourceContext,
        request: &NodeScanRequest,
        origin: Option<&str>,
    ) -> SourceResult<GDSDataFrame> {
        if self.can_lookup() {
            if let Some(id) = request
                .options
                .predicate
                .as_ref()
                .and_then(SourcePredicate::pinned_id)
            {
                return self.lookup(context, std::slice::from_ref(id), request, origin);
            }
        }
        self.scan(context, request, origin)
    }
}

pub struct LinkSourceAccess {
    provider: Arc<dyn LinkSourceProvider>,
}
impl LinkSourceAccess {
    pub fn new(provider: Arc<dyn LinkSourceProvider>) -> SourceResult<Self> {
        provider.capabilities().base.validate()?;
        Ok(Self { provider })
    }
    pub(super) fn predicates(&self) -> Option<PredicateCapabilities> {
        self.provider.capabilities().base.predicates
    }
    pub fn cacheable(&self) -> bool {
        self.provider.capabilities().base.cacheable
    }
    pub fn scan(
        &self,
        context: &mut SourceContext,
        request: &LinkScanRequest,
    ) -> SourceResult<GDSDataFrame> {
        let mut pushed = request.clone();
        pushed.options = request.options.pushed(&self.provider.capabilities().base);
        let records = materialize(context.scan_links(&self.provider, pushed)?, true)?;
        Ok(
            predicate(link_kind(records.lazy(), request)?, &request.options)?
                .collect()?
                .into(),
        )
    }
    pub(crate) fn can_expand(&self, side: EndpointSide) -> bool {
        let capabilities = self.provider.capabilities();
        match side {
            EndpointSide::Source => capabilities.expand_source,
            EndpointSide::Target => capabilities.expand_target,
        }
    }
    pub fn expand(
        &self,
        context: &mut SourceContext,
        anchors: &[String],
        side: EndpointSide,
        request: &LinkScanRequest,
        origin: Option<&str>,
    ) -> SourceResult<GDSDataFrame> {
        context.signal().check()?;
        request.options.validate()?;
        let anchors = distinct(anchors);
        if anchors.is_empty() {
            return Ok(empty_records(true));
        }
        let capabilities = self.provider.capabilities();
        capabilities.base.validate()?;
        let supported = match side {
            EndpointSide::Source => capabilities.expand_source,
            EndpointSide::Target => capabilities.expand_target,
        };
        if supported {
            let batch = context.batch_size(capabilities.base.max_batch_size);
            let mut result = None;
            for chunk in anchors.chunks(batch) {
                let mut pushed = request.clone();
                pushed.options = request.options.pushed(&capabilities.base);
                let records = context
                    .expand_links(
                        &self.provider,
                        LinkExpandRequest {
                            scan: pushed,
                            side,
                            ids: chunk.to_vec(),
                        },
                    )
                    .and_then(|pages| materialize(pages, true));
                match records {
                    Ok(records) => append(
                        &mut result,
                        self.recheck(records, chunk, side, request, origin)?,
                    )?,
                    Err(SourceError::Unsupported(_)) => {
                        return self.scan_expand(context, &anchors, side, request, origin)
                    }
                    Err(error) => return Err(error),
                }
            }
            return Ok(result.unwrap_or_else(|| empty_records(true)));
        }
        self.scan_expand(context, &anchors, side, request, origin)
    }
    fn scan_expand(
        &self,
        context: &mut SourceContext,
        anchors: &[String],
        side: EndpointSide,
        request: &LinkScanRequest,
        origin: Option<&str>,
    ) -> SourceResult<GDSDataFrame> {
        let records = self.scan(context, request)?;
        self.recheck(records, anchors, side, request, origin)
    }
    fn recheck(
        &self,
        records: GDSDataFrame,
        anchors: &[String],
        side: EndpointSide,
        request: &LinkScanRequest,
        origin: Option<&str>,
    ) -> SourceResult<GDSDataFrame> {
        let plan = namespace(
            ids(records.lazy(), side.column(), anchors),
            Some(side),
            origin,
        )?;
        Ok(predicate(link_kind(plan, request)?, &request.options)?
            .collect()?
            .into())
    }
}
