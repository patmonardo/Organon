//! Can a Plan change batch boundaries without losing a row? See Doctrine 017.
//! cargo run -p gds --example dataset_bf_streaming_procedure
#[path = "support/doctrine_fixture.rs"]
mod fixture;

use gds::collections::dataset::prelude::*;
use serde_json::json;
use std::error::Error;

fn batches(stream: StreamingDataset) -> Result<Vec<Vec<i64>>, Box<dyn Error>> {
    let mut result = Vec::new();
    for frame in stream.iter() {
        result.push(frame?.column("id")?.i64()?.into_no_null_iter().collect());
    }
    Ok(result)
}

fn main() -> Result<(), Box<dyn Error>> {
    let frame = gds::tbl_def!((id: i64 => [1,2,3,4,5,6,7,8,9,10]))?;
    let dataset = Dataset::named("observations", frame);
    let plan = Plan::from_dataset(dataset.clone()).push_step(Step::Batch(4));
    let ordinary = batches(StreamingDataset::new(dataset.clone(), 3))?;
    let planned = batches(StreamingDataset::new(dataset, 3).with_plan(&plan))?;

    // A row count alone would miss a duplicate that displaced another row.
    assert_eq!(
        ordinary.iter().map(Vec::len).collect::<Vec<_>>(),
        [3, 3, 3, 1]
    );
    assert_eq!(planned.iter().map(Vec::len).collect::<Vec<_>>(), [4, 4, 2]);
    for groups in [&ordinary, &planned] {
        assert!(groups.iter().flatten().copied().eq(1..=10));
    }
    println!("Batch size 3   {ordinary:?}\nPlan Batch(4)  {planned:?}");
    fixture::record(json!({"defaultBatches": ordinary, "plannedBatches": planned}))
}
