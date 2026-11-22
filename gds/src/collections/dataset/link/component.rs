//! BaseFrame's Link Component.

use crate::collections::dataframe::GDSLazyFrame;
use crate::collections::dataset::node::component::Node;

/// Owns the deferred Feature computation of a BaseFrame stage.
#[derive(Clone)]
pub struct Link {
    lazyframe: GDSLazyFrame,
}

impl Link {
    pub(crate) fn new(lazyframe: GDSLazyFrame) -> Self {
        Self { lazyframe }
    }

    pub(crate) fn scan(node: &Node) -> Self {
        Self::new(node.dataframe().lazy())
    }

    pub fn lazyframe(&self) -> &GDSLazyFrame {
        &self.lazyframe
    }

    pub(crate) fn into_lazyframe(self) -> GDSLazyFrame {
        self.lazyframe
    }
}
