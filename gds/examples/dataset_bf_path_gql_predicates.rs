//! Compare four finite-list predicates against the matching tokens.
//! cargo run -p gds --example dataset_bf_path_gql_predicates
use gds::collections::dataframe::{lit, GDSExpr};
use gds::collections::dataset::base_frame::{
    compute::Runner, kg::KnowledgeGraph, source_provider::SourceValue, statement::Statement,
};
use gds::collections::dataset::dsl::functions::graph::{
    gql_all, gql_any, gql_arg, gql_col, gql_filter, gql_map, gql_none, gql_single, gql_split,
    gql_var, matching, node,
};
use gds::{gql_return, gql_with, tbl_def};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sentences = tbl_def!(
        (id: ["s1", "s2", "s3"]),
        (label: ["Sentence", "Sentence", "Sentence"]),
        (text: ["birds sing sing", "birds fly", "sing"]),
    )?;
    let graph = KnowledgeGraph::new(sentences, KnowledgeGraph::empty()?.links().clone())?;
    let input = matching(node("s").with_label("Sentence"), []);
    let query = gql_with!(input; words = gql_split(gql_col("s","text"),lit(" ")));
    let words = gql_var("words");
    let is_target = |word: GDSExpr| word.eq(gql_arg("target"));
    let hits = gql_filter(words.clone(), is_target);
    let query = gql_return!(query;
        sentence = gql_col("s", "text"),
        hits = gql_map(hits, |word| word.str().to_lowercase()),
        any = gql_any(words.clone(), is_target),
        all = gql_all(words.clone(), is_target),
        none = gql_none(words.clone(), is_target),
        single = gql_single(words, is_target),
    );
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    for target in ["sing", "birds"] {
        runner.set_args(Some(
            [("target".into(), SourceValue::String(target.into()))].into(),
        ));
        runner.run()?;
        let base = runner.base().unwrap();
        println!("Target word {target:?}\n{}", base.dataframe().dataframe());
        let row = runner.trace_row(0)?;
        let source = &row["single"].bindings[0];
        println!(
            "  {}.{} = {:?} gives single = {:?}",
            source.reference.alias,
            source.reference.property,
            source.value.str()?.get(0).unwrap(),
            row["single"].value.bool()?.get(0).unwrap()
        );
        assert_eq!(
            base.path().collect()?.fingerprint(),
            base.node().fingerprint()
        );
    }
    Ok(())
}
