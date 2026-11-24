//! FQ PhysicalNode, composed with our Node Component and VirtualStatement.
//! Adapted from Microsoft FlowQuery; MIT notice: FLOWQUERY-LICENSE.

use super::component::Node;
use crate::collections::dataframe::GDSDataFrame;
use crate::collections::dataset::base_frame::{
    source_context::SourceContext,
    source_provider::*,
    statement::Statement,
    statement_source::{materialize_node_scan, StatementSourceProvider},
    virtual_statement::VirtualStatement,
};
use std::sync::{Arc, Mutex};

pub struct PhysicalNode {
    node: Node,
    virtual_statement: Arc<Mutex<VirtualStatement>>,
    provider: Option<Arc<dyn NodeSourceProvider>>,
}
impl PhysicalNode {
    pub fn new(node: Node) -> Self {
        Self {
            node,
            virtual_statement: Arc::new(Mutex::new(VirtualStatement::default())),
            provider: None,
        }
    }
    pub fn node(&self) -> &Node {
        &self.node
    }
    pub fn node_mut(&mut self) -> &mut Node {
        &mut self.node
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
    pub fn provider(&self) -> Option<&Arc<dyn NodeSourceProvider>> {
        self.provider.as_ref()
    }
    pub fn set_provider(
        &mut self,
        provider: Option<Arc<dyn NodeSourceProvider>>,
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
    pub fn statement_provider(&self) -> Arc<dyn NodeSourceProvider> {
        Arc::new(StatementSourceProvider::for_node(
            self.virtual_statement.clone(),
            self.node.label().map(str::to_owned),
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
                let mut request = NodeScanRequest {
                    label: self.node.label().map(str::to_owned),
                    ..NodeScanRequest::default()
                };
                request.options.args = args.cloned();
                return materialize_node_scan(provider, request, context);
            }
        }
        let signal = context.map(|context| context.signal());
        self.virtual_statement
            .lock()
            .expect("VirtualStatement")
            .data(args, provenance, signal.as_ref())
    }
}
