//! Inspect the input sentences behind each aggregate cell.
//! cargo run -p gds --example dataset_bf_path_gql_groups
use gds::collections::dataframe::lit;
use gds::collections::dataset::base_frame::{
    compute::Runner,
    gql_ir::{ExpressionItem, Reducer},
    kg::KnowledgeGraph,
    statement::Statement,
};
use gds::collections::dataset::dsl::functions::graph::{
    gql_col, gql_head, gql_size, gql_split, gql_var, matching, node,
};
use gds::{gql_return, gql_with, tbl_def};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sentences = tbl_def!(
        (id: ["s1", "s2", "s3", "s4"]),
        (label: ["Sentence", "Sentence", "Sentence", "Sentence"]),
        (text: ["birds can fly", "time flies", "birds sing", "birds sing"]),
    )?;
    let graph = KnowledgeGraph::new(sentences, KnowledgeGraph::empty()?.links().clone())?;
    let query = matching(node("s").with_label("Sentence"), []);
    let query = gql_with!(query; words = gql_split(gql_col("s", "text"), lit(" ")));
    let words = query.clone();
    let query = query.aggregate(
        [ExpressionItem::new(gql_head(gql_var("words")), "first")],
        [
            Reducer::Count.of(lit(1i64), "sentences"),
            Reducer::Sum.of(gql_size(gql_var("words")), "tokens"),
            Reducer::Collect.of(gql_size(gql_var("words")), "lengths"),
        ],
    );
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    runner.run()?;
    let base = runner.base().unwrap();
    println!("Grouped by first word\n{}", base.dataframe().dataframe());
    for (i, group) in runner.provenance().iter().enumerate() {
        let cells = runner.trace_row(i)?;
        let lengths = cells["tokens"].inputs.unwrap().u32()?;
        println!("Inputs for {:?}", cells["first"].value.str()?.get(0));
        for (j, row) in group.rows().enumerate() {
            let sentence = row.binding("s").unwrap();
            let text = sentence.record.get_column("text")?;
            println!(
                "  {}  {:?}  {} tokens",
                sentence.id.as_deref().unwrap(),
                text.str()?.get(0),
                lengths.get(j).unwrap()
            );
        }
    }
    assert_eq!(
        base.path().collect()?.fingerprint(),
        base.node().fingerprint()
    );

    // Count by (first word, length), then reduce the counts by first word.
    let by_length = words.with_aggregates(
        [
            ExpressionItem::new(gql_head(gql_var("words")), "first"),
            ExpressionItem::new(gql_size(gql_var("words")), "length"),
        ],
        [Reducer::Count.of(lit(1i64), "n")],
    );
    let by_first = by_length.with_aggregates(
        [ExpressionItem::new(gql_var("first"), "first")],
        [Reducer::Sum.of(gql_var("n"), "total")],
    );
    let frequent = by_first.where_expr(gql_var("total").gt(lit(1u32)));
    let query = gql_return!(frequent; first = gql_var("first"), sentences = gql_var("total"));
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    runner.run()?;
    let base = runner.base().unwrap();
    println!(
        "First words occurring more than once
{}",
        base.dataframe().dataframe()
    );
    let trace = runner.trace_row(0)?;
    let counts = trace["sentences"].inputs.unwrap().u32()?;
    for (i, group) in runner.provenance()[0].groups.iter().enumerate() {
        let ids = group
            .rows()
            .map(|row| row.binding("s").unwrap().id.as_deref().unwrap())
            .collect::<Vec<_>>();
        println!(
            "  length {}  count {}  sentence IDs {:?}",
            group.values["length"].u32()?.get(0).unwrap(),
            counts.get(i).unwrap(),
            ids
        );
    }
    assert_eq!(
        base.path().collect()?.fingerprint(),
        base.node().fingerprint()
    );
    Ok(())
}
