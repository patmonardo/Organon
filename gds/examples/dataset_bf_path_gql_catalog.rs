//! Build a concordance across a catalog and trace each occurrence to both inputs.
//! cargo run -p gds --example dataset_bf_path_gql_catalog
use gds::collections::dataframe::lit;
use gds::collections::dataset::base_frame::{
    compute::{BindingOperation, Runner},
    gql_ir::FileFormat,
    kg::KnowledgeGraph,
    source_provider::SourceValue,
    statement::Statement,
};
use gds::collections::dataset::dsl::functions::graph::{gql_arg, gql_col, gql_load, gql_var};
use gds::gql_return;
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let catalog = json!([{"name":"questions"},{"name":"sentences"},{"name":"questions"}]);
    let occurrences = gql_load("catalog", "c")
        .load_file_each(
            [
                gql_arg("root"),
                lit("/gql_"),
                gql_col("c", "name"),
                lit(".json"),
            ],
            FileFormat::Json,
            "s",
        )
        .unwind_indexed(gql_col("s", "tokens"), "word", "offset")
        .where_expr(gql_var("word").eq(lit("birds")));
    let query = gql_return!(occurrences;
        corpus = gql_col("c","name"), sentence = gql_col("s","id"),
        word = gql_var("word"), offset = gql_var("offset"));
    let root = format!("file://{}/examples/support", env!("CARGO_MANIFEST_DIR"));
    let mut runner = Runner::program(
        [BindingOperation::json("catalog", catalog)],
        Statement::new(query, KnowledgeGraph::empty()?.sources()),
        Some([("root".into(), SourceValue::String(root))].into()),
    )
    .with_provenance();
    runner.run()?;
    println!("{}", runner.results().unwrap().dataframe());
    let mut positions = Vec::new();
    for row in runner.provenance() {
        let entry = &row.data_sources[0];
        let document = &row.data_sources[1];
        let catalog_index = entry.source_index.unwrap();
        let sentence_index = document.source_index.unwrap();
        let token_index = row.occurrences[0].index;
        positions.push((catalog_index, sentence_index, token_index));
        println!(
            "{}[{catalog_index}] -> {}[{sentence_index}].tokens[{token_index}]",
            entry.data_source.as_deref().unwrap(),
            document.data_source.as_deref().unwrap()
        );
    }
    assert_eq!(
        positions,
        [(0, 0, 2), (1, 1, 0), (1, 2, 0), (1, 2, 2), (2, 0, 2)]
    );
    Ok(())
}
