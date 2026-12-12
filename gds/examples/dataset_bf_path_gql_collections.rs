//! Count occurrences per sentence, then look up tokens by position.
//! cargo run -p gds --example dataset_bf_path_gql_collections -- sing
use gds::collections::dataframe::{lit, pl::DataType, GDSDataFrame, GDSPlan};
use gds::collections::dataset::base_frame::{
    compute::Runner, kg::KnowledgeGraph, source_provider::SourceValue, statement::Statement,
};
use gds::collections::dataset::dsl::functions::graph::{
    gql_arg, gql_at, gql_col, gql_range, gql_size, gql_split, gql_sum_where, gql_var, matching,
    node,
};
use gds::{gql_return, gql_with, tbl_def};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sentences = tbl_def!(
        (id: ["s1", "s2", "s3"]),
        (label: ["Sentence", "Sentence", "Sentence"]),
        (text: ["birds sing sing", "birds fly", "sing"]),
    )?;
    let graph = KnowledgeGraph::new(sentences, KnowledgeGraph::empty()?.links().clone())?;
    let input = matching(node("s").with_label("Sentence"), []);
    let query = gql_with!(input; words = gql_split(gql_col("s","text"),lit(" ")));
    let words = gql_var("words");
    // Signed subtraction also gives the empty range 0..=-1 for an empty list.
    let last = gql_size(words.clone()).cast(DataType::Int64) - lit(1i64);
    let query = gql_with!(query;
        hits = gql_sum_where(words.clone(), |w| w.eq(gql_arg("target")), |_| lit(1i64)),
        positions = gql_range(lit(0i64), last),
    );
    let rows = query.unwind(gql_var("positions"), "i");
    let query = gql_return!(rows;
        sentence = gql_col("s","id"),
        position = gql_var("i"),
        word = gql_at(words, gql_var("i")),
        sentence_hits = gql_var("hits"),
    );
    let target = std::env::args().nth(1).unwrap_or_else(|| "sing".into());
    let args = [("target".into(), SourceValue::String(target.clone()))].into();
    let mut runner =
        Runner::new(Statement::new(query, graph.sources()), Some(args)).with_provenance();
    runner.run()?;
    let base = runner.base().unwrap();
    println!("Target {target:?}\n{}", base.dataframe().dataframe());
    for (i, group) in runner.provenance().iter().enumerate() {
        let cells = runner.trace_row(i)?;
        if cells["word"].value.str()?.get(0) == Some(target.as_str()) {
            let row = group.rows().next().unwrap();
            let source = row.binding("s").unwrap();
            let text = source.record.get_column("text")?;
            println!(
                "{:?} at position {}",
                text.str()?.get(0).unwrap(),
                row.occurrences[0].index
            );
        }
    }
    let replay = GDSPlan::from_bytes(&base.path().plan().to_bytes()?)?;
    assert_eq!(
        GDSDataFrame::new(replay.lazy().collect()?).fingerprint(),
        base.node().fingerprint()
    );
    Ok(())
}
