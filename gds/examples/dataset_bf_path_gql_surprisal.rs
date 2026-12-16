//! Trace unigram surprisal back to the tokens contributing to each count.
//! cargo run -p gds --example dataset_bf_path_gql_surprisal
//! Append -- --record to refresh both Dashboard studies from Doctrine 034.
#[path = "support/baseframe_recording.rs"]
mod recording;

use gds::collections::dataframe::{lit, pl::DataType};
use gds::collections::dataset::base_frame::{
    compute::Runner,
    gql_ir::{ExpressionItem, Reducer},
    kg::KnowledgeGraph,
    statement::Statement,
};
use gds::collections::dataset::dsl::functions::graph::{
    gql_col, gql_log, gql_round_to, gql_var, matching, node,
};
use gds::{gql_return, gql_with, tbl_def};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let tokens = tbl_def!(
        (id: ["t1", "t2", "t3", "t4", "t5", "t6", "t7", "t8"]),
        (label: ["Token", "Token", "Token", "Token", "Token", "Token", "Token", "Token"]),
        (word: ["birds", "sing", "birds", "fly", "birds", "sing", "birds", "rest"]),
    )?;
    // Every row in this table is one observed token.
    let total = lit(tokens.row_count() as f64);
    let graph = KnowledgeGraph::new(tokens.clone(), KnowledgeGraph::empty()?.links().clone())?;
    let word = gql_col("t", "word");
    let counts = matching(node("t").with_label("Token"), []).with_aggregates(
        [ExpressionItem::new(word.clone(), "word")],
        [Reducer::Count.of(word, "n")],
    );
    let query = gql_with!(counts; p = gql_var("n").cast(DataType::Float64) / total);
    let query = gql_return!(query;
        word = gql_var("word"), n = gql_var("n"), p = gql_var("p"),
        bits = gql_round_to(-gql_log(gql_var("p")) / gql_log(lit(2i64)), 3),
    );
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    runner.run()?;
    let base = runner.base().unwrap();
    println!("{}", base.dataframe().dataframe());
    assert_eq!(base.row_count(), 4);
    for (i, group) in runner.provenance().iter().enumerate() {
        let cells = runner.trace_row(i)?;
        let word = cells["word"].value.str()?.get(0).unwrap();
        let bits = cells["bits"].value.f64()?.get(0).unwrap();
        let ids: Vec<_> = group
            .rows()
            .map(|row| row.binding("t").unwrap().id.as_deref().unwrap())
            .collect();
        println!("{word}    {bits} bits    {ids:?}");
        assert_eq!(cells["bits"].bindings.len(), ids.len());
        assert_eq!(
            bits,
            match word {
                "birds" => 1.0,
                "sing" => 2.0,
                "fly" | "rest" => 3.0,
                _ => unreachable!(),
            }
        );
    }
    assert_eq!(
        base.path().collect()?.fingerprint(),
        base.node().fingerprint()
    );
    if std::env::args().any(|arg| arg == "--record") {
        recording::write(&runner, &tokens)?;
    }
    Ok(())
}
