//! `BaseFrame`: the Base of the vertical triad, `bf + mf = lf`.
//!
//! The Base Frame is the triad `<GDSDataFrame, GDSLazyFrame, GDSPlan>` as one value: what appeared,
//! the deferred computation that the admitted Features made of the source, and the Polars plan as
//! lowered with the Plan on top. The DataFrame is the appearance; the other two are how it came to
//! be, kept as plans so they can be written down, read back and run again. A frame with no history
//! is a Base too: its lazy frame and plan are a scan of itself.
//!
//! The Dataset is the client around a Base (identity, profile, artifacts); the MetaFrame lowers
//! onto one (`MetaFrameMaterialization::base`); `.frame/bf/` persists one stage of it; and
//! `LogicFrame<D = BaseFrame, M = MetaFrame>` takes it as the appearance of its Dyad.

use std::fmt;

use crate::collections::dataframe::{GDSDataFrame, GDSLazyFrame, GDSPlan};

/// One stage of the Base: `<GDSDataFrame, GDSLazyFrame, GDSPlan>`.
#[derive(Clone)]
pub struct BaseFrame {
    dataframe: GDSDataFrame,
    lazyframe: GDSLazyFrame,
    plan: GDSPlan,
}

impl BaseFrame {
    pub fn new(dataframe: GDSDataFrame, lazyframe: GDSLazyFrame, plan: GDSPlan) -> Self {
        Self {
            dataframe,
            lazyframe,
            plan,
        }
    }

    /// A Base with no history: the lazy frame and the plan are a scan of the frame itself.
    pub fn of(dataframe: GDSDataFrame) -> Self {
        let lazyframe = dataframe.lazy();
        let plan = lazyframe.plan();
        Self {
            dataframe,
            lazyframe,
            plan,
        }
    }

    /// What appeared.
    pub fn dataframe(&self) -> &GDSDataFrame {
        &self.dataframe
    }

    pub fn into_dataframe(self) -> GDSDataFrame {
        self.dataframe
    }

    /// The deferred computation the admitted Features made of the source, before the Plan.
    pub fn lazyframe(&self) -> &GDSLazyFrame {
        &self.lazyframe
    }

    /// The Polars plan as lowered: the admitted Features, then the Plan.
    pub fn plan(&self) -> &GDSPlan {
        &self.plan
    }

    pub fn row_count(&self) -> usize {
        self.dataframe.row_count()
    }

    pub fn column_names(&self) -> Vec<String> {
        self.dataframe.column_names()
    }

    pub fn fingerprint(&self) -> String {
        self.dataframe.fingerprint()
    }
}

impl fmt::Debug for BaseFrame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BaseFrame")
            .field("rows", &self.dataframe.row_count())
            .field("columns", &self.dataframe.column_names())
            .field("lazyframe", &self.lazyframe.plan().kinds())
            .field("plan", &self.plan.kinds())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tbl_def;

    #[test]
    fn a_frame_with_no_history_is_a_base_scanning_itself() {
        let table = tbl_def!((value: i64 => [1, 2, 3])).expect("table");
        let base = BaseFrame::of(table.clone());
        assert_eq!(base.row_count(), 3);
        assert_eq!(base.column_names(), vec!["value".to_string()]);
        assert_eq!(base.fingerprint(), table.fingerprint());
        let rerun = base.plan().lazy().collect().expect("the plan runs again");
        assert_eq!(GDSDataFrame::new(rerun).fingerprint(), base.fingerprint());
    }
}
