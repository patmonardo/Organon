//! Does an empty batch end the stream? See Doctrine 018.
//! cargo run -p gds --example dataset_bf_streaming_lazy
#[path = "support/doctrine_fixture.rs"]
mod fixture;

use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::prelude::*;
use serde_json::json;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let frame = gds::tbl_def!(
        (id: i64 => [1,2,3,4,5,6,7,8]),
        (score: i64 => [5,10,15,20,25,30,35,40]),
    )?;
    let dataset = Dataset::named("scores", frame);
    let stream = StreamingDataset::new(dataset, 3).with_transform(|batch| {
        batch
            .with_columns_exprs(vec![(col("score") + lit(1_i64)).alias("adjusted")])
            .filter(col("adjusted").gt(lit(20_i64)))
            .select_exprs(vec![col("id"), col("adjusted")])
    });

    let mut batches = Vec::new();
    for batch in stream.iter() {
        let frame = batch?;
        let ids = frame.column("id")?.i64()?.into_no_null_iter();
        let scores = frame.column("adjusted")?.i64()?.into_no_null_iter();
        batches.push(ids.zip(scores).collect::<Vec<_>>());
    }
    assert_eq!(
        batches,
        [
            vec![],
            vec![(4, 21), (5, 26), (6, 31)],
            vec![(7, 36), (8, 41)]
        ]
    );
    println!("Surviving (id, adjusted score) by batch: {batches:?}");
    fixture::record(
        json!({"batchSize": stream.batch_size(), "sourceRows": stream.row_count(), "batches": batches}),
    )
}
