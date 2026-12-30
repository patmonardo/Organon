//! Link's persisted objects in a BaseFrame stage.
//!
//! | Frame | Contents |
//! |---|---|
//! | `computation` | The deferred Polars computation serialized in a binary `bytes` column. |
//! | `properties` | The property table of a materialized LinkColumn, when present. |

use super::{component::Link, data::LinkData, object::LinkColumn};
use crate::collections::dataset::core::idea::{Moment, Triad};
use crate::collections::dataframe::pl::DataType;
use crate::collections::dataset::base_frame::{plan_frame, plan_from};
use crate::collections::dataset::core::frame::{
    ConceptDriver, ConceptFrames, FrameError, FrameSchema,
};

const COMPUTATION: &str = "computation";
const PROPERTIES: &str = "properties";

impl ConceptDriver for Link {
    const COMPONENT: &'static str = "link";
    const MOMENTS: Option<Triad<Moment>> = Some(Triad {
        a: Moment::new("What computation defines this Link?", &[COMPUTATION]),
        u: Moment::new("Which endpoints does each materialized Link connect?", &[PROPERTIES]),
        m: Moment::new(
            "Which Nodes can a traversal reach through these Links?",
            &[COMPUTATION, PROPERTIES],
        ),
    });

    fn schemas() -> Vec<FrameSchema> {
        vec![FrameSchema::closed(
            COMPUTATION,
            [("bytes", DataType::Binary)],
        )]
    }

    fn optional_schemas() -> Vec<FrameSchema> {
        vec![FrameSchema::open(
            PROPERTIES,
            [
                ("id", DataType::String),
                ("source", DataType::String),
                ("target", DataType::String),
            ],
        )]
    }

    fn to_frames(&self) -> Result<ConceptFrames, FrameError> {
        let mut frames = ConceptFrames::new().with(
            COMPUTATION,
            plan_frame(&self.lazyframe().plan(), Self::COMPONENT)?,
        );
        if let Some(column) = self.column() {
            frames = frames.with(PROPERTIES, column.dataframe().clone());
        }
        Ok(frames)
    }

    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError> {
        Self::check(frames)?;
        let mut link = Self::new(plan_from(frames, Self::COMPONENT, COMPUTATION)?.lazy());
        if let Some(table) = frames.get(PROPERTIES) {
            let column = LinkColumn::from_dataframe(table.clone())
                .map_err(|error| FrameError::refused(Self::COMPONENT, error.to_string()))?;
            link.set_data(Some(LinkData::from_column(column)));
        }
        Ok(link)
    }
}
