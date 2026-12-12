//! Rank observed spellings and inspect the original token behind each score.
//! cargo run -p gds --example dataset_bf_path_gql_spelling -- bird
use gds::collections::dataframe::{lit, GDSDataFrame, GDSPlan};
use gds::collections::dataset::base_frame::{
    compute::Runner, gql_ir::OrderItem, kg::KnowledgeGraph, source_provider::SourceValue,
    statement::Statement,
};
use gds::collections::dataset::dsl::functions::graph::{
    gql_arg, gql_col, gql_replace, gql_string_distance, gql_to_lower, gql_trim, gql_var, matching,
    node,
};
use gds::{gql_return, gql_with, tbl_def};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let tokens = tbl_def!(
        (id: ["t1", "t2", "t3", "t4", "t5"]),
        (label: ["Token", "Token", "Token", "Token", "Token"]),
        (word: ["sing", "birds", " Bird ", "bard", "bird!"]),
    )?;
    let graph = KnowledgeGraph::new(tokens, KnowledgeGraph::empty()?.links().clone())?;
    let input = matching(node("t").with_label("Token"), []);
    let clean = |s| gql_to_lower(gql_replace(gql_trim(s), lit("[.,!?]+$"), lit("")));
    let query = gql_with!(input; spelling = clean(gql_col("t","word")));
    let query = gql_return!(query;
        token = gql_col("t","id"),
        spelling = gql_var("spelling"),
        distance = gql_string_distance(gql_var("spelling"), clean(gql_arg("target"))),
    )
    .order_by([OrderItem::asc(gql_var("distance"))]);
    let target = std::env::args().nth(1).unwrap_or_else(|| "bird".into());
    println!("Target {target:?}");
    let args = [("target".into(), SourceValue::String(target))].into();
    let mut runner =
        Runner::new(Statement::new(query, graph.sources()), Some(args)).with_provenance();
    runner.run()?;
    let base = runner.base().unwrap();
    println!("{}", base.dataframe().dataframe());
    for i in 0..base.row_count() {
        let row = runner.trace_row(i)?;
        let score = &row["distance"];
        let original = score.bindings[0].value.str()?.get(0).unwrap();
        println!("{:?}  ->  {}", original, score.value.f64()?.get(0).unwrap());
    }
    let replay = GDSPlan::from_bytes(&base.path().plan().to_bytes()?)?;
    assert_eq!(
        GDSDataFrame::new(replay.lazy().collect()?).fingerprint(),
        base.node().fingerprint()
    );
    Ok(())
}
