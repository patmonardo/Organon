//! Eager GraphFrame commands. Constructors and transformations return frames.
//! The application selects and publishes named graphs outside this DSL.
pub mod configs;
mod mutate;
mod projection;
pub mod results;
mod snapshot;
mod stream;
#[cfg(test)]
mod tests;
mod write;

use super::GraphFrame;
use crate::types::graph_store::{DefaultGraphStore, GraphViewSpec};
pub use snapshot::GraphSnapshotError;
use std::sync::Arc;

impl GraphFrame {
    // A projection of some relationship types must never replace the entire graph.
    fn whole_store(&self) -> Result<&DefaultGraphStore, String> {
        let view = self.view_spec();
        if !view.relationship_types().is_empty()
            || !view.relationship_property_selectors().is_empty()
            || view.orientation() != GraphViewSpec::new().orientation()
        {
            return Err("This command requires the whole graph".into());
        }
        Ok(self.store().as_ref())
    }

    fn successor(&self, store: DefaultGraphStore) -> Result<Self, String> {
        let mut result = Self::from_store(Arc::new(store)).map_err(|e| e.to_string())?;
        result.instrumentation = self.instrumentation.clone();
        Ok(result)
    }
}
