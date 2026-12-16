//! Which BaseFrame examples still need a lesson? See Doctrine 035.
//! cargo run -p gds --example dataset_bf_framing_curation
#[path = "support/doctrine_fixture.rs"]
mod fixture;

use gds::collections::dataframe::lit;
use gds::collections::dataset::base_frame::{
    compute::{BindingOperation, Runner},
    kg::KnowledgeGraph,
    statement::Statement,
};
use gds::collections::dataset::dsl::functions::graph::{gql_col, gql_load};
use gds::gql_return;
use serde::Deserialize;
use serde_json::json;
use std::{error::Error, fs, path::Path};

#[derive(Deserialize)]
struct Entry {
    example: String,
    topic: String,
    exemplar: Option<String>,
}

fn main() -> Result<(), Box<dyn Error>> {
    // The catalog is the source. A missing lesson is a request for editorial
    // attention, never a judgment about the quality of the Rust example.
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("Doctrine/DATASET/baseframe.json");
    let catalog: Vec<Entry> = serde_json::from_slice(&fs::read(path)?)?;
    let records = catalog
        .iter()
        .map(|entry| {
            json!({
                "example": entry.example, "topic": entry.topic, "paired": entry.exemplar.is_some()
            })
        })
        .collect::<Vec<_>>();

    let open = gql_load("catalog", "e").where_expr(gql_col("e", "paired").eq(lit(false)));
    let query = gql_return!(open; e.example as example, e.topic as topic);
    let mut runner = Runner::program(
        [BindingOperation::json("catalog", json!(records))],
        Statement::new(query, KnowledgeGraph::empty()?.sources()),
        None,
    )
    .with_provenance();
    runner.run()?;
    let base = runner.base().unwrap();
    println!("{}", base.dataframe().dataframe());

    let examples = base.dataframe().get_column("example")?;
    let mut review = Vec::new();
    for (index, row) in runner.provenance().iter().enumerate() {
        let source = row.data_sources[0]
            .source_index
            .ok_or("Missing catalog position")? as usize;
        let entry = &catalog[source];
        assert!(entry.exemplar.is_none());
        assert_eq!(examples.str()?.get(index), Some(entry.example.as_str()));
        review.push(json!({"example": entry.example, "sourceIndex": source}));
    }
    assert_eq!(
        review.len(),
        catalog
            .iter()
            .filter(|item| item.exemplar.is_none())
            .count()
    );
    assert_eq!(
        base.path().collect()?.fingerprint(),
        base.node().fingerprint()
    );
    println!(
        "{} examples, {} awaiting a lesson",
        catalog.len(),
        review.len()
    );
    fixture::record(json!({"examples": catalog.len(), "review": review}))
}
