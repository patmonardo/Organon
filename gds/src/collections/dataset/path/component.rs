//! BaseFrame's Path Component.

use crate::collections::dataframe::pl::PolarsResult;
use crate::collections::dataframe::{GDSDataFrame, GDSIrPlan, GDSPlan};
use crate::collections::dataset::link::component::Link;
use crate::collections::dataset::node::component::Node;

/// Owns the lowered execution plan of a BaseFrame stage.
#[derive(Clone)]
pub struct Path {
    plan: GDSPlan,
}

impl Path {
    pub(crate) fn new(plan: GDSPlan) -> Self {
        Self { plan }
    }

    pub(crate) fn from_link(link: &Link) -> Self {
        Self::new(link.lazyframe().plan())
    }

    /// Execute the lowered plan and return the Node that appeared.
    pub(crate) fn collect(&self) -> PolarsResult<Node> {
        self.plan
            .lazy()
            .collect()
            .map(GDSDataFrame::new)
            .map(Node::new)
    }

    pub(crate) fn optimized(&self) -> PolarsResult<GDSIrPlan> {
        self.plan.optimized()
    }

    pub fn plan(&self) -> &GDSPlan {
        &self.plan
    }

    pub(crate) fn into_plan(self) -> GDSPlan {
        self.plan
    }
}
