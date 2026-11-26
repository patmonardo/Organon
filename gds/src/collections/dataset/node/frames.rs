//! Node's persisted objects in a BaseFrame stage.
//!
//! | Frame | Contents |
//! |---|---|
//! | `dataframe` | The realized appearance, with the columns produced by the stage. |

use super::component::Node;
use crate::collections::dataframe::pl::DataType;
use crate::collections::dataset::core::frame::{
    ConceptDriver, ConceptFrames, FrameError, FrameSchema,
};

const DATAFRAME: &str = "dataframe";

impl ConceptDriver for Node {
    const CONCEPT: &'static str = "node";

    fn schemas() -> Vec<FrameSchema> {
        // Whatever columns the stage's appearance has.
        vec![FrameSchema::open(
            DATAFRAME,
            Vec::<(String, DataType)>::new(),
        )]
    }

    fn to_frames(&self) -> Result<ConceptFrames, FrameError> {
        Ok(ConceptFrames::new().with(DATAFRAME, self.dataframe().clone()))
    }

    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError> {
        Self::check(frames)?;
        Ok(Self::new(frames.get(DATAFRAME).expect("checked").clone()))
    }
}
