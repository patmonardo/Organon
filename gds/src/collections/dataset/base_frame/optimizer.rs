//! Base-side preparation of a MetaFrame Plan for DataFrame execution.
//!
//! Admission and inference remain the responsibility of MetaFrame's Plan.
//! This entry point accepts a strictly lowerable Plan, resolves its Polars
//! representation and exposes the optimizer's IR without collecting data.

use crate::collections::dataframe::{
    DataFramePlanError, GDSIrPlan, GDSLazyFrame, GDSPlan, PreparedDataFramePlan,
};
use crate::collections::dataset::plan::{Plan, PlanError};

use super::BaseFrame;

/// A Dataset Plan lowered by BaseFrame and prepared by the DataFrame DSL.
pub struct BaseFramePlan(PreparedDataFramePlan);

#[derive(Debug, thiserror::Error)]
pub enum BaseFramePlanError {
    #[error(transparent)]
    Lower(#[from] PlanError),
    #[error("DataFrame plan resolution or optimization failed: {0}")]
    DataFrame(#[from] crate::collections::dataframe::pl::PolarsError),
    #[error("optimization changed the output schema")]
    SchemaChanged,
}

impl BaseFramePlan {
    /// Lower onto the supplied input, which may already contain admitted Features.
    pub fn lower(plan: &Plan, input: GDSLazyFrame) -> Result<Self, BaseFramePlanError> {
        let prepared = plan.lower(input)?.prepare().map_err(|error| match error {
            DataFramePlanError::Polars(source) => BaseFramePlanError::DataFrame(source),
            DataFramePlanError::SchemaChanged | DataFramePlanError::OutputSchemaChanged => {
                BaseFramePlanError::SchemaChanged
            }
        })?;
        Ok(Self(prepared))
    }

    pub fn into_prepared(self) -> PreparedDataFramePlan {
        self.0
    }

    pub fn lazyframe(&self) -> &GDSLazyFrame {
        self.0.lazyframe()
    }
    pub fn into_lazyframe(self) -> GDSLazyFrame {
        self.0.into_lazyframe()
    }
    pub fn plan(&self) -> &GDSPlan {
        self.0.plan()
    }
    pub fn resolved(&self) -> &GDSIrPlan {
        self.0.resolved()
    }
    pub fn optimized(&self) -> &GDSIrPlan {
        self.0.optimized()
    }
}

impl BaseFrame {
    /// Prepare a Plan over this Base's current DataFrame appearance.
    pub fn prepare_plan(&self, plan: &Plan) -> Result<BaseFramePlan, BaseFramePlanError> {
        BaseFramePlan::lower(plan, self.dataframe().lazy())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::{col, lit};
    use crate::tbl_def;

    #[test]
    fn lowering_preserves_results_and_exposes_polars_optimization() {
        let table = tbl_def!((value: i64 => [1, 2, 3])).unwrap();
        let base = BaseFrame::of(table);
        let plan = Plan::from_var("source")
            .filter(col("value").gt(lit(1_i64)))
            .project(["value"]);
        let prepared = base.prepare_plan(&plan).unwrap();
        assert_eq!(
            prepared.plan().kinds(),
            ["Select", "Filter", "DataFrameScan"]
        );
        assert_eq!(prepared.resolved().schema(), prepared.optimized().schema());
        let actual = prepared.into_prepared().collect_frame().unwrap();
        let expected = tbl_def!((value: i64 => [2, 3])).unwrap();
        assert_eq!(actual.fingerprint(), expected.fingerprint());
    }

    #[test]
    fn unresolved_inference_is_refused_before_execution() {
        let base = BaseFrame::of(tbl_def!((value: i64 => [1])).unwrap());
        let plan = Plan::from_var("source").infer_subsort("value", "sort", "out");
        assert!(matches!(
            base.prepare_plan(&plan),
            Err(BaseFramePlanError::Lower(_))
        ));
    }

    #[test]
    fn invalid_column_is_rejected_during_preparation() {
        let base = BaseFrame::of(tbl_def!((value: i64 => [1])).unwrap());
        let plan = Plan::from_var("source").project(["missing"]);
        assert!(matches!(
            base.prepare_plan(&plan),
            Err(BaseFramePlanError::DataFrame(_))
        ));
    }
}
