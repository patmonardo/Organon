//! Path's persisted objects in a BaseFrame stage.

use super::component::Path;
use crate::collections::dataframe::pl::DataType;
use crate::collections::dataset::base_frame::{plan_frame, plan_from};
use crate::collections::dataset::core::frame::{ConceptDriver, ConceptFrames, FrameError, FrameSchema};

impl ConceptDriver for Path {
    const CONCEPT: &'static str = "path";

    fn schemas() -> Vec<FrameSchema> {
        vec![FrameSchema::closed("plan", [("bytes", DataType::Binary)])]
    }

    fn to_frames(&self) -> Result<ConceptFrames, FrameError> {
        Ok(ConceptFrames::new().with("plan", plan_frame(self.plan(), Self::CONCEPT)?))
    }

    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError> {
        Self::check(frames)?;
        Ok(Self::new(plan_from(frames, Self::CONCEPT, "plan")?))
    }
}
