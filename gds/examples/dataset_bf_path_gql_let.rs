//! Reuse a sentence query with two different minimum frequencies.
//! cargo run -p gds --example dataset_bf_path_gql_let
use gds::collections::dataframe::lit;
use gds::collections::dataset::base_frame::{
    bindings::Bindings,
    compute::Runner,
    gql_ir::{ExpressionItem, Reducer},
    kg::KnowledgeGraph,
    statement::Statement,
};
use gds::collections::dataset::dsl::functions::graph::{
    gql_binding, gql_col, gql_head, gql_split, gql_var, matching, node,
};
use gds::{gql_return, tbl_def};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sentences = tbl_def!(
        (id: ["s1", "s2", "s3", "s4", "s5", "s6"]),
        (label: ["Sentence", "Sentence", "Sentence", "Sentence", "Sentence", "Sentence"]),
        (text: ["time flies", "birds sing", "clouds drift", "time passes", "birds gather", "birds fly"]),
    )?;
    let graph = KnowledgeGraph::new(sentences, KnowledgeGraph::empty()?.links().clone())?;
    let first = gql_head(gql_split(gql_col("s", "text"), lit(" ")));
    let frequent = matching(node("s").with_label("Sentence"), [])
        .with_aggregates(
            [ExpressionItem::new(first, "first")],
            [Reducer::Count.of(gql_col("s", "id"), "sentences")],
        )
        .where_expr(gql_var("sentences").gt_eq(gql_binding("minimum")));
    let query = gql_return!(frequent; first = gql_var("first"), sentences = gql_var("sentences"), minimum = gql_binding("minimum"));
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    let mut bindings = Bindings::default();
    for (minimum, expected) in [(2, 2), (3, 1)] {
        bindings.set("minimum", serde_json::json!(minimum))?;
        runner.run_with_bindings(&mut bindings)?;
        let base = runner.base().unwrap();
        assert_eq!(base.row_count(), expected);
        println!("{}", base.dataframe().dataframe());
        for i in 0..base.row_count() {
            let trace = runner.trace_row(i)?;
            let first = trace["first"].value.str()?.get(0).unwrap();
            let ids = trace["sentences"].inputs.unwrap();
            println!(
                "  {first} from {:?}",
                ids.str()?.into_no_null_iter().collect::<Vec<_>>()
            );
        }
    }
    Ok(())
}
