//! FQ PhysicalRelationship, named PhysicalLink and composed with Link.
//! Adapted from Microsoft FlowQuery; MIT notice: ../node/FLOWQUERY-LICENSE.

use super::component::Link;
use crate::collections::dataframe::GDSDataFrame;
use crate::collections::dataset::base_frame::{
    source_context::SourceContext,
    source_provider::*,
    statement::Statement,
    statement_source::{materialize_link_scan, StatementSourceProvider},
    virtual_statement::VirtualStatement,
};
use std::sync::{Arc, Mutex};

pub struct PhysicalLink {
    link: Link,
    virtual_statement: Arc<Mutex<VirtualStatement>>,
    provider: Option<Arc<dyn LinkSourceProvider>>,
}
impl PhysicalLink {
    pub fn new(link: Link) -> Self {
        Self {
            link,
            virtual_statement: Arc::new(Mutex::new(VirtualStatement::default())),
            provider: None,
        }
    }
    pub fn link(&self) -> &Link {
        &self.link
    }
    pub fn link_mut(&mut self) -> &mut Link {
        &mut self.link
    }
    pub fn virtual_statement(&self) -> &Arc<Mutex<VirtualStatement>> {
        &self.virtual_statement
    }
    pub fn statement(&self) -> Option<Statement> {
        self.virtual_statement
            .lock()
            .expect("VirtualStatement")
            .statement()
            .cloned()
    }
    pub fn set_statement(&mut self, statement: Option<Statement>) {
        self.virtual_statement
            .lock()
            .expect("VirtualStatement")
            .set_statement(statement);
    }
    pub fn provider(&self) -> Option<&Arc<dyn LinkSourceProvider>> {
        self.provider.as_ref()
    }
    pub fn set_provider(
        &mut self,
        provider: Option<Arc<dyn LinkSourceProvider>>,
    ) -> SourceResult<()> {
        if let Some(provider) = &provider {
            provider.capabilities().base.validate()?;
        }
        self.provider = provider;
        Ok(())
    }
    pub fn is_static(&self) -> bool {
        self.virtual_statement
            .lock()
            .expect("VirtualStatement")
            .is_static()
    }
    pub fn set_is_static(&mut self, value: bool) {
        self.virtual_statement
            .lock()
            .expect("VirtualStatement")
            .set_is_static(value);
    }
    pub fn refresh_every_ms(&self) -> Option<u64> {
        self.virtual_statement
            .lock()
            .expect("VirtualStatement")
            .refresh_every_ms()
    }
    pub fn set_refresh_every_ms(&mut self, value: Option<u64>) {
        self.virtual_statement
            .lock()
            .expect("VirtualStatement")
            .set_refresh_every_ms(value);
    }
    pub fn invalidate_cache(&self) {
        self.virtual_statement
            .lock()
            .expect("VirtualStatement")
            .invalidate_cache();
    }
    pub fn statement_provider(&self) -> Arc<dyn LinkSourceProvider> {
        Arc::new(StatementSourceProvider::for_link(
            self.virtual_statement.clone(),
            self.link.link_type().map(str::to_owned),
        ))
    }
    pub fn data(
        &self,
        args: Option<&SourceArguments>,
        provenance: bool,
        context: Option<&mut SourceContext>,
    ) -> SourceResult<GDSDataFrame> {
        let has_statement = self
            .virtual_statement
            .lock()
            .expect("VirtualStatement")
            .statement()
            .is_some();
        if !has_statement {
            if let Some(provider) = &self.provider {
                let mut request = LinkScanRequest {
                    kind: self.link.link_type().map(str::to_owned),
                    source_label: self
                        .link
                        .source()
                        .and_then(|node| node.label().map(str::to_owned)),
                    target_label: self
                        .link
                        .target()
                        .and_then(|node| node.label().map(str::to_owned)),
                    ..LinkScanRequest::default()
                };
                request.options.args = args.cloned();
                return materialize_link_scan(provider, request, context);
            }
        }
        let signal = context.map(|context| context.signal());
        self.virtual_statement
            .lock()
            .expect("VirtualStatement")
            .data(args, provenance, signal.as_ref())
    }
}
