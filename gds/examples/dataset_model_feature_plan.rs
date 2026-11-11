//! Dataset Model → Feature → Plan: the three boxes end to end, with additive Features.
//!
//! A Feature is additive: it only adds a column, so Features compose and each can
//! be checked against the schema Polars resolves at the point where it applies.
//! This example runs one Model through all three boxes and shows the four ways a
//! feature can come out:
//!
//!   - applied (and one that reads a column an earlier feature added),
//!   - refused because it is not additive (a `select` drops columns),
//!   - refused because it does not resolve against the frame (a missing column),
//!   - impossible, because its mark contradicts the model's essence.
//!
//! Run with:
//!   cargo run -p gds --example dataset_model_feature_plan

use gds::collections::dataframe::{col, lit, GDSLazyFrame};
use gds::collections::dataset::prelude::*;
use gds::tbl_def;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("== Dataset Model -> Feature -> Plan ==");
    println!();

    stage(
        0,
        "Frame",
        "The DataFrame body: tokens with their part of speech.",
    );
    let table = tbl_def!(
        (term_id: i64 => [1, 2, 3]),
        (token: ["concept", "judgment", "syllogism"]),
        (pos: ["noun", "noun", "noun"]),
    )?;
    let dataset = Dataset::new(table);
    println!("columns: {:?}", dataset.column_names());
    println!();

    stage(
        1,
        "Model",
        "The model's prior essential commitment: every term is a noun.",
    );
    let noun = parse_featstruct("[pos='noun']").expect("valid featstruct");
    let verb = parse_featstruct("[pos='verb']").expect("valid featstruct");
    let spec = ModelSpec {
        id: ModelId("example.tagger".to_string()),
        kind: ModelKind::Tagger,
        input: ModelView::Tokens,
        output: ModelView::Tags,
        description: None,
    };
    println!("seed: {}", format_featstruct(&noun));
    println!();

    stage(
        2,
        "Features",
        "Each Feature adds one named column. The last three are the ones that go wrong.",
    );
    let source = || PlanSource::Value(dataset.clone());
    let token_len = Feature::additive(source(), "token_len", col("token").str().len_chars());
    let is_long = Feature::additive(source(), "is_long", col("token_len").gt(lit(7_u32)));
    let only_token = Feature::new(Plan::new(source()).select([col("token")])).named("only_token");
    let lemma_len = Feature::additive(source(), "lemma_len", col("lemma").str().len_chars());
    let verb_flag = Feature::additive(source(), "verb_flag", col("term_id").gt(lit(0_i64)));
    for feature in [&token_len, &is_long, &only_token, &lemma_len, &verb_flag] {
        println!(
            "  {:<10} additive: {}",
            feature.name().unwrap_or("<anon>"),
            feature.is_additive()
        );
    }
    println!();

    stage(
        3,
        "Box 1: prepare_model",
        "Unify each mark against the essence and stamp a modality.",
    );
    let essence = prepare_model(
        spec,
        Some(noun.clone()),
        vec![
            FeatureMark::required(token_len, noun.clone()),
            FeatureMark::contingent(is_long),
            FeatureMark::contingent(only_token),
            FeatureMark::contingent(lemma_len),
            FeatureMark::required(verb_flag, verb),
        ],
    )
    .expect("prepared");
    for step in &essence.report.steps {
        println!(
            "  {:<10} {:?} - {}",
            step.feature_name.as_deref().unwrap_or("<anon>"),
            step.modality,
            step.note
        );
    }
    println!();

    stage(
        4,
        "Box 2: execute_essence",
        "Admit each feature: additive, and it must resolve against the frame.",
    );
    let (image, execution) = realize_from_essence(
        &essence,
        dataset.lazy().into_lazyframe(),
        &ImageOptions::default(),
    );
    for feature in &execution.features {
        println!(
            "  {:<10} {:?}",
            feature.name.as_deref().unwrap_or("<anon>"),
            feature.action
        );
        if let Some(ground) = &feature.ground {
            println!("             ground: {ground}");
        }
    }
    println!();

    stage(
        5,
        "Box 3: image",
        "The model's self-knowledge as tables: refusals are rows, not silence.",
    );
    for row in &image.tables.features {
        println!("  feature     {:<10} {}", row.label, row.kind);
    }
    for row in &image.tables.constraints {
        println!("  constraint  {:<24} {}", row.language, row.text);
    }
    println!();

    stage(
        6,
        "Plan: the result",
        "What Polars resolves is what runs: the schema before collect equals the columns after.",
    );
    let plan = GDSLazyFrame::new(execution.lazyframe.clone()).plan();
    let resolved = plan.resolved()?;
    let schema: Vec<String> = resolved
        .schema()
        .iter_names()
        .map(|name| name.to_string())
        .collect();
    println!("resolved schema: {schema:?}");
    let collected = execution.lazyframe.collect()?;
    println!("{collected}");
    let columns: Vec<String> = collected
        .get_column_names()
        .iter()
        .map(|name| name.to_string())
        .collect();
    assert_eq!(schema, columns);

    println!("== done ==");
    Ok(())
}

fn stage(number: u8, name: &str, doctrine: &str) {
    println!("-- Stage {number}: {name} --");
    println!("doctrine: {doctrine}");
}
