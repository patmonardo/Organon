//! Shared serialization for DataFrame execution plans.

use crate::collections::dataframe::{GDSDataFrame, GDSPlan};
use crate::collections::dataset::core::frame::{ConceptFrames, FrameError};
use crate::collections::dataset::core::table::Table;

/// A Polars plan as one row of bytes.
pub(crate) fn plan_frame(plan: &GDSPlan, concept: &str) -> Result<GDSDataFrame, FrameError> {
    let bytes = plan
        .to_bytes()
        .map_err(|e| FrameError::refused(concept, format!("the plan cannot be serialized: {e}")))?;
    Table::new(concept).bytes("bytes", &bytes).build()
}

pub(crate) fn plan_from(frames: &ConceptFrames, concept: &str, frame: &str) -> Result<GDSPlan, FrameError> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataset::core::frame::ConceptDriver;
    use crate::collections::dataset::link::component::Link;
    use crate::collections::dataset::node::component::Node;
    use crate::collections::dataset::path::component::Path;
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
        let appearance = round_trip(&Node::new(table()));
        assert_eq!(appearance.dataframe().fingerprint(), table().fingerprint());

        let lowered = round_trip(&Path::new(plan()));
        assert_eq!(lowered.plan().kinds(), plan().kinds());
        assert_eq!(lowered.plan().to_bytes().unwrap(), plan().to_bytes().unwrap());
        // The plan reads as a plan: it runs again.
        assert_eq!(lowered.plan().lazy().collect().expect("the stored plan runs").height(), 3);

        assert_eq!(round_trip(&Link::new(plan().lazy())).lazyframe().plan().kinds(), plan().kinds());
    }

    #[test]
    fn bytes_that_are_not_a_plan_and_a_plan_of_two_rows_are_refused_with_their_ground() {
        let garbage = DataFrame::new(
            1,
            vec![Series::new("bytes".into(), vec![b"not a plan".as_slice()]).into()],
        )
        .unwrap();
        let frames = ConceptFrames::new().with("plan", GDSDataFrame::new(garbage));
        assert!(refusal::<Path>(&frames).contains("is not a plan Polars reads"));

        let good = Path::new(plan()).frames().unwrap();
        let frame = good.get("plan").unwrap();
        let two = good.replacing("plan", frame.vstack(frame).unwrap());
        assert!(refusal::<Path>(&two).contains("2 rows, not one"));
        // A frame of the wrong shape is refused before anything is read.
        let wrong = good.replacing("plan", table());
        assert!(refusal::<Path>(&wrong).contains("`bytes` is missing"));
    }
}
