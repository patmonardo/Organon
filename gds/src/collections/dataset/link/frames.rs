//! Link's persisted objects in a BaseFrame stage.

use super::component::Link;
use crate::collections::dataframe::pl::DataType;
use crate::collections::dataset::base_frame::{plan_frame, plan_from};
use crate::collections::dataset::core::frame::{ConceptDriver, ConceptFrames, FrameError, FrameSchema};

impl ConceptDriver for Link {
    const CONCEPT: &'static str = "lazyframe";

    fn schemas() -> Vec<FrameSchema> {
        vec![FrameSchema::closed("lazyframe", [("bytes", DataType::Binary)])]
    }

    fn to_frames(&self) -> Result<ConceptFrames, FrameError> {
        Ok(ConceptFrames::new().with("lazyframe", plan_frame(&self.lazyframe().plan(), Self::CONCEPT)?))
    }

    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError> {
        Self::check(frames)?;
        Ok(Self::new(plan_from(frames, Self::CONCEPT, "lazyframe")?.lazy()))
    }
}
