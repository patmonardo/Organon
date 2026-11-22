//! Node's persisted objects in a BaseFrame stage.

use super::component::Node;
use crate::collections::dataframe::pl::DataType;
use crate::collections::dataset::core::frame::{ConceptDriver, ConceptFrames, FrameError, FrameSchema};

impl ConceptDriver for Node {
    const CONCEPT: &'static str = "dataframe";

    fn schemas() -> Vec<FrameSchema> {
        // Whatever columns the stage's appearance has.
        vec![FrameSchema::open("dataframe", Vec::<(String, DataType)>::new())]
    }

    fn to_frames(&self) -> Result<ConceptFrames, FrameError> {
        Ok(ConceptFrames::new().with("dataframe", self.dataframe().clone()))
    }

    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError> {
        Self::check(frames)?;
        Ok(Self::new(frames.get("dataframe").expect("checked").clone()))
    }
}
