//! Kernel experiment in conceptual validity. Compare recalled history with the
//! Seed that conditions the next judgment, using two trials over one saved End.
//! cargo run -p gds --example dataset_mf_model_seed_workspace
use std::path::Path;

use gds::collections::dataframe::lit;
use gds::collections::dataset::{
    core::folder::FrameFolder,
    feature::{
        featstruct::{format_featstruct, FeatStruct, FeatValue},
        Feature,
    },
    meta_frame::MetaFrame,
    plan::{EvalMode, JudgmentInput, Plan, PlanEnv},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dot = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/collections/dataset/dataset_frame_folder");
    let folder = FrameFolder::open(dot)?;
    println!("Recall the saved history\n{}", folder.inspect()?);
    let resumed = folder.resume()?;
    let spec = resumed.model.spec.clone();
    let form = resumed
        .model
        .schema
        .clone()
        .ok_or("fixture has no Model Form")?;
    let plural = || {
        JudgmentInput::optional(
            Feature::additive("plural", lit(true)),
            FeatStruct::Dict([("num".into(), FeatValue::text("pl"))].into()),
        )
    };

    // Both trials use the saved appearance, the same Form, and a fresh
    // proposal. Resuming carries the evidenced Essence in as the Seed.
    let carry = resumed.then(spec.clone(), vec![plural()], |plan| {
        plan.named("review-plural")
    })?;
    let release = MetaFrame::build(
        spec,
        None,
        vec![plural()],
        Plan::from_dataset(resumed.appearance.clone()).named("review-plural"),
    )?
    .with_schema(form)
    .with_seed_force(resumed.model.seed_force);

    let env = PlanEnv::new();
    for (label, trial) in [
        ("Carry the saved Seed", carry),
        ("Begin without that Seed", release),
    ] {
        let seed = trial.essence().seed.as_ref().map(format_featstruct);
        println!("\n{label}\nSeed {}", seed.as_deref().unwrap_or("(none)"));
        let stage = trial.materialize(&env, EvalMode::Fit)?;
        println!("{}", stage.inspect());
        println!("{}", stage.appearance().table().dataframe());
    }

    println!("The recorded refusal remains available in the saved history.");
    println!("The current decision is made afresh under each trial's Seed.");
    println!("These workspace trials were evaluated in memory.");
    Ok(())
}
