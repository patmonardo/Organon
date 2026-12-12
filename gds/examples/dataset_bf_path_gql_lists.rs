//! Inspect token lists, their source cells and a replayed BaseFrame Path.
//! cargo run -p gds --example dataset_bf_path_gql_lists
use gds::collections::dataframe::lit;
use gds::collections::dataset::base_frame::{
    compute::Runner, kg::KnowledgeGraph, source_provider::SourceValue, statement::Statement,
};
use gds::collections::dataset::dsl::functions::graph::{
    gql_arg, gql_col, gql_head, gql_in, gql_join, gql_last, gql_size, gql_split, gql_tail, gql_var,
    matching, node,
};
use gds::{gql_return, gql_with, tbl_def};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sentences = tbl_def!(
        (id: ["s1", "s2", "s3"]),
        (label: ["Sentence", "Sentence", "Sentence"]),
        (text: ["birds can fly", "birds sing", "time can fly"]),
    )?;
    let graph = KnowledgeGraph::new(sentences, KnowledgeGraph::empty()?.links().clone())?;
    let query = matching(node("s").with_label("Sentence"), []);
    let query = gql_with!(query; words = gql_split(gql_col("s", "text"), lit(" ")));
    let query = query.where_expr(gql_in(gql_arg("word"), gql_var("words")));
    let query = gql_return!(query;
        sentence = gql_col("s", "id"),
        tokens = gql_var("words"),
        count = gql_size(gql_var("words")),
        first = gql_head(gql_var("words")),
        last = gql_last(gql_var("words")),
        rest = gql_join(gql_tail(gql_var("words")), lit(" ")),
    );
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    println!("Input sentences\n{}", graph.nodes().dataframe());
    for word in ["birds", "fly"] {
        runner.set_args(Some(
            [("word".into(), SourceValue::String(word.into()))].into(),
        ));
        runner.run()?;
        let base = runner.base().unwrap();
        println!(
            "Sentences containing {word:?}\n{}",
            base.dataframe().dataframe()
        );
        for row in 0..base.row_count() {
            let trace = runner.trace_row(row)?;
            let rest = &trace["rest"];
            let input = &rest.bindings[0];
            println!(
                "{}.{} {:?} -> rest {:?}",
                input.reference.alias,
                input.reference.property,
                input.value.str()?.get(0),
                rest.value.str()?.get(0)
            );
        }
        assert_eq!(
            base.path().collect()?.fingerprint(),
            base.node().fingerprint()
        );
    }
    Ok(())
}
