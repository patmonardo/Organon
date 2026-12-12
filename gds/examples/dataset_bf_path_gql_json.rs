//! Trace token occurrences to their sentence in an in-memory JSON corpus.
//! cargo run -p gds --example dataset_bf_path_gql_json
use gds::collections::dataset::base_frame::{
    compute::{BindingOperation, Runner},
    kg::KnowledgeGraph,
    statement::Statement,
};
use gds::collections::dataset::dsl::functions::graph::{gql_binding, gql_col, gql_load, gql_var};
use gds::gql_return;
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let corpus = json!([
        {"id":"s1", "tokens":["time","flies"]},
        {"id":"s2", "tokens":["birds","sing"]},
        {"id":"s3", "tokens":["birds","follow","birds"]}
    ]);
    let occurrences = gql_load("corpus", "s")
        .unwind_indexed(gql_col("s", "tokens"), "word", "offset")
        .where_expr(gql_var("word").eq(gql_binding("term")));
    let query = gql_return!(occurrences;
        sentence = gql_col("s","id"), token = gql_var("word"), offset = gql_var("offset"));
    let mut runner = Runner::program(
        [
            BindingOperation::json("corpus", corpus),
            BindingOperation::scalar("term", "birds"),
        ],
        Statement::new(query, KnowledgeGraph::empty()?.sources()),
        None,
    )
    .with_provenance();
    runner.run()?;
    println!("{}", runner.results().unwrap().dataframe());
    let mut indices = Vec::new();
    for row in runner.provenance() {
        let source = &row.data_sources[0];
        let index = source.source_index.unwrap();
        indices.push(index);
        println!("{}[{index}]", source.data_source.as_deref().unwrap());
    }
    assert_eq!(indices, [1, 2, 2]);
    Ok(())
}
