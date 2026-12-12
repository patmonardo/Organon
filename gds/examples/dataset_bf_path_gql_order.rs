//! Page through first-word frequencies and trace each count to its sentences.
//! cargo run -p gds --example dataset_bf_path_gql_order
use gds::collections::dataframe::lit;
use gds::collections::dataset::base_frame::{
    compute::Runner,
    gql_ir::{AstNode, ExpressionItem, OrderItem, Reducer},
    kg::KnowledgeGraph,
    statement::Statement,
};
use gds::collections::dataset::dsl::functions::graph::{
    gql_col, gql_head, gql_split, gql_var, matching, node,
};
use gds::{gql_return, tbl_def};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sentences = tbl_def!(
        (id: ["s1", "s2", "s3", "s4", "s5", "s6", "s7"]),
        (label: ["Sentence", "Sentence", "Sentence", "Sentence", "Sentence", "Sentence", "Sentence"]),
        (text: ["time flies", "birds sing", "clouds drift", "time passes", "birds sing", "birds fly", "clouds gather"]),
    )?;
    let graph = KnowledgeGraph::new(sentences, KnowledgeGraph::empty()?.links().clone())?;
    let first = gql_head(gql_split(gql_col("s", "text"), lit(" ")));
    let ranked = matching(node("s").with_label("Sentence"), [])
        .aggregate(
            [ExpressionItem::new(first, "first")],
            [Reducer::Count.of(gql_col("s", "id"), "sentences")],
        )
        .order_by([
            OrderItem::desc(gql_var("sentences")),
            OrderItem::asc(gql_var("first")),
        ]);

    for offset in [0, 2] {
        let page = ranked.clone().skip(offset).limit(2);
        let mut runner = Runner::new(Statement::new(page, graph.sources()), None).with_provenance();
        runner.run()?;
        let base = runner.base().unwrap();
        println!("Page {}\n{}", offset / 2 + 1, base.dataframe().dataframe());
        for i in 0..base.row_count() {
            let trace = runner.trace_row(i)?;
            let first = trace["first"].value.str()?.get(0).unwrap();
            let ids = trace["sentences"].inputs.unwrap();
            println!(
                "  {first} from {:?}",
                ids.str()?.into_no_null_iter().collect::<Vec<_>>()
            );
        }
        assert_eq!(
            base.path().collect()?.fingerprint(),
            base.node().fingerprint()
        );
    }
    // Inside COLLECT each sentence gets its own pages. The trace retains
    // each selected word's original position, even after sorting.
    let sentences = tbl_def!(
        (id: ["s1", "s2", "s3"]),
        (label: ["Sentence", "Sentence", "Sentence"]),
        (text: ["time flies away", "birds sing softly", "fly"]),
    )?;
    let graph = KnowledgeGraph::new(sentences, KnowledgeGraph::empty()?.links().clone())?;
    let words = AstNode::OuterRow
        .unwind(gql_split(gql_col("s", "text"), lit(" ")), "word")
        .order_by([OrderItem::asc(gql_var("word"))]);
    let pages = matching(node("s").with_label("Sentence"), [])
        .with_collect(words.clone().limit(2), gql_var("word"), "first")
        .with_collect(words.skip(2).limit(2), gql_var("word"), "second")
        // This branch reads a previous page instead of the sentence.
        .with_exists(
            AstNode::OuterRow.unwind(gql_var("second"), "rest"),
            "has_more",
        );
    let query = gql_return!(pages;
        sentence = gql_col("s", "text"),
        first = gql_var("first"),
        second = gql_var("second"),
        has_more = gql_var("has_more"),
    );
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    runner.run()?;
    let result = runner.results().unwrap().dataframe();
    println!("Alphabetical pages per sentence\n{result}");
    for (i, expected) in [
        (&["away", "flies"][..], &["time"][..]),
        (&["birds", "sing"], &["softly"]),
        (&["fly"], &[]),
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(
            result.column("has_more")?.bool()?.get(i),
            Some(!expected.1.is_empty())
        );
        for (page, (name, words)) in [("first", expected.0), ("second", expected.1)]
            .into_iter()
            .enumerate()
        {
            let list = result.column(name)?.list()?.get_as_series(i).unwrap();
            assert_eq!(list.str()?.into_no_null_iter().collect::<Vec<_>>(), words);
            let indices = runner.provenance()[i].subqueries[page]
                .witnesses
                .iter()
                .map(|w| w.occurrences[0].index)
                .collect::<Vec<_>>();
            println!("Sentence {} {name} page from positions {indices:?}", i + 1);
        }
    }
    Ok(())
}
