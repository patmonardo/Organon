//! `BaseFrame`: the Base of the vertical triad, `bf + mf = lf`.
//!
//! BaseFrame is the Learning view of Node, Link, and Path. Node holds the DataFrame appearance,
//! Link holds the deferred Feature computation, and Path holds the lowered execution plan.
//! A Base with no history uses a scan of its Node appearance for both plans.
//!
//! The Dataset is the client around a Base (identity, profile, artifacts); MetaFrame and Plan
//! supply the result (`MetaFrameMaterialization::base`); `.frame/bf/` persists one stage of it; and
//! `LogicFrame<BF = BaseFrame, MF = MetaFrame>` takes it as the appearance of its Dyad.

use std::fmt;

use crate::collections::dataframe::pl::PolarsResult;
use crate::collections::dataframe::{GDSDataFrame, GDSLazyFrame, GDSPlan};
use crate::collections::dataset::link::component::Link;
use crate::collections::dataset::link::data::LinkData;
use crate::collections::dataset::node::component::Node;
use crate::collections::dataset::path::component::Path;

/// A stage's DataFrame appearance with the computation and plan needed for replay.
#[derive(Clone)]
pub struct BaseFrame {
    node: Node,
    link: Link,
    path: Path,
}

impl BaseFrame {
    /// Realize a pattern through the stage Components: Link owns deferred
    /// computation, Path retains its plan, and Node holds its collected result.
    pub fn match_pattern(
        pattern: &super::gql_ir::AstNode,
        sources: &super::graph_source::GraphSources,
    ) -> Result<Self, super::gql_match::MatchError> {
        let link = Link::match_pattern(pattern, sources)?;
        let path = Path::from_link(&link);
        let node = path.collect()?;
        Ok(Self::from_components(node, link, path))
    }
    pub fn new(dataframe: GDSDataFrame, lazyframe: GDSLazyFrame, plan: GDSPlan) -> Self {
        Self::from_components(Node::new(dataframe), Link::new(lazyframe), Path::new(plan))
    }

    pub(crate) fn from_components(node: Node, link: Link, path: Path) -> Self {
        Self { node, link, path }
    }

    /// A Base with no history: the lazy frame and the plan are a scan of the frame itself.
    pub fn of(dataframe: GDSDataFrame) -> Self {
        let node = Node::new(dataframe);
        let link = Link::scan(&node);
        let path = Path::from_link(&link);
        Self::from_components(node, link, path)
    }

    pub fn node(&self) -> &Node {
        &self.node
    }

    pub fn link(&self) -> &Link {
        &self.link
    }

    pub(crate) fn materialize_link_column(&mut self) -> PolarsResult<()> {
        if self.link.column().is_none() {
            let column = self.link.collect_column()?;
            self.link.set_data(Some(LinkData::from_column(column)));
        }
        Ok(())
    }

    pub(crate) fn add_walk(
        &mut self,
        walk: crate::collections::dataset::path::walk::PathWalk,
    ) -> Result<(), crate::collections::dataset::core::frame::FrameError> {
        self.path.add_walk(walk)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// What appeared.
    pub fn dataframe(&self) -> &GDSDataFrame {
        self.node().dataframe()
    }

    pub fn into_dataframe(self) -> GDSDataFrame {
        self.node.into_dataframe()
    }

    /// The deferred computation the admitted Features made of the source, before the Plan.
    pub fn lazyframe(&self) -> &GDSLazyFrame {
        self.link().lazyframe()
    }

    /// The Polars plan as lowered: the admitted Features, then the Plan.
    pub fn plan(&self) -> &GDSPlan {
        self.path().plan()
    }

    pub fn row_count(&self) -> usize {
        self.node().row_count()
    }

    pub fn column_names(&self) -> Vec<String> {
        self.node().column_names()
    }

    pub fn fingerprint(&self) -> String {
        self.node().fingerprint()
    }
}

impl fmt::Debug for BaseFrame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BaseFrame")
            .field("rows", &self.row_count())
            .field("columns", &self.column_names())
            .field("lazyframe", &self.lazyframe().plan().kinds())
            .field("plan", &self.plan().kinds())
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
