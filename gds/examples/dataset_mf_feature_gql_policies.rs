//! GQL supplies relationship occurrences; one ML recipe supports two policies.
//!
//! Question: What does the same Feature recipe determine under two policies?
//! Preserve matched Link identities and distinguish Feature admission from row selection.
//! Layer: Kernel. Target: conceptual validity through visible execution.
//! cargo run -p gds --example dataset_mf_feature_gql_policies
use gds::collections::dataframe::{col, lit, pl::DataType};
use gds::collections::dataset::{
    base_frame::{kg::KnowledgeGraph, statement::Statement, BaseFrame},
    dsl::functions::graph::{matching, node, outgoing},
    feature::Feature,
    meta_frame::MetaFrame,
    model::{ModelId, ModelKind, ModelSpec, ModelView},
    plan::{EvalMode, JudgmentInput, Plan, PlanEnv},
};
use gds::{gql_return, tbl_def};

// Our small internal ML recipe is an ordinary Rust function. Both uses below
// receive the same definitions, with only the authored minimum changing.
fn review_policy(input: BaseFrame, minimum: i64) -> Result<MetaFrame, Box<dyn std::error::Error>> {
    let model = ModelSpec {
        id: ModelId("topic-review".into()),
        kind: ModelKind::FeatureModel,
        input: ModelView::Tokens,
        output: ModelView::Features,
        description: Some("A review policy over Document–Topic relationship occurrences".into()),
    };
    let features = vec![
        // Deliberately authored before its providers: dependency order is derived.
        JudgmentInput::contingent(Feature::additive(
            "selected",
            col("score").gt_eq(lit(minimum)),
        )),
        JudgmentInput::contingent(Feature::additive(
            "chars",
            col("text").str().len_chars().cast(DataType::Int64),
        )),
        JudgmentInput::contingent(Feature::additive(
            "score",
            col("weight") * lit(2i64) + col("chars"),
        )),
    ];
    Ok(MetaFrame::build(
        model,
        None,
        features,
        Plan::from_base(input)
            .named(format!("review-at-least-{minimum}"))
            .select_where("selected")
            .project(["document", "topic", "evidence", "text", "weight", "score"]),
    )?)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("What does the same Feature recipe determine under two policies?\n");

    println!("1. Start with Documents, Topics, and weighted ABOUT Links.");
    let nodes = tbl_def!(
        (id: ["d1", "d2", "t1", "t2"]),
        (label: ["Document", "Document", "Topic", "Topic"]),
        (text: ["judgment", "concept", "Logic", "Corpus"])
    )?;
    let links = tbl_def!(
        (id: ["e1", "e2", "e3", "e4"]),
        (source: ["d1", "d1", "d2", "d2"]),
        (target: ["t1", "t1", "t1", "t2"]),
        (kind: ["ABOUT", "ABOUT", "ABOUT", "ABOUT"]),
        (weight: i64 => [5, 3, 4, 9])
    )?;
    println!("{}", links.dataframe());
    let graph = KnowledgeGraph::new(nodes, links)?;

    println!("\n2. GQL selects relationship occurrences about the Topic named Logic.");
    println!("MATCH (d:Document)-[r:ABOUT]->(t:Topic {{text: 'Logic'}})");
    println!("RETURN d.id, t.id, r.id, d.text, r.weight\n");
    let query = gql_return!(matching(node("d").with_label("Document"), [
        outgoing("r", node("t").with_label("Topic")
            .with_property("text", lit("Logic"))).with_type("ABOUT"),
    ]); d.id as document, t.id as topic, r.id as evidence,
        d.text as text, r.weight as weight);
    let input = Statement::new(query, graph.sources()).run_base(None, None)?;
    let input_fingerprint = input.fingerprint();
    println!("{}", input.dataframe().dataframe());
    println!("d1 occurs twice: e1 and e2 are distinct Links, not duplicate Documents to discard.");
    println!("e4 points to Corpus and therefore does not enter this BaseFrame.");

    println!("\n3. Define an ML review recipe over those GQL bindings.");
    println!("  chars    := character count of text");
    println!("  score    := weight * 2 + chars");
    println!("  selected := score >= minimum");
    println!("The Plan selects by selected and projects the review columns.");
    println!("The weights and score are authored review conventions, not truth values.");
    println!("No aggregation is implied: each evidence Link is evaluated separately.");

    let env = PlanEnv::new();
    let broad = review_policy(input.clone(), 14)?.materialize(&env, EvalMode::Fit)?;
    let focused = review_policy(input.clone(), 16)?.materialize(&env, EvalMode::Fit)?;
    println!(
        "\n4. Reuse the recipe with minimum 14:\n{}",
        broad.appearance().table().dataframe()
    );
    println!("e1 scores 18; e2 scores 14; e3 scores 15. All three qualify.");
    println!(
        "\nReuse it with minimum 16:\n{}",
        focused.appearance().table().dataframe()
    );
    println!("Only e1 qualifies. The same Document's e2 occurrence does not.");
    println!("Both policies admit the same Feature definitions:");
    println!("  broad:   {:?}", broad.admission().admitted());
    println!("  focused: {:?}", focused.admission().admitted());
    println!("A row failing selected is filtered by Plan; it is not a refused Feature.");

    println!(
        "\n5. Inspect the focused policy and its BaseFrame realization.\n{}",
        focused.inspect()
    );
    println!(
        "Replay its complete Path:\n{}",
        focused.base().path().collect()?.dataframe().dataframe()
    );
    println!("GQL selected the relationship context; ML supplied the review policy.");
    println!("The resulting BaseFrame Path retains both computations.");
    println!(
        "Original input unchanged: {}",
        input.fingerprint() == input_fingerprint
    );
    println!("The example saves no files and changes no graph records.");
    Ok(())
}
