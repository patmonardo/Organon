//! A Feature appropriate to a Model: Form, accumulated content, and realization.
//!
//! Question: What makes a Feature appropriate to a Model?
//! Compare Form, accumulated Essence, and the actual input before deciding what can appear.
//! Layer: Kernel. Target: conceptual validity checked against actual execution.
//! cargo run -p gds --example dataset_mf_feature_gql_appropriateness
use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::{
    base_frame::{kg::KnowledgeGraph, statement::Statement},
    core::frame::ConceptDriver,
    dsl::functions::graph::{matching, node, outgoing},
    feature::{
        featstruct::{format_featstruct, FeatDict, FeatStruct, FeatValue},
        Feature, FeatureFrames,
    },
    meta_frame::MetaFrame,
    model::{MeaningSchema, ModelFrames, ModelId, ModelKind, ModelSpec, ModelView},
    plan::{EvalMode, JudgmentInput, Plan, PlanEnv},
};
use gds::{gql_return, tbl_def};

fn model(name: &str) -> ModelSpec {
    ModelSpec {
        id: ModelId(name.into()),
        kind: ModelKind::FeatureModel,
        input: ModelView::Tokens,
        output: ModelView::Features,
        description: Some("Text measurement under a declared unit".into()),
    }
}

// This is supplied structural content about the Model. It is not inferred from
// the expression, a Rust type, or a column dtype.
fn unit(value: &str) -> FeatStruct {
    FeatStruct::Dict(FeatDict::from([("unit".into(), FeatValue::text(value))]))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("What makes a Feature appropriate to a Model?\n");

    println!("1. GQL supplies two Documents to an ML measurement program.");
    let nodes = tbl_def!((id: ["a", "b"]),
        (label: ["Document", "Document"]), (text: ["café", "judgment"]))?;
    let graph = KnowledgeGraph::new(nodes, KnowledgeGraph::empty()?.links().clone())?;
    let query = gql_return!(matching(node("d").with_label("Document"), []);
        d.id as document, d.text as text);
    let input = Statement::new(query, graph.sources()).run_base(None, None)?;
    println!("{}", input.dataframe().dataframe());

    println!("\n2. The Model's Form licenses unit = characters or bytes.");
    let form = MeaningSchema::new().atoms("unit", ["characters", "bytes"]);
    let characters = JudgmentInput::optional(
        Feature::additive("chars", col("text").str().len_chars()),
        unit("characters"),
    );
    let bytes = JudgmentInput::optional(
        Feature::additive("bytes", col("text").str().len_bytes()),
        unit("bytes"),
    );
    let unsupported = JudgmentInput::optional(
        Feature::additive("unsupported", lit(0u32)),
        unit("syllables"),
    );
    let missing = JudgmentInput::optional(
        Feature::additive("missing", col("absent_text").str().len_chars()),
        unit("characters"),
    );
    let proposals = vec![characters, bytes.clone(), unsupported, missing];
    for proposal in &proposals {
        if let Some(mark) = &proposal.featstruct {
            let violations = form.check(mark);
            println!(
                "  {} proposes {}: {}",
                proposal.feature.name().unwrap_or("unnamed"),
                format_featstruct(mark),
                if violations.is_empty() {
                    "appropriate to Form".into()
                } else {
                    violations
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join("; ")
                }
            );
        }
    }
    println!("These checks concern the supplied proposals, not the meaning of their expressions.");
    println!("unsupported is a constant placeholder; it does not implement syllable counting.");

    println!("\n3. Choose character measurement by submitting chars first.");
    println!("No seed is supplied. Its accepted mark establishes unit=characters in accumulated Model content.");
    println!("unit is Model-level content here, not a column asserted of each input row.");
    let meta = MetaFrame::build(
        model("character-measurement"),
        None,
        proposals,
        Plan::from_base(input.clone())
            .named("count-characters")
            .project(["document", "text", "chars"]),
    )?
    .with_schema(form.clone());
    let stage = meta.materialize(&PlanEnv::new(), EvalMode::Fit)?;
    println!("Result:\n{}", stage.appearance().table().dataframe());
    println!("café has 4 Unicode scalar values; judgment has 8.");
    println!("\nThe three refusals have different grounds:");
    for refusal in stage.admission().refused() {
        println!(
            "  {} — {}\n    {}",
            refusal.feature,
            refusal.reason.as_str(),
            refusal.ground
        );
    }
    println!("bytes: licensed by Form, but contradicts the already accumulated unit=characters.");
    println!("unsupported: unit=syllables is outside the declared Form, even though a constant can execute.");
    println!(
        "missing: its unit is appropriate and compatible, but absent_text is not in the input."
    );

    println!("\n4. Read the Model's Form and Feature decisions through GQL.");
    let model_frames = ModelFrames::from_materialization(&stage).frames()?;
    let query = gql_return!(matching(node("a").with_label("Attribute"), [
        outgoing("r", node("v").with_label("Meaning")).with_type("ALLOWS"),
    ]); a.name as attribute, v.value as permitted_meaning);
    println!(
        "Declared Form:\n{}",
        model_frames
            .query::<ModelFrames>("form", query, None)?
            .dataframe()
            .dataframe()
    );
    let feature_frames = FeatureFrames::from_materialization(&stage).frames()?;
    let query = gql_return!(matching(node("f").with_label("Feature"), []);
        f.name as feature, f.status as decision, f.ground as ground);
    println!(
        "Recorded decisions:\n{}",
        feature_frames
            .query::<FeatureFrames>("dependencies", query, None)?
            .dataframe()
            .dataframe()
    );
    println!("These graph views observe the Form and decisions; they do not decide admission.");

    println!("\n5. Give the same bytes Feature a separate Model with the same Form.");
    let alternative = MetaFrame::build(
        model("byte-measurement"),
        None,
        vec![bytes],
        Plan::from_base(input)
            .named("count-bytes")
            .project(["document", "text", "bytes"]),
    )?
    .with_schema(form)
    .materialize(&PlanEnv::new(), EvalMode::Fit)?;
    println!("{}", alternative.appearance().table().dataframe());
    println!("Now bytes is admitted. café occupies 5 UTF-8 bytes; judgment occupies 8.");
    println!("The Feature is unchanged; its Model context differs.");
    println!(
        "To combine both units in one Model, declare separate structural attributes for them."
    );
    println!("A single Model-level unit cannot simultaneously be characters and bytes.");
    println!(
        "\nInspect the character-measurement stage:\n{}",
        stage.inspect()
    );
    println!("GQL supplied the Base; ML authored the measurements and preserved their grounds.");
    println!("Nothing was saved or changed in the source graph.");
    Ok(())
}
