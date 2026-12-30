//! Project the Dataset's own Concept graph into a GraphStore for analytics.

use super::{GraphFrame, GraphFrameError};
use crate::collections::dataset::core::folder::FrameFolder;
use crate::types::graph_store::GraphSnapshotIdentity;

impl GraphFrame {
    /// The saved stage, its Frames, Components, local moments and Object Frames.
    /// A MetaFrame stage contributes two Frames and a LogicFrame stage three.
    pub fn from_dataset_stage(
        folder: &FrameFolder,
        stage: usize,
        identity: GraphSnapshotIdentity,
    ) -> Result<Self, GraphFrameError> {
        let sources = folder.concept_graph(stage)?.sources();
        Self::from_store(sources.collect_graph_store(identity)?.store())
    }
}
