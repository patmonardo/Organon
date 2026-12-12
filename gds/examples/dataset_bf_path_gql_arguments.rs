//! Use MATCH properties to select a JSON corpus and filter its sentences.
//! cargo run -p gds --example dataset_bf_path_gql_arguments
use gds::collections::dataframe::{lit, pl::DataFrame, GDSDataFrame};
use gds::collections::dataset::{
    base_frame::{
        data_resolver::DataResolver,
        database::Database,
        gql_ir::FileFormat,
        kg::KnowledgeGraph,
        source_provider::{SourceArguments, SourceValue},
        statement::Statement,
        BaseFrame,
    },
    dsl::functions::graph::{
        gql_arg, gql_col, gql_load_file_template, gql_to_lower, gql_to_string, gql_trim, gql_var,
    },
    node::physical::PhysicalNode,
    path::pattern::Pattern,
};
use gds::gql_return;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = concat!(
        "file://",
        env!("CARGO_MANIFEST_DIR"),
        "/examples/support/gql_"
    );
    // The example uses only the two trusted corpus names below.
    let hits = gql_load_file_template(
        [lit(root), gql_arg("corpus"), lit(".json")],
        FileFormat::Json,
        "s",
    )
    .unwind_indexed(gql_col("s", "tokens"), "word", "offset")
    .where_expr(gql_var("word").eq(gql_arg("word")));
    let occurrence = gql_col("s", "id") + lit(":") + gql_to_string(gql_var("offset"));
    let query = gql_return!(hits; id = occurrence, sentence = gql_col("s","id"), corpus = gql_arg("corpus"),
        word = gql_var("word"), offset = gql_var("offset"));
    let mut token = BaseFrame::of(GDSDataFrame::new(DataFrame::empty()))
        .node()
        .clone();
    token.set_label("Occurrence");
    let mut definition = PhysicalNode::new(token.clone());
    definition.set_statement(Some(Statement::new(
        query,
        KnowledgeGraph::empty()?.sources(),
    )));
    definition.set_is_static(true);
    let mut database = Database::default();
    database.add_node(definition)?;
    let mut resolver = DataResolver::from_database(&database).with_provenance();
    // Author one pattern, then supply a fresh caller scope for each execution.
    token.set_identifier("hit");
    token.set_property("corpus", gql_to_lower(gql_arg("corpus")));
    token.set_property("word", gql_trim(gql_arg("word")));
    let mut pattern = Pattern::new();
    pattern.add_element(token)?;
    for (name, expected) in [("SENTENCES", 3), ("QUESTIONS", 1), ("SENTENCES", 3)] {
        let args = SourceArguments::from([
            ("corpus".into(), SourceValue::String(name.into())),
            ("word".into(), SourceValue::String(" birds ".into())),
        ]);
        pattern.fetch_data_with_args(&mut resolver, Some(&args))?;
        println!("{}", pattern.start_node()?.dataframe().dataframe());
        let mut positions = Vec::new();
        while pattern.next()? {
            let bindings = pattern.bindings();
            let hit = &bindings["hit"];
            let row = hit.provenance().expect("virtual Occurrence evidence");
            let source = &row.data_sources[0];
            let file = source.data_source.as_deref().expect("JSON file");
            assert!(file.ends_with(&format!("gql_{}.json", name.to_lowercase())));
            let sentence = source.source_index.expect("LOAD row");
            let offset = row.occurrences[0].index;
            println!("{} <- {file}[{sentence}].tokens[{offset}]", hit.id()?);
            positions.push((sentence, offset));
        }
        assert_eq!(positions.len(), expected);
        if name == "SENTENCES" {
            assert_eq!(positions, [(1, 0), (2, 0), (2, 2)]);
        } else {
            assert_eq!(positions, [(0, 2)]);
        }
    }
    resolver.close()?;
    let definition = database.get_node("Occurrence").unwrap();
    let executions = definition
        .virtual_statement()
        .lock()
        .unwrap()
        .execution_count();
    assert_eq!(executions, 3);
    println!("{executions} parameterized executions");
    Ok(())
}
