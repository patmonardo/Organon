//! Can an average effect of zero hide a change in every token?
//! Kernel / conceptual validity, with GQL evidence and a two-level factorial design.
//! cargo run -p gds --example dataset_mf_plan_factorial
use gds::collections::dataframe::{col, lit, pl::DataType, when};
use gds::collections::dataset::{
    base_frame::{kg::KnowledgeGraph, statement::Statement},
    dsl::functions::graph::{matching, node, outgoing},
    model::{MeaningSchema, ModelId, ModelKind, ModelSpec, ModelView},
    plan::{ExperimentalDesign, Invariance, Plan, PlanEnv},
};
use gds::{gql_return, meta_frame, tbl_def};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Specify the question before collecting the observations.
    let form = MeaningSchema::new()
        .flag("lowercase")
        .flag("strip_period")
        .flag("correct");
    let design = ExperimentalDesign::factorial("token", ("correct", DataType::Boolean))
        .factor("lowercase", [false, true])
        .factor("strip_period", [false, true])
        .hold("spelling", DataType::String)
        .hold("expected", DataType::String)
        .test_invariance("lowercase");
    println!(
        "Does lowercasing leave recognition unchanged?\n{}",
        design.matrix(&form)?.dataframe().dataframe()
    );

    // Three occurrences, including a common noun and a proper name.
    let nodes = tbl_def!(
        (id: ["fruit", "word", "company"]),
        (label: ["Token", "Token", "Token"]),
        (spelling: ["Apple.", "Word.", "Apple"]),
        (expected: ["apple", "word", "Apple"]),
    )?;
    let graph = KnowledgeGraph::new(nodes, KnowledgeGraph::empty()?.links().clone())?;
    let tokens = matching(node("t").with_label("Token"), []);
    let roster = gql_return!(tokens.clone(); t.id as token);
    let roster = Statement::new(roster, graph.sources()).run_base(None, None)?;
    let design = design.population(&roster)?;
    let query = gql_return!(tokens; t.id as token, t.spelling as spelling, t.expected as expected);
    let observations = Statement::new(query, graph.sources()).run_base(None, None)?;
    println!("Fixed evidence\n{}", observations.dataframe().dataframe());

    let model = meta_frame! {
        model: ModelSpec {
            id: ModelId("token-recognition".into()), kind: ModelKind::FeatureModel,
            input: ModelView::Tokens, output: ModelView::Features, description: None,
        },
        features: {
            "cased" => when(col("lowercase")).then(col("spelling").str().to_lowercase()).otherwise(col("spelling")),
            "candidate" => when(col("strip_period")).then(col("cased").str().strip_suffix(lit("."))).otherwise(col("cased")),
            "correct" => col("candidate").eq(col("expected")),
        },
        plan: Plan::from_base(observations).named("recognition"),
    }?.with_schema(form);
    let env = PlanEnv::new();
    let study = model.factorial(design, &env)?;
    for (index, review) in study.review().iter().enumerate() {
        println!("Trial {index} admits {:?}", review.admission.admitted());
    }
    let result = study.run()?;
    let evidence = result.evidence?;
    let effects = evidence.effects()?;
    for effect in &effects {
        println!("{}  {:+.3}", effect.factors.join(" × "), effect.estimate);
    }
    assert!(effects[0].estimate.abs() < 1e-12);
    assert!((effects[2].estimate - 1.0 / 3.0).abs() < 1e-12);

    let report = &evidence.judgments()[0];
    assert_eq!(report.factor, "lowercase");
    assert_eq!(report.verdict, Invariance::Refuted);
    println!(
        "Invariance is {:?}. Each row changes only the lowercase setting.\n{}",
        report.verdict,
        report.comparisons.dataframe().dataframe()
    );

    // Inspect the actual admission graph of the trial with both rules on.
    let why = gql_return!(matching(node("reader").with_label("Feature"), [
        outgoing("r", node("provider").with_label("Feature")).with_type("DEPENDS_ON"),
    ]); reader.name as reader, provider.name as provider);
    let dependencies = Statement::new(why, result.trials[3].stage_sources()?).run(None, None)?;
    assert_eq!(dependencies.height(), 4);
    println!("Trial 3 dependencies\n{}", dependencies.dataframe());
    Ok(())
}
