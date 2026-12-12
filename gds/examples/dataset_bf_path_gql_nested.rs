//! Does every requested term have at least one occurrence in the sentence?
//! cargo run -p gds --example dataset_bf_path_gql_nested
use gds::collections::dataframe::{lit, GDSDataFrame, GDSPlan};
use gds::collections::dataset::base_frame::{
    compute::Runner, gql_ir::Reducer, kg::KnowledgeGraph, source_provider::SourceValue,
    statement::Statement,
};
use gds::collections::dataset::dsl::functions::graph::{
    gql_all, gql_any, gql_arg, gql_col, gql_filter, gql_map, gql_none, gql_split, gql_sum_where,
    gql_var, matching, node,
};
use gds::{gql_return, gql_with, tbl_def};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let questions = tbl_def!(
        (id: ["q1", "q2", "q3"]),
        (label: ["Question", "Question", "Question"]),
        (text: ["birds sing sing", "birds sing sing", "fly fly"]),
        (terms: ["birds sing", "birds fly", "fly"]),
    )?;
    let graph = KnowledgeGraph::new(questions, KnowledgeGraph::empty()?.links().clone())?;
    let input = matching(node("q").with_label("Question"), []);
    let query = gql_with!(input;
        words = gql_split(gql_col("q", "text"), lit(" ")),
        terms = gql_split(gql_col("q", "terms"), lit(" ")),
    );
    let query = gql_return!(query;
        terms = gql_var("terms"),
        counts = gql_map(gql_var("terms"), |term|
            gql_sum_where(gql_var("words"), |word| word.eq(term), |_| lit(1i64))),
        covered = gql_all(gql_var("terms"), |term|
            gql_any(gql_var("words"), |word| word.eq(term))),
        missing = gql_filter(gql_var("terms"), |term|
            gql_none(gql_var("words"), |word| word.eq(term))),
    );
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    runner.run()?;
    let base = runner.base().unwrap();
    println!("{}", base.dataframe().dataframe());
    for i in 0..base.row_count() {
        let cells = runner.trace_row(i)?;
        let covered = &cells["covered"];
        for source in &covered.bindings {
            print!(
                "q.{} = {:?}  ",
                source.reference.property,
                source.value.str()?.get(0).unwrap()
            );
        }
        println!("-> covered = {}", covered.value.get(0)?);
        let missing = cells["missing"].value.list()?.get_as_series(0).unwrap();
        assert_eq!(covered.value.bool()?.get(0), Some(missing.is_empty()));
    }
    let replay = GDSPlan::from_bytes(&base.path().plan().to_bytes()?)?;
    assert_eq!(
        GDSDataFrame::new(replay.lazy().collect()?).fingerprint(),
        base.node().fingerprint()
    );
    corpus_coverage()
}

// Moving the sentence quantifier outside the term quantifier asks for
// one sentence that can witness all the requested terms at once.
fn corpus_coverage() -> Result<(), Box<dyn std::error::Error>> {
    let sentences = tbl_def!(
        (id: ["s1", "s2"]),
        (label: ["Sentence", "Sentence"]),
        (text: ["birds sing", "birds fly"]),
    )?;
    let graph = KnowledgeGraph::new(sentences, KnowledgeGraph::empty()?.links().clone())?;
    let corpus = matching(node("s"), []).with_aggregates(
        [],
        [Reducer::Collect.of(gql_split(gql_col("s", "text"), lit(" ")), "sentences")],
    );
    let query = gql_with!(corpus; terms = gql_split(gql_arg("terms"), lit(" ")));
    let query = gql_return!(query;
        terms = gql_var("terms"),
        across = gql_all(gql_var("terms"), |term|
            gql_any(gql_var("sentences"), |sentence|
                gql_any(sentence, |word| word.eq(term)))),
        together = gql_any(gql_var("sentences"), |sentence|
            gql_all(gql_var("terms"), |term|
                gql_any(sentence, |word| word.eq(term)))),
        witnesses = gql_filter(gql_var("sentences"), |sentence|
            gql_all(gql_var("terms"), |term|
                gql_any(sentence, |word| word.eq(term)))),
    );
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    println!("Corpus contains ‘birds sing’ and ‘birds fly’");
    for terms in ["sing fly", "birds sing", "birds swim"] {
        runner.set_args(Some(
            [("terms".into(), SourceValue::String(terms.into()))].into(),
        ));
        runner.run()?;
        println!("{}", runner.results().unwrap().dataframe());
        let cells = runner.trace_row(0)?;
        let witnesses = cells["witnesses"].value.list()?.get_as_series(0).unwrap();
        assert_eq!(
            cells["together"].value.bool()?.get(0),
            Some(!witnesses.is_empty())
        );
    }
    Ok(())
}
