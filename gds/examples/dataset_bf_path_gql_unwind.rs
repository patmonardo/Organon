//! Expand sentences, then inspect the original positions behind each word count.
//! cargo run -p gds --example dataset_bf_path_gql_unwind
use gds::collections::dataframe::lit;
use gds::collections::dataset::base_frame::{
    compute::Runner,
    gql_ir::{ExpressionItem, OrderItem, Reducer},
    kg::KnowledgeGraph,
    statement::Statement,
};
use gds::collections::dataset::dsl::functions::graph::{
    gql_col, gql_split, gql_var, matching, node,
};
use gds::{gql_return, tbl_def};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sentences = tbl_def!(
        (id: ["s1", "s2"]),
        (label: ["Sentence", "Sentence"]),
        (text: ["birds sing sing", "birds fly"]),
    )?;
    let graph = KnowledgeGraph::new(sentences, KnowledgeGraph::empty()?.links().clone())?;
    let tokens = matching(node("s").with_label("Sentence"), []).unwind_indexed(
        gql_split(gql_col("s", "text"), lit(" ")),
        "word",
        "position",
    );
    let rows = gql_return!(tokens.clone();
        sentence = gql_col("s","id"), position = gql_var("position"), word = gql_var("word"),
    );
    let result = Statement::new(rows, graph.sources()).run(None, None)?;
    println!("Token occurrences\n{}", result.dataframe());

    let counts = tokens
        .aggregate(
            [ExpressionItem::new(gql_var("word"), "word")],
            [
                Reducer::Count.of(gql_var("word"), "occurrences"),
                Reducer::CountDistinct.of(gql_col("s", "id"), "sentences"),
            ],
        )
        .order_by([
            OrderItem::desc(gql_var("occurrences")),
            OrderItem::asc(gql_var("word")),
        ]);
    let mut runner = Runner::new(Statement::new(counts, graph.sources()), None).with_provenance();
    runner.run()?;
    let base = runner.base().unwrap();
    println!("Word counts\n{}", base.dataframe().dataframe());
    for (i, group) in runner.provenance().iter().enumerate() {
        let cells = runner.trace_row(i)?;
        let word = cells["word"].value.str()?.get(0).unwrap();
        let positions = group
            .rows()
            .map(|row| {
                let id = row.binding("s").unwrap().id.as_deref().unwrap();
                format!("{id}[{}]", row.occurrences[0].index)
            })
            .collect::<Vec<_>>();
        println!("  {word} from {}", positions.join(", "));
    }
    assert_eq!(
        base.path().collect()?.fingerprint(),
        base.node().fingerprint()
    );
    Ok(())
}
