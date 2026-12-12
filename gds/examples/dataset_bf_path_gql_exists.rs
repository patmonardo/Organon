//! Which sentences contain a token whose lemma is "sing"?
//! cargo run -p gds --example dataset_bf_path_gql_exists
use gds::collections::dataframe::lit;
use gds::collections::dataset::base_frame::{
    compute::Runner,
    gql_ir::{ExpressionItem, Reducer},
    kg::KnowledgeGraph,
    source_provider::SourceValue,
    statement::Statement,
};
use gds::collections::dataset::dsl::functions::graph::{
    gql_any, gql_arg, gql_col, gql_var, matching, node, outgoing,
};
use gds::{gql_return, tbl_def};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let nodes = tbl_def!(
        (id: ["s1", "s2", "t1", "t2", "t3", "l1"]),
        (label: ["Sentence", "Sentence", "Token", "Token", "Token", "Lemma"]),
        (text: ["Sing, sing!", "Fly!", "Sing", "sing", "Fly", "sing"]),
        (lemma: ["", "", "sing", "sing", "fly", ""]),
    )?;
    let links = tbl_def!(
        (id: ["a", "b", "c", "d", "e"]),
        (source: ["s1", "s1", "s2", "t1", "t2"]),
        (target: ["t1", "t2", "t3", "l1", "l1"]),
        (kind: ["CONTAINS", "CONTAINS", "CONTAINS", "HAS_LEMMA", "HAS_LEMMA"]),
    )?;
    let graph = KnowledgeGraph::new(nodes, links)?;
    let sentences = matching(node("s").with_label("Sentence"), []);
    let tokens = matching(
        node("s"),
        [outgoing("r", node("t").with_label("Token")).with_type("CONTAINS")],
    );
    let occurrence = tokens
        .clone()
        .where_expr(gql_col("t", "lemma").eq(gql_arg("lemma")));
    let evidence = sentences
        .clone()
        .with_exists(occurrence.clone(), "found")
        .with_count(occurrence.clone(), "count")
        .with_collect(occurrence.clone(), gql_col("t", "text"), "forms");
    let query = gql_return!(evidence;
        sentence = gql_col("s", "text"),
        found = gql_var("found"),
        count = gql_var("count"),
        forms = gql_var("forms"),
        exact = gql_any(gql_var("forms"), |form| form.eq(gql_arg("lemma"))),
    );
    let args = [("lemma".into(), SourceValue::String("sing".into()))].into();
    let mut runner =
        Runner::new(Statement::new(query, graph.sources()), Some(args)).with_provenance();
    runner.run()?;
    let result = runner.results().unwrap();
    println!("Evidence for lemma 'sing'\n{}", result.dataframe());
    assert_eq!(result.row_count(), 2);
    let counts = result.dataframe().column("count")?.u32()?;
    assert_eq!(counts.into_no_null_iter().collect::<Vec<_>>(), [2, 0]);
    assert_eq!(
        runner.trace_row(0)?["forms"].bindings[0]
            .binding
            .id
            .as_deref(),
        Some("s1")
    );

    // A global count per sentence and the lemmas repeated in that sentence.
    let totals = occurrence
        .clone()
        .with_aggregates([], [Reducer::Count.of(gql_col("t", "id"), "n")]);
    let repeated = tokens
        .clone()
        .with_aggregates(
            [ExpressionItem::new(gql_col("t", "lemma"), "lemma")],
            [Reducer::Count.of(gql_col("t", "id"), "n")],
        )
        .where_expr(gql_var("n").gt(lit(1u32)));
    let evidence = sentences
        .clone()
        .with_collect(totals, gql_var("n"), "sing_counts")
        .with_collect(repeated, gql_var("lemma"), "repeated");
    let query = gql_return!(evidence;
        sentence = gql_col("s","text"),
        sing_counts = gql_var("sing_counts"),
        repeated = gql_var("repeated"),
    );
    let args = [("lemma".into(), SourceValue::String("sing".into()))].into();
    let mut runner =
        Runner::new(Statement::new(query, graph.sources()), Some(args)).with_provenance();
    runner.run()?;
    println!(
        "Per-sentence aggregation\n{}",
        runner.results().unwrap().dataframe()
    );
    let repeated = &runner.provenance()[0].subqueries[1].witnesses[0];
    let tokens_in_group: Vec<_> = repeated
        .rows()
        .map(|row| row.binding("t").unwrap().id.as_deref().unwrap())
        .collect();
    assert_eq!(tokens_in_group, ["t1", "t2"]);
    println!("Repeated lemma supported by {tokens_in_group:?}");
    let empty = &runner.provenance()[1].subqueries[0].witnesses[0];
    assert_eq!(empty.rows().len(), 0);
    assert_eq!(empty.values["n"].u32()?.get(0), Some(0));

    // Only “sing” has a linked lemma in this partial lexicon.
    let analysis = matching(
        node("t"),
        [outgoing("analysis", node("l").with_label("Lemma")).with_type("HAS_LEMMA")],
    );
    let evidence = sentences
        .clone()
        .with_collect(
            tokens.clone().with_count(analysis.clone(), "n"),
            gql_var("n"),
            "counts",
        )
        .with_collect(
            tokens.where_exists(analysis),
            gql_col("t", "text"),
            "linked",
        );
    let query = gql_return!(evidence; sentence = gql_col("s","text"), counts = gql_var("counts"), linked = gql_var("linked"));
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    runner.run()?;
    println!(
        "Linked lemma counts per token\n{}",
        runner.results().unwrap().dataframe()
    );
    for sentence in runner.provenance() {
        for token in &sentence.subqueries[0].witnesses {
            let forms = &token.subqueries[0].witnesses;
            let ids = forms
                .iter()
                .map(|row| row.binding("l").unwrap().id.as_deref().unwrap())
                .collect::<Vec<_>>();
            println!(
                "Token {} has linked lemmas {ids:?}",
                token.binding("t").unwrap().id.as_deref().unwrap()
            );
        }
    }
    assert!(
        runner.provenance()[1].subqueries[0].witnesses[0].subqueries[0]
            .witnesses
            .is_empty()
    );

    for (title, input, expected) in [
        (
            "EXISTS",
            sentences.clone().where_exists(occurrence.clone()),
            "Sing, sing!",
        ),
        ("NOT EXISTS", sentences.where_not_exists(occurrence), "Fly!"),
    ] {
        let query = gql_return!(input; sentence = gql_col("s", "text"));
        let args = [("lemma".into(), SourceValue::String("sing".into()))].into();
        let mut runner =
            Runner::new(Statement::new(query, graph.sources()), Some(args)).with_provenance();
        runner.run()?;
        let result = runner.results().unwrap();
        println!("{title} for lemma 'sing'\n{}", result.dataframe());
        assert_eq!(result.row_count(), 1);
        assert_eq!(
            result.dataframe().column("sentence")?.str()?.get(0),
            Some(expected)
        );
    }
    Ok(())
}
