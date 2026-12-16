//! GraphFrame plugins.

mod gql;
pub mod graph_feature_grammar;

pub use graph_feature_grammar::*;

use crate::collections::dataset::core::{bus::ConceptEnvelope, DatasetOrb};
use crate::types::graph_store::DefaultGraphStore;
use serde_json::{Map, Value};

/// A graph-backed Oculus Component. Prepare must check inputs without accessing
/// graph rows. The Task binds the checked call to its current graph snapshot.
pub(crate) struct GraphWorkflow {
    pub name: &'static str,
    pub output: &'static str,
    pub prepare: fn(&Map<String, Value>) -> Result<Box<dyn PreparedWorkflow>, String>,
}

pub(crate) trait PreparedWorkflow {
    fn bind(
        &self,
        store: &DefaultGraphStore,
        world: &mut Option<DatasetOrb>,
    ) -> Result<ConceptEnvelope, String>;
    fn result(&self, dataset: &DatasetOrb) -> Result<Value, String>;
}

pub(crate) static GRAPH_WORKFLOWS: &[GraphWorkflow] = &[gql::WORKFLOW_SPEC];
