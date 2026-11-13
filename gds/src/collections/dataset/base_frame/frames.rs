//! The Base Frame's Concepts as frames: its drivers for the `bf` Frame.
//!
//! The Base is the triad `<GDSDataFrame, GDSLazyFrame, GDSPlan>`, and each member is its own Concept with one frame:
//!
//! | Concept | frame | what it is |
//! |---|---|---|
//! | `dataframe` | `dataframe` | the appearance itself: the table, whatever its columns |
//! | `lazyframe` | `lazyframe` | the Features' deferred computation of the source: one row, `bytes` |
//! | `plan` | `plan` | the Polars plan as lowered, with the Plan on top: one row, `bytes` |
//!
//! **Provisional.** A Polars plan is stored as Polars' own serialized bytes in a `Binary` column: exact, and opaque. How a plan should really be
//! framed (rows per node, Feature expressions as trees) is not decided; see `doc/DATASET-NEXT-STEPS.md`. Nothing else about a plan is stored (its
//! `explain` text is derived from it when wanted).
//!
//! Reading back is checking: the bytes must be a plan Polars reads, and the plan frames must be one row.

use crate::collections::dataframe::pl::DataType;
use crate::collections::dataframe::{GDSDataFrame, GDSPlan};
use crate::collections::dataset::core::frame::{ConceptDriver, ConceptFrames, FrameError, FrameSchema};
use crate::collections::dataset::core::table::Table;

/// The appearance, as the Base's `dataframe` Concept.
#[derive(Debug, Clone)]
pub struct AppearanceFrames(pub GDSDataFrame);

impl ConceptDriver for AppearanceFrames {
    const CONCEPT: &'static str = "dataframe";

    fn schemas() -> Vec<FrameSchema> {
        // Whatever columns the stage's appearance has.
        vec![FrameSchema::open("dataframe", Vec::<(String, DataType)>::new())]
    }

    fn to_frames(&self) -> Result<ConceptFrames, FrameError> {
        Ok(ConceptFrames::new().with("dataframe", self.0.clone()))
    }

    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError> {
        Self::check(frames)?;
        Ok(Self(frames.get("dataframe").expect("checked").clone()))
    }
}

/// A Polars plan as one row of bytes.
fn plan_frame(plan: &GDSPlan, concept: &str) -> Result<GDSDataFrame, FrameError> {
    let bytes = plan
        .to_bytes()
        .map_err(|e| FrameError::refused(concept, format!("the plan cannot be serialized: {e}")))?;
    Table::new(concept).bytes("bytes", &bytes).build()
}

fn plan_from(frames: &ConceptFrames, concept: &str, frame: &str) -> Result<GDSPlan, FrameError> {
    let rows = frames.rows(concept, frame)?;
    rows.one()?;
    let series = rows.frame().get_column("bytes")?;
    let bytes = series
        .binary()?
        .get(0)
        .ok_or_else(|| FrameError::refused(concept, format!("`{frame}` has no bytes")))?;
    GDSPlan::from_bytes(bytes)
        .map_err(|e| FrameError::refused(concept, format!("`{frame}` is not a plan Polars reads: {e}")))
}

/// The Features' deferred computation of the source, as the Base's `lazyframe` Concept.
#[derive(Debug, Clone)]
pub struct LazyPlanFrames(pub GDSPlan);

impl ConceptDriver for LazyPlanFrames {
    const CONCEPT: &'static str = "lazyframe";

    fn schemas() -> Vec<FrameSchema> {
        vec![FrameSchema::closed("lazyframe", [("bytes", DataType::Binary)])]
    }

    fn to_frames(&self) -> Result<ConceptFrames, FrameError> {
        Ok(ConceptFrames::new().with("lazyframe", plan_frame(&self.0, Self::CONCEPT)?))
    }

    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError> {
        Self::check(frames)?;
        Ok(Self(plan_from(frames, Self::CONCEPT, "lazyframe")?))
    }
}

/// The Polars plan as lowered, as the Base's `plan` Concept.
#[derive(Debug, Clone)]
pub struct LoweredPlanFrames(pub GDSPlan);

impl ConceptDriver for LoweredPlanFrames {
    const CONCEPT: &'static str = "plan";

    fn schemas() -> Vec<FrameSchema> {
        vec![FrameSchema::closed("plan", [("bytes", DataType::Binary)])]
    }

    fn to_frames(&self) -> Result<ConceptFrames, FrameError> {
        Ok(ConceptFrames::new().with("plan", plan_frame(&self.0, Self::CONCEPT)?))
    }

    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError> {
        Self::check(frames)?;
        Ok(Self(plan_from(frames, Self::CONCEPT, "plan")?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::pl::{DataFrame, NamedFrom, Series};
    use crate::collections::dataframe::{col, lit};
    use crate::collections::dataset::core::frame::testing::{refusal, round_trip};
    use crate::tbl_def;

    fn table() -> GDSDataFrame {
        tbl_def!((value: i64 => [1, 2, 3])).expect("table")
    }

    fn plan() -> GDSPlan {
        table()
            .lazy()
            .with_columns_exprs(vec![col("value").gt(lit(1)).alias("big")])
            .plan()
    }

    #[test]
    fn the_appearance_and_both_plans_round_trip_each_as_its_own_concept() {
        let appearance = round_trip(&AppearanceFrames(table()));
        assert_eq!(appearance.0.fingerprint(), table().fingerprint());

        let lowered = round_trip(&LoweredPlanFrames(plan()));
        assert_eq!(lowered.0.kinds(), plan().kinds());
        assert_eq!(lowered.0.to_bytes().unwrap(), plan().to_bytes().unwrap());
        // The plan reads as a plan: it runs again.
        assert_eq!(lowered.0.lazy().collect().expect("the stored plan runs").height(), 3);

        assert_eq!(round_trip(&LazyPlanFrames(plan())).0.kinds(), plan().kinds());
    }

    #[test]
    fn bytes_that_are_not_a_plan_and_a_plan_of_two_rows_are_refused_with_their_ground() {
        let garbage = DataFrame::new(
            1,
            vec![Series::new("bytes".into(), vec![b"not a plan".as_slice()]).into()],
        )
        .unwrap();
        let frames = ConceptFrames::new().with("plan", GDSDataFrame::new(garbage));
        assert!(refusal::<LoweredPlanFrames>(&frames).contains("is not a plan Polars reads"));

        let good = LoweredPlanFrames(plan()).frames().unwrap();
        let frame = good.get("plan").unwrap();
        let two = good.replacing("plan", frame.vstack(frame).unwrap());
        assert!(refusal::<LoweredPlanFrames>(&two).contains("2 rows, not one"));
        // A frame of the wrong shape is refused before anything is read.
        let wrong = good.replacing("plan", table());
        assert!(refusal::<LoweredPlanFrames>(&wrong).contains("`bytes` is missing"));
    }
}
