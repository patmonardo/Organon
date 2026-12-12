//! FQ StatementSourceProvider and materializeScan, backed by native statements.
//! Adapted from Microsoft FlowQuery; MIT notice: ../node/FLOWQUERY-LICENSE.

use super::{
    compute::{Provenance, Runner},
    source_access::materialize,
    source_context::SourceContext,
    source_provider::*,
    virtual_statement::VirtualStatement,
};
use crate::collections::dataframe::{lit, GDSDataFrame};
use std::sync::{Arc, Mutex};

// Release the definition lock before a nested query enters other providers.
fn begin(definition: &Mutex<VirtualStatement>) -> SourceResult<super::statement::Statement> {
    Ok(definition
        .lock()
        .expect("VirtualStatement")
        .begin_execution()?
        .clone())
}

pub(super) fn run_definition(
    definition: &Arc<Mutex<VirtualStatement>>,
    args: Option<&SourceArguments>,
    context: &mut SourceContext,
) -> SourceResult<(GDSDataFrame, Provenance)> {
    context.with_statement(Arc::as_ptr(definition) as usize, |context| {
        Runner::run_nested(&begin(definition)?, args, context)
    })
}

enum Definition {
    Node(Option<String>),
    Link(Option<String>),
}
pub struct StatementSourceProvider {
    statement: Arc<Mutex<VirtualStatement>>,
    definition: Definition,
    name: String,
}
impl StatementSourceProvider {
    pub fn for_node(statement: Arc<Mutex<VirtualStatement>>, label: Option<String>) -> Self {
        Self {
            statement,
            name: format!("virtual node {}", label.as_deref().unwrap_or("")),
            definition: Definition::Node(label),
        }
    }
    pub fn for_link(statement: Arc<Mutex<VirtualStatement>>, kind: Option<String>) -> Self {
        Self {
            statement,
            name: format!("virtual Link {}", kind.as_deref().unwrap_or("")),
            definition: Definition::Link(kind),
        }
    }
    fn run(
        &self,
        options: ReadOptions,
        context: SourceReadContext,
        query: Option<&mut SourceContext>,
    ) -> SourceResult<SourcePages> {
        options.validate()?;
        context.signal.check()?;
        let mut records = match query {
            Some(query) => {
                let (records, rows) =
                    run_definition(&self.statement, options.args.as_ref(), query)?;
                if query.capture && !rows.is_empty() {
                    let ids = records.dataframe().column("id")?.str()?;
                    let mut indexed = std::collections::HashMap::new();
                    for (id, row) in ids.into_iter().zip(rows) {
                        let id = id.ok_or_else(|| {
                            SourceError::Response("missing virtual identity".into())
                        })?;
                        if indexed.insert(id.to_owned(), row).is_some() {
                            return Err(SourceError::Response(format!(
                                "ambiguous virtual identity {id}"
                            )));
                        }
                    }
                    query
                        .virtual_rows
                        .insert(self as *const Self as usize, indexed);
                }
                records
            }
            None => begin(&self.statement)?.run(options.args.as_ref(), Some(&context.signal))?,
        };
        let metadata = match &self.definition {
            Definition::Node(Some(label)) => Some(lit(label.clone()).alias("_label")),
            Definition::Link(Some(kind)) => Some(lit(kind.clone()).alias("_type")),
            _ => None,
        };
        if let Some(metadata) = metadata {
            records = records
                .lazy()
                .with_columns_exprs(vec![metadata])
                .collect()?
                .into();
        }
        let count = records.row_count().div_ceil(options.page_size).max(1);
        let page_size = options.page_size;
        Ok(Box::new((0..count).map(move |page| {
            context.signal.check()?;
            Ok(records.slice((page * page_size) as i64, page_size))
        })))
    }
}
impl SourceProvider for StatementSourceProvider {
    fn name(&self) -> &str {
        &self.name
    }
}
impl NodeSourceProvider for StatementSourceProvider {
    fn capabilities(&self) -> NodeSourceCapabilities {
        NodeSourceCapabilities::default()
    }
    fn scan(
        &self,
        request: NodeScanRequest,
        context: SourceReadContext,
    ) -> SourceResult<SourcePages> {
        if !matches!(self.definition, Definition::Node(_)) {
            return Err(SourceError::Unsupported("not a Node definition".into()));
        }
        self.run(request.options, context, None)
    }
    fn scan_in_context(
        &self,
        request: NodeScanRequest,
        context: SourceReadContext,
        query: &mut SourceContext,
    ) -> SourceResult<SourcePages> {
        if !matches!(self.definition, Definition::Node(_)) {
            return Err(SourceError::Unsupported("not a Node definition".into()));
        }
        self.run(request.options, context, Some(query))
    }
}
impl LinkSourceProvider for StatementSourceProvider {
    fn capabilities(&self) -> LinkSourceCapabilities {
        LinkSourceCapabilities::default()
    }
    fn scan(
        &self,
        request: LinkScanRequest,
        context: SourceReadContext,
    ) -> SourceResult<SourcePages> {
        if !matches!(self.definition, Definition::Link(_)) {
            return Err(SourceError::Unsupported("not a Link definition".into()));
        }
        self.run(request.options, context, None)
    }
    fn scan_in_context(
        &self,
        request: LinkScanRequest,
        context: SourceReadContext,
        query: &mut SourceContext,
    ) -> SourceResult<SourcePages> {
        if !matches!(self.definition, Definition::Link(_)) {
            return Err(SourceError::Unsupported("not a Link definition".into()));
        }
        self.run(request.options, context, Some(query))
    }
}
fn with_context(
    context: Option<&mut SourceContext>,
    read: impl FnOnce(&mut SourceContext) -> SourceResult<GDSDataFrame>,
) -> SourceResult<GDSDataFrame> {
    if let Some(context) = context {
        return read(context);
    }
    let mut context = SourceContext::default();
    let result = read(&mut context);
    let closed = context.close();
    match result {
        Ok(records) => closed.map(|()| records),
        Err(error) => Err(error),
    }
}
pub fn materialize_node_scan(
    provider: &Arc<dyn NodeSourceProvider>,
    request: NodeScanRequest,
    context: Option<&mut SourceContext>,
) -> SourceResult<GDSDataFrame> {
    with_context(context, |context| {
        materialize(context.scan_nodes(provider, request)?, false)
    })
}
pub fn materialize_link_scan(
    provider: &Arc<dyn LinkSourceProvider>,
    request: LinkScanRequest,
    context: Option<&mut SourceContext>,
) -> SourceResult<GDSDataFrame> {
    with_context(context, |context| {
        materialize(context.scan_links(provider, request)?, true)
    })
}
