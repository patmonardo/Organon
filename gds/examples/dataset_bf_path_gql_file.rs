//! Follow tokens through the same query LET across two local JSON corpora.
//! cargo run -p gds --example dataset_bf_path_gql_file
use gds::collections::dataframe::lit;
use gds::collections::dataset::base_frame::{
    compute::{BindingOperation, Runner},
    gql_ir::FileFormat,
    kg::KnowledgeGraph,
    source_provider::SourceValue,
    statement::Statement,
};
use gds::collections::dataset::dsl::functions::graph::{
    gql_arg, gql_binding, gql_col, gql_load, gql_load_file_template, gql_var,
};
use gds::gql_return;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source = gql_load_file_template(
        [
            gql_arg("root"),
            lit("/gql_"),
            gql_arg("corpus"),
            lit(".json"),
        ],
        FileFormat::Json,
        "s",
    )
    .unwind_indexed(gql_col("s", "tokens"), "word", "offset");
    let tokens = gql_return!(source; sentence = gql_col("s","id"), word = gql_var("word"), offset = gql_var("offset"));
    let matches = gql_load("tokens", "t").where_expr(gql_col("t", "word").eq(gql_binding("term")));
    let query = gql_return!(matches; sentence = gql_col("t","sentence"), word = gql_col("t","word"), offset = gql_col("t","offset"));
    let sources = KnowledgeGraph::empty()?.sources();
    let mut runner = Runner::program(
        [
            BindingOperation::bind("tokens", Statement::new(tokens, sources.clone())),
            BindingOperation::scalar("term", "birds"),
        ],
        Statement::new(query, sources),
        None,
    )
    .with_provenance();
    let root = format!("file://{}/examples/support", env!("CARGO_MANIFEST_DIR"));
    for (name, expected) in [
        ("sentences", &[(1, 0), (2, 0), (2, 2)][..]),
        ("questions", &[(0, 2)][..]),
    ] {
        let uri = format!("{root}/gql_{name}.json");
        runner.set_args(Some(
            [
                ("root".into(), SourceValue::String(root.clone())),
                ("corpus".into(), SourceValue::String(name.into())),
            ]
            .into(),
        ));
        runner.run()?;
        println!("{}", runner.results().unwrap().dataframe());
        let mut locations = Vec::new();
        for row in runner.provenance() {
            let token = &row.data_sources[0];
            let producer = token.source.as_ref().unwrap();
            let file = &producer.data_sources[0];
            assert_eq!(file.data_source.as_deref(), Some(uri.as_str()));
            let index = file.source_index.unwrap();
            let offset = producer.occurrences[0].index;
            locations.push((index, offset));
            println!(
                "{}[{}] from {}[{index}].tokens[{offset}]",
                token.data_source.as_deref().unwrap(),
                token.source_index.unwrap(),
                file.data_source.as_deref().unwrap()
            );
        }
        assert_eq!(locations, expected);
    }
    Ok(())
}
