//! Node's persisted objects in a BaseFrame stage.
//!
//! | Frame | Contents |
//! |---|---|
//! | `properties` | The NodeColumn property table, with the columns produced by the stage. |

use super::component::Node;
use crate::collections::dataset::core::idea::{Moment, Triad};
use crate::collections::dataframe::pl::DataType;
use crate::collections::dataset::core::frame::{
    ConceptDriver, ConceptFrames, FrameError, FrameSchema,
};

const PROPERTIES: &str = "properties";

impl ConceptDriver for Node {
    const COMPONENT: &'static str = "node";
    const MOMENTS: Option<Triad<Moment>> = Some(Triad {
        a: Moment::new("Which properties describe a Node?", &[PROPERTIES]),
        u: Moment::new("Which values occur on this row?", &[PROPERTIES]),
        m: Moment::new("Which other rows match these property values?", &[PROPERTIES]),
    });

    fn schemas() -> Vec<FrameSchema> {
        vec![FrameSchema::open(
            PROPERTIES,
            Vec::<(String, DataType)>::new(),
        )]
    }

    fn to_frames(&self) -> Result<ConceptFrames, FrameError> {
        Ok(ConceptFrames::new().with(PROPERTIES, self.dataframe().clone()))
    }

    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError> {
        Self::check(frames)?;
        Ok(Self::new(frames.get(PROPERTIES).expect("checked").clone()))
    }
}
