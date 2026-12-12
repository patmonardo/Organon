//! Which predicate selected the sentence label?
//! cargo run -p gds --example dataset_bf_path_gql_case
use gds::collections::dataframe::{lit, GDSExpr};
use gds::collections::dataset::base_frame::{
    compute::Runner, kg::KnowledgeGraph, source_provider::SourceValue, statement::Statement,
};
use gds::collections::dataset::dsl::functions::graph::{
    gql_all, gql_any, gql_arg, gql_case, gql_col, gql_single, gql_split, gql_var, matching, node,
};
use gds::{gql_return, gql_with, tbl_def};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sentences = tbl_def!(
        (id: ["s1", "s2", "s3", "s4"]),
        (label: ["Sentence", "Sentence", "Sentence", "Sentence"]),
        (text: ["birds sing sing", "birds fly", "sing", "sing sing"]),
    )?;
    let graph = KnowledgeGraph::new(sentences, KnowledgeGraph::empty()?.links().clone())?;
    let input = matching(node("s").with_label("Sentence"), []);
    let query = gql_with!(input; words = gql_split(gql_col("s","text"),lit(" ")));
    let words = gql_var("words");
    let target = |word: GDSExpr| word.eq(gql_arg("target"));
    // A one-word sentence can satisfy both all and single. The first match wins.
    let usage = gql_case(gql_all(words.clone(), target), lit("only"))
        .when(gql_single(words.clone(), target), lit("once"))
        .when(gql_any(words, target), lit("repeated"))
        .otherwise(lit("absent"));
    let query = gql_return!(query; sentence = gql_col("s","text"), usage = usage);
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    for word in ["sing", "birds"] {
        runner.set_args(Some(
            [("target".into(), SourceValue::String(word.into()))].into(),
        ));
        runner.run()?;
        let base = runner.base().unwrap();
        println!("Target {word:?}\n{}", base.dataframe().dataframe());
        for i in 0..base.row_count() {
            let cells = runner.trace_row(i)?;
            let usage = &cells["usage"];
            let path = ["all", "single", "any"]
                .into_iter()
                .zip(usage.case_path)
                .map(|(name, outcome)| {
                    format!(
                        "{name}={}",
                        match outcome {
                            Some(true) => "true",
                            Some(false) => "false",
                            None => "null",
                        }
                    )
                })
                .collect::<Vec<_>>();
            println!(
                "  {:?}  {}  -> {}",
                cells["sentence"].value.str()?.get(0).unwrap(),
                path.join(", "),
                usage.value.str()?.get(0).unwrap()
            );
        }
        assert_eq!(
            base.path().collect()?.fingerprint(),
            base.node().fingerprint()
        );
    }
    Ok(())
}
