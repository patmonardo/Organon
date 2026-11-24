//! FlowQuery DefaultGraph: a default or named graph binding over a backend.
//! Adapted from Microsoft FlowQuery; MIT notice: ../node/FLOWQUERY-LICENSE.
//! Our backend is Polars. This adapter owns no separate graph store.

use super::polars_source::PolarsSourceProvider;
use super::{
    graph_source::{GraphSources, LinkSource, NodeSource},
    source_provider::*,
};
use crate::collections::dataframe::{lit, pl::DataType};
use std::sync::Arc;

pub const DEFAULT_GRAPH: &str = "default";
pub const VIRTUAL_NAMESPACE: &str = "virtual";
#[derive(Clone)]
pub struct DefaultGraph {
    graph_name: String,
    sources: GraphSources,
    provider: Arc<PolarsSourceProvider>,
}
impl DefaultGraph {
    pub fn new(graph_name: impl Into<String>, sources: GraphSources) -> SourceResult<Self> {
        let graph_name = graph_name.into();
        if graph_name.is_empty() || graph_name == VIRTUAL_NAMESPACE {
            return Err(SourceError::Capability(
                "graph name is empty or reserved as virtual".into(),
            ));
        }
        let mut links = sources.links.scan();
        if links.collect_schema()?.get("kind") != Some(&DataType::String) {
            return Err(SourceError::Response(
                "a bound graph requires a string Link kind column".into(),
            ));
        }
        let sources = GraphSources::new(
            NodeSource::from_lazy(
                sources
                    .nodes
                    .scan()
                    .with_columns_exprs(vec![lit(graph_name.clone()).alias("_graph")]),
            )?,
            LinkSource::from_lazy(
                links.with_columns_exprs(vec![lit(graph_name.clone()).alias("_graph")]),
            )?,
        );
        let provider = Arc::new(PolarsSourceProvider::for_graph(
            format!("graph {graph_name}"),
            sources.clone(),
        ));
        Ok(Self {
            graph_name,
            sources,
            provider,
        })
    }
    pub fn graph_name(&self) -> &str {
        &self.graph_name
    }
    pub fn is_default(&self) -> bool {
        self.graph_name == DEFAULT_GRAPH
    }
    pub fn graph_sources(&self) -> &GraphSources {
        &self.sources
    }
    pub fn node_provider(&self) -> Arc<dyn NodeSourceProvider> {
        self.provider.clone()
    }
    pub fn link_provider(&self) -> Arc<dyn LinkSourceProvider> {
        self.provider.clone()
    }
    pub fn writable(&self) -> bool {
        false
    }
    pub fn transactional(&self) -> bool {
        false
    }
}
