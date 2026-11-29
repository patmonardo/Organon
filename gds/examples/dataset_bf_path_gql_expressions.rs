//! Computed GQL RETURN and WHERE over an in-memory Polars graph.
//!
//! Question: What can a query compute from a graph binding?
//! WHERE selects bindings. RETURN can compute a new appearance while the source properties remain available.
//! cargo run -p gds --example dataset_bf_path_gql_expressions
use gds::collections::dataframe::lit;
use gds::collections::dataset::base_frame::{
    kg::KnowledgeGraph,
    source_provider::{SourceArguments, SourceValue},
    statement::Statement,
    write_set::WriteSet,
};
use gds::collections::dataset::dsl::functions::graph::{gql_arg, gql_col, matching, node};
use gds::gql_return;
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("What can a query compute from a graph binding?\n");

    let mut graph = KnowledgeGraph::empty()?;
    let mut writes = WriteSet::default();
    for (name, score, enabled) in [("words", 2, true), ("tags", 8, true), ("syntax", 12, false)] {
        let reference = writes.new_ref();
        writes.add(json!({"op":"createNode", "ref":reference, "labels":["Feature"], "properties":{"name":name, "score":score, "enabled":enabled}}))?;
    }
    writes.apply_to(&mut graph)?;

    let query = matching(node("f").with_label("Feature"), []).where_expr(
        gql_col("f", "score")
            .gt_eq(gql_arg("minimum"))
            .and(gql_col("f", "enabled")),
    );
    let query = gql_return!(query;
        name = gql_col("f", "name").str().to_uppercase(),
        adjusted = gql_col("f", "score") * lit(2i64) + lit(1i64),
        chars = gql_col("f", "name").str().len_chars(),
    );
    let args: SourceArguments = [("minimum".into(), SourceValue::Number(7.0))].into();
    let base = Statement::new(query, graph.sources()).run_base(Some(&args), None)?;
    println!("Enabled Features with score >= 7; computed name, score * 2 + 1 and name length:");
    println!("{}", base.dataframe().dataframe());
    println!("TAGS comes from score 8: 8 * 2 + 1 gives 17. Its name has four characters.");
    println!(
        "Source properties remain available:\n{}",
        graph.nodes().dataframe()
    );
    Ok(())
}
