//! MATCH (s:Sentence)-[r:CONTAINS {source: s.id, word: $word}]->(t:Token {id: r.target})
//! cargo run -p gds --example dataset_bf_path_gql_dependent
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
    link::physical::PhysicalLink,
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
    let token_id = gql_col("line", "id") + lit(":") + gql_to_string(gql_var("offset"));
    let occurrences = corpus
        .clone()
        .unwind_indexed(gql_col("line", "tokens"), "word", "offset")
        .where_expr(token_id.clone().eq(gql_arg("id")));
    let tokens = gql_return!(occurrences; id = token_id.clone(), word = gql_var("word"));
    let selected = corpus
        .where_expr(gql_col("line", "id").eq(gql_arg("source")))
        .unwind_indexed(gql_col("line", "tokens"), "word", "offset")
        .where_expr(gql_var("word").eq(gql_arg("word")));
    let links = gql_return!(selected; id = lit("contains:")+token_id.clone(),
        source=gql_col("line","id"), target=token_id, word=gql_var("word"));

    let sources = KnowledgeGraph::empty()?.sources();
    let base = BaseFrame::of(GDSDataFrame::new(DataFrame::empty()));
    let mut sentence = base.node().clone();
    let mut token = base.node().clone();
    let mut contains = base.link().clone();
    sentence.set_label("Sentence");
    token.set_label("Token");
    contains.set_type("CONTAINS");
    let mut db = Database::default();
    for (node, query) in [(sentence.clone(), sentences), (token.clone(), tokens)] {
        let mut definition = PhysicalNode::new(node);
        definition.set_statement(Some(Statement::new(query, sources.clone())));
        db.add_node(definition)?;
    }
    let mut definition = PhysicalLink::new(contains.clone());
    definition.link_mut().set_source(Some(sentence.clone()));
    definition.link_mut().set_target(Some(token.clone()));
    definition.set_statement(Some(Statement::new(links, sources.clone())));
    db.add_link(definition)?;

    sentence.set_identifier("s");
    contains.set_identifier("r");
    contains.set_property("source", gql_col("s", "id"));
    contains.set_property("word", gql_arg("word"));
    token.set_identifier("t");
    token.set_property("id", gql_col("r", "target"));
    let mut pattern = Pattern::new();
    pattern.add_element(sentence)?;
    pattern.add_element(contains)?;
    pattern.add_element(token)?;
    let mut path = Path::from_graph(sources);
    path.add_pattern(pattern);
    let mut resolver = DataResolver::from_database(&db).with_provenance();
    for (word, expected) in [
        ("birds", vec!["s2:0", "s3:0", "s3:2"]),
        ("flies", vec!["s1:1"]),
    ] {
        let args = SourceArguments::from([("word".into(), SourceValue::String(word.into()))]);
        let mut seen = Vec::new();
        for row in path.matches_with_resolver(&mut resolver, Some(&args))? {
            let row = row?;
            let (MatchBinding::Node(s), MatchBinding::Link(r), MatchBinding::Node(t)) =
                (&row["s"], &row["r"], &row["t"])
            else {
                unreachable!()
            };
            let sentence = s.provenance().unwrap();
            let edge = r.record.provenance().unwrap();
            let token = t.provenance().unwrap();
            assert_eq!(
                sentence.data_sources[0].source_index,
                edge.data_sources[0].source_index
            );
            assert_eq!(
                edge.data_sources[0].source_index,
                token.data_sources[0].source_index
            );
            assert_eq!(edge.occurrences[0].index, token.occurrences[0].index);
            println!("{} -[CONTAINS]-> {} ({word})", s.id()?, t.id()?);
            seen.push(t.id()?.to_owned());
        }
        assert_eq!(seen, expected);
    }
    resolver.close()?;
    Ok(())
}
