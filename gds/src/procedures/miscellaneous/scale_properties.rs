//! ScaleProperties procedure component.
//!
//! Wires the algorithm storage/computation runtimes (multi-property, configurable scaler)
//! and exposes stream/stats surfaces. Mutate/write are intentionally unimplemented.

use crate::algo::algorithms::Result;
use crate::algo::algorithms::{ConfigValidator, WriteResult};
use crate::algo::scale_properties::{
    ScalePropertiesComputationRuntime, ScalePropertiesConfig, ScalePropertiesMutationSummary,
    ScalePropertiesResult, ScalePropertiesScaler, ScalePropertiesStats,
    ScalePropertiesStorageRuntime, ScalePropertiesStreamRow, ScalePropertiesWriteSummary,
};
use crate::collections::backends::vec::VecDoubleArray;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::projection::NodeLabel;
use crate::task::concurrency::TerminationFlag;
use crate::task::memory::MemoryRange;
use crate::task::progress::{TaskProgressTracker, Tasks};
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStoreRead;
use crate::types::prelude::DefaultGraphStore;
use crate::types::properties::node::DefaultDoubleArrayNodePropertyValues;
use crate::types::properties::node::NodePropertyValues;
use std::collections::HashSet;
use std::sync::Arc;
#[derive(Debug, Clone)]
pub struct ScalePropertiesMutateResult {
    pub summary: ScalePropertiesMutationSummary,
    pub updated_store: Arc<DefaultGraphStore>,
}

/// ScaleProperties procedure facade (multi-property, configurable scaler).
pub struct ScalePropertiesFacade<Store: GraphStoreRead + ?Sized = DefaultGraphStore> {
    graph_store: Arc<Store>,
    node_properties: Vec<String>,
    scaler: ScalePropertiesScaler,
    concurrency: usize,
}

impl<Store: GraphStoreRead + ?Sized> ScalePropertiesFacade<Store> {
    pub fn new(graph_store: Arc<Store>) -> Self {
        Self {
            graph_store,
            node_properties: Vec::new(),
            scaler: ScalePropertiesScaler::MinMax,
            concurrency: 4,
        }
    }

    /// Set node properties to scale. Array properties will be flattened.
    pub fn node_properties(mut self, props: Vec<String>) -> Self {
        self.node_properties = props;
        self
    }

    /// Select scaler variant.
    pub fn scaler(mut self, scaler: ScalePropertiesScaler) -> Self {
        self.scaler = scaler;
        self
    }

    /// Concurrency hint for stats/scaling.
    pub fn concurrency(mut self, concurrency: usize) -> Self {
        self.concurrency = concurrency;
        self
    }

    fn validate(&self) -> Result<()> {
        self.config().validate()
    }

    fn config(&self) -> ScalePropertiesConfig {
        ScalePropertiesConfig {
            node_properties: self.node_properties.clone(),
            scaler: self.scaler.clone(),
            concurrency: self.concurrency,
        }
    }

    fn compute(&self) -> Result<ScalePropertiesResult> {
        let config = self.config();
        let mut computation = ScalePropertiesComputationRuntime::new();
        let storage = ScalePropertiesStorageRuntime::new();
        let termination = TerminationFlag::running_true();
        let mut progress_tracker = TaskProgressTracker::with_concurrency(
            Tasks::leaf_with_volume("scale_properties".to_string(), 0),
            config.concurrency,
        );

        storage.compute_with_controls(
            self.graph_store.as_ref(),
            &config,
            &mut computation,
            &termination,
            &mut progress_tracker,
        )
    }

    pub fn stream(&self) -> Result<Box<dyn Iterator<Item = ScalePropertiesStreamRow>>> {
        let result = self.compute()?;
        let iter = result
            .scaled_properties
            .into_iter()
            .enumerate()
            .map(|(node_id, values)| ScalePropertiesStreamRow {
                node_id: node_id as u64,
                values,
            });
        Ok(Box::new(iter))
    }

    pub fn stream_mapped(
        &self,
    ) -> Result<Box<dyn Iterator<Item = ScalePropertiesStreamRow<MappedNodeId>>>> {
        Ok(Box::new(self.stream()?.map(|row| {
            ScalePropertiesStreamRow {
                node_id: MappedNodeId::new(row.node_id),
                values: row.values,
            }
        })))
    }

    pub fn stats(&self) -> Result<ScalePropertiesStats> {
        let result = self.compute()?;
        Ok(ScalePropertiesStats {
            scaler: format!("{:?}", self.scaler),
            stats: result.scaler_statistics,
        })
    }

    pub fn estimate_memory(&self) -> MemoryRange {
        // Rough estimate: scaled values + stats overhead + concurrency cushion.
        let node_count = self.graph_store.node_count();
        let approx_dimension = 128usize.max(self.node_properties.len());
        let scaled = node_count * approx_dimension * std::mem::size_of::<f64>();
        let stats_overhead = 128 * 1024;
        let concurrency_overhead = self.concurrency * 8 * 1024;
        let total = scaled + stats_overhead + concurrency_overhead;
        MemoryRange::of_range(total, total + total / 4)
    }
}

impl ScalePropertiesFacade<DefaultGraphStore> {
    pub fn mutate(&self, property_name: &str) -> Result<ScalePropertiesMutateResult> {
        self.validate()?;
        ConfigValidator::non_empty_string(property_name, "property_name")?;

        let start_time = std::time::Instant::now();
        let result = self.compute()?;

        let node_count = result.scaled_properties.len();
        let mut data: Vec<Option<Vec<f64>>> = Vec::with_capacity(node_count);
        for row in result.scaled_properties {
            data.push(Some(row));
        }

        let backend = VecDoubleArray::from(data);
        let values = DefaultDoubleArrayNodePropertyValues::<VecDoubleArray>::from_collection(
            backend, node_count,
        );
        let values: Arc<dyn NodePropertyValues> = Arc::new(values);

        let mut new_store = self.graph_store.as_ref().clone();
        let labels: HashSet<NodeLabel> = new_store.node_labels();
        crate::types::prelude::GraphStore::add_node_property(
            &mut new_store,
            labels,
            property_name.to_string(),
            values,
        )
        .map_err(|e| {
            AlgorithmError::Execution(format!(
                "scaleProperties mutate failed to add property: {e}"
            ))
        })?;

        let nodes_updated = node_count as u64;
        let summary = ScalePropertiesMutationSummary {
            nodes_updated,
            property_name: property_name.to_string(),
            execution_time_ms: start_time.elapsed().as_millis() as u64,
        };
        Ok(ScalePropertiesMutateResult {
            summary,
            updated_store: Arc::new(new_store),
        })
    }

    pub fn write(&self, property_name: &str) -> Result<WriteResult> {
        self.validate()?;
        ConfigValidator::non_empty_string(property_name, "property_name")?;

        let start_time = std::time::Instant::now();
        let result = self.compute()?;
        let nodes_written = result.scaled_properties.len() as u64;

        let summary = ScalePropertiesWriteSummary {
            nodes_written,
            property_name: property_name.to_string(),
            execution_time_ms: start_time.elapsed().as_millis() as u64,
        };
        Ok(WriteResult::new(
            summary.nodes_written,
            summary.property_name,
            std::time::Duration::from_millis(summary.execution_time_ms),
        ))
    }
}
