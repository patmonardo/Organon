//! MATCH (s:Sentence) OPTIONAL MATCH (t:Token {sentence: s.id, word: $word})
//! cargo run -p gds --example dataset_bf_path_gql_correlated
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
    dsl::functions::graph::{gql_arg, gql_col, gql_load_file, gql_to_string, gql_var},
    node::physical::PhysicalNode,
    path::{component::Path, match_operation::MatchBinding, pattern::Pattern},
};
use gds::gql_return;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = concat!(
        "file://",
        env!("CARGO_MANIFEST_DIR"),
        "/examples/support/gql_sentences.json"
    );
    let corpus = gql_load_file(file, FileFormat::Json, "line");
    let sentences = gql_return!(corpus.clone(); id = gql_col("line","id"));
    let selected = corpus
        .where_expr(gql_col("line", "id").eq(gql_arg("sentence")))
        .unwind_indexed(gql_col("line", "tokens"), "word", "offset")
        .where_expr(gql_var("word").eq(gql_arg("word")));
    let id = gql_col("line", "id") + lit(":") + gql_to_string(gql_var("offset"));
    let tokens =
        gql_return!(selected; id = id, sentence = gql_col("line","id"), word = gql_var("word"));
    let sources = KnowledgeGraph::empty()?.sources();
    let mut db = Database::default();
    let mut sentence = BaseFrame::of(GDSDataFrame::new(DataFrame::empty()))
        .node()
        .clone();
    let mut token = sentence.clone();
    sentence.set_label("Sentence");
    token.set_label("Token");
    for (node, query) in [(sentence.clone(), sentences), (token.clone(), tokens)] {
        let mut definition = PhysicalNode::new(node);
        definition.set_statement(Some(Statement::new(query, sources.clone())));
        db.add_node(definition)?;
    }
    let mut resolver = DataResolver::from_database(&db).with_provenance();
    sentence.set_identifier("s");
    let mut outer = Pattern::new();
    outer.add_element(sentence)?;
    let mut first = Path::from_graph(sources.clone());
    first.add_pattern(outer);
    first.initialize_patterns_with_resolver(&mut resolver)?;

    token.set_identifier("t");
    token.set_property("sentence", gql_col("s", "id"));
    token.set_property("word", gql_arg("word"));
    let mut inner = Pattern::new();
    inner.add_element(token)?;
    let mut second = Path::from_graph(sources);
    second.add_pattern(inner);
    second.set_optional_match(true);
    let args = SourceArguments::from([("word".into(), SourceValue::String("birds".into()))]);
    let mut seen = Vec::new();
    while first.next_match()? {
        let input = first.match_value().unwrap().clone();
        for result in second.matches_for_input(input, &mut resolver, Some(&args))? {
            let row = result?;
            let MatchBinding::Node(s) = &row["s"] else {
                unreachable!()
            };
            let sentence_row = s.provenance().unwrap().data_sources[0]
                .source_index
                .unwrap();
            let offset = match &row["t"] {
                MatchBinding::Node(t) => {
                    let trace = t.provenance().unwrap();
                    assert_eq!(trace.data_sources[0].source_index, Some(sentence_row));
                    let offset = trace.occurrences[0].index;
                    println!("{} -> birds at tokens[{offset}]", s.id()?);
                    Some(offset)
                }
                MatchBinding::Null => {
                    println!("{} -> no match", s.id()?);
                    None
                }
                _ => unreachable!(),
            };
            seen.push((sentence_row, offset));
        }
    }
    resolver.close()?;
    assert_eq!(seen, [(0, None), (1, Some(0)), (2, Some(0)), (2, Some(2))]);
    Ok(())
}
