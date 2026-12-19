//! Check a deferred computation before collection, independently of Dataset.

use super::{pl::PolarsError, GDSDataFrame, GDSIrPlan, GDSLazyFrame, GDSPlan};

#[derive(Debug, thiserror::Error)]
pub enum DataFramePlanError {
    #[error(transparent)]
    Polars(#[from] PolarsError),
    #[error("optimization changed the output schema")]
    SchemaChanged,
    #[error("collected DataFrame differs from the prepared output schema")]
    OutputSchemaChanged,
}

/// The authored plan, both IR views and the configured LazyFrame for execution.
/// The IR views are inspection snapshots. Polars still plans the actual collect.
pub struct PreparedDataFramePlan {
    lazy: GDSLazyFrame,
    plan: GDSPlan,
    resolved: GDSIrPlan,
    optimized: GDSIrPlan,
}

impl GDSLazyFrame {
    /// Resolve and optimize without collecting rows. Use the same settings
    /// for both inspections and execution, including any disabled rewrites.
    pub fn prepare(self) -> Result<PreparedDataFramePlan, DataFramePlanError> {
        let resolved = GDSIrPlan::resolve(self.lazyframe().clone())?;
        let optimized = GDSIrPlan::optimize(self.lazyframe().clone())?;
        if resolved.schema() != optimized.schema() {
            return Err(DataFramePlanError::SchemaChanged);
        }
        Ok(PreparedDataFramePlan {
            plan: self.plan(),
            lazy: self,
            resolved,
            optimized,
        })
    }
}

impl PreparedDataFramePlan {
    pub fn lazyframe(&self) -> &GDSLazyFrame {
        &self.lazy
    }

    pub fn into_lazyframe(self) -> GDSLazyFrame {
        self.lazy
    }

    pub fn plan(&self) -> &GDSPlan {
        &self.plan
    }

    pub fn resolved(&self) -> &GDSIrPlan {
        &self.resolved
    }

    pub fn optimized(&self) -> &GDSIrPlan {
        &self.optimized
    }

    /// Collect the configured computation and check the actual output schema.
    pub fn collect_frame(self) -> Result<GDSDataFrame, DataFramePlanError> {
        let expected = self.resolved.schema();
        let frame = self.into_lazyframe().collect_frame()?;
        if frame.dataframe().schema() != &expected {
            return Err(DataFramePlanError::OutputSchemaChanged);
        }
        Ok(frame)
    }
}
