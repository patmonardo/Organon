//! Keep sentence occurrences visible when projecting distinct texts.
//! cargo run -p gds --example dataset_bf_path_gql_distinct
use gds::collections::dataframe::lit;
use gds::collections::dataset::base_frame::{
    compute::Runner,
    gql_ir::{ExpressionItem, Reducer},
    kg::KnowledgeGraph,
    statement::Statement,
};
use gds::collections::dataset::dsl::functions::graph::{
    gql_col, gql_head, gql_split, gql_var, matching, node,
};
use gds::tbl_def;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sentences = tbl_def!(
        (id: ["s1", "s2", "s3", "s4"]),
        (label: ["Sentence", "Sentence", "Sentence", "Sentence"]),
        (text: ["birds can fly", "time flies", "birds sing", "birds sing"]),
    )?;
    let graph = KnowledgeGraph::new(sentences, KnowledgeGraph::empty()?.links().clone())?;
    let records = matching(node("s").with_label("Sentence"), []);
    let text = gql_col("s", "text");
    let first = gql_head(gql_split(text.clone(), lit(" ")));
    let counts = records.clone().aggregate(
        [ExpressionItem::new(first.clone(), "first")],
        [
            Reducer::Count.of(text.clone(), "occurrences"),
            Reducer::CountDistinct.of(text.clone(), "distinct_texts"),
            Reducer::CollectDistinct.of(text.clone(), "texts"),
        ],
    );
    let result = Statement::new(counts, graph.sources()).run(None, None)?;
    println!(
        "Sentence occurrences and distinct texts\n{}",
        result.dataframe()
    );

    let distinct = records.with_distinct([
        ExpressionItem::new(first, "first"),
        ExpressionItem::new(text, "text"),
    ]);
    let counts = distinct.aggregate(
        [ExpressionItem::new(gql_var("first"), "first")],
        [Reducer::Count.of(gql_var("text"), "distinct_texts")],
    );
    let mut runner = Runner::new(Statement::new(counts, graph.sources()), None).with_provenance();
    runner.run()?;
    let base = runner.base().unwrap();
    println!("After WITH DISTINCT\n{}", base.dataframe().dataframe());
    for row in runner.provenance() {
        for group in &row.groups {
            let text = group.values["text"].str()?.get(0).unwrap();
            let ids = group
                .rows()
                .map(|r| r.binding("s").unwrap().id.as_deref().unwrap())
                .collect::<Vec<_>>();
            println!("  {text:?} from {ids:?}");
        }
    }
    assert_eq!(
        base.path().collect()?.fingerprint(),
        base.node().fingerprint()
    );
    Ok(())
}
