//! The MetaFrame is the MetaFrame *of a DataFrame*: this is its own game, with no Corpus and no
//! Language in it. A parts inventory is the domain.
//!
//! The Form defines the table (a column for each attribute it licenses, typed by what it may hold),
//! its rows are judged by the Form (insert, update, delete), a DataFrame that already exists can be
//! taken under a Form, and a revised Form says which rows it would refuse before it is taken. The
//! appearance is an ordinary DataFrame. The relational operators (keep, show, join, group) are
//! bound by the Form: each is measured against it and refused with its ground if it does not allow
//! the step, and each result is again a table with a Form of its own and the sentence that told it.
//! One join is not traditional: through the Form's sort hierarchy, where a `bolt` is a kind of
//! `hardware` and equality cannot see it.
//!
//! Run with:
//!   cargo run -p gds --example dataset_meta_frame

use gds::collections::dataframe::{col, lit, GDSDataFrame, PolarsSortMultipleOptions};
use gds::collections::dataset::feature::featstruct::FeatValue;
use gds::collections::dataset::meta_frame::MetaFrame;
use gds::collections::dataset::model::algebra::{Keeping, Total};
use gds::collections::dataset::model::builder::FormBuilder;
use gds::collections::dataset::model::formed::{FormedFrame, Row};
use gds::collections::dataset::plan::{EvalMode, PlanEnv};
use gds::collections::dataset::prelude::*;
use gds::tbl_def;

fn s(text: &str) -> String {
    text.to_string()
}

fn part(sku: i64, kind: &str, material: &str, qty: i64) -> Row {
    Row::from([
        (s("sku"), FeatValue::Number(sku)),
        (s("kind"), FeatValue::text(kind)),
        (s("material"), FeatValue::text(material)),
        (s("qty"), FeatValue::Number(qty)),
    ])
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("== 1. the Form: what a part is ==");
    let mut builder = FormBuilder::new();
    builder.root_sort("part")?;
    for (sort, under) in [
        ("hardware", "part"),
        ("electronic", "part"),
        ("fastener", "hardware"),
        ("bolt", "fastener"),
        ("screw", "fastener"),
        ("resistor", "electronic"),
    ] {
        builder.sort_under(sort, under)?;
    }
    builder.license_sort("kind", "part")?;
    builder.license_atoms("material", ["steel", "brass", "copper"])?;
    builder.license_number("sku")?;
    builder.license_number("qty")?;
    builder.license_flag("stocked")?;
    let form = builder.build()?;
    println!("  {} edits, the whole as bad as: {}", builder.judgments().len(), builder.compatibility());

    println!("\n== 2. the table the Form defines, and its rows judged ==");
    let mut parts = FormedFrame::define(form.clone(), Some("sku"))?;
    println!("  empty, typed: {:?}", parts.appearance()?.dataframe().schema());
    for row in [
        part(1, "bolt", "steel", 40),
        part(2, "screw", "brass", 500),
        part(3, "resistor", "copper", 2000),
        part(4, "hardware", "steel", 12),
    ] {
        parts.insert(row)?;
    }
    for (what, refusal) in [
        ("a kind the hierarchy lacks", parts.insert(part(5, "gizmo", "steel", 1)).unwrap_err()),
        ("a material outside the atoms", parts.insert(part(6, "bolt", "wood", 1)).unwrap_err()),
        ("a key already there", parts.insert(part(1, "bolt", "steel", 9)).unwrap_err()),
    ] {
        println!("  refused, {what}: {refusal}");
    }
    let before = parts.update(&FeatValue::Number(1), Row::from([(s("qty"), FeatValue::Number(35))]))?;
    println!("  update sku 1: qty {:?} -> 35", before.get("qty"));
    let gone = parts.delete(&FeatValue::Number(4))?;
    println!("  delete sku 4 (kind {:?}); {} rows remain", gone.get("kind"), parts.len());

    println!("\n== 3. a DataFrame that exists, taken under a Form ==");
    let given = tbl_def!(
        (sku: i64 => [10, 11]),
        (kind: ["bolt", "capacitor"]),
        (qty: i64 => [7, 8]),
    )?;
    match FormedFrame::over(form.clone(), &given, Some("sku")) {
        Ok(_) => println!("  taken"),
        Err(refusal) => println!("  refused: {refusal}"),
    }

    println!("\n== 4. a revised Form: what would it do to the rows? ==");
    let mut revision = FormBuilder::revising(form.clone());
    revision.sort_under("capacitor", "electronic")?;
    let widened = parts.propose(&revision.build()?)?;
    println!("  + capacitor: {} (rows refused: {})", widened.diff.compatibility(), widened.refused.len());
    let mut narrower = FormBuilder::revising(form.clone());
    narrower.drop_sort("resistor")?;
    let narrowed = parts.propose(&narrower.build()?)?;
    println!(
        "  - resistor: {} (rows refused: {:?})",
        narrowed.diff.compatibility(),
        narrowed.refused.iter().map(|(at, _)| at).collect::<Vec<_>>()
    );
    println!("  adopting it: {}", parts.adopt(narrower.build()?).unwrap_err());
    println!("  adopting the capacitor: {}", parts.adopt(revision.build()?)?.compatibility());

    println!("\n== 5. the MetaFrame of this DataFrame ==");
    let appearance = parts.appearance()?;
    println!("{}", appearance.dataframe());
    let source = || PlanSource::Value(Dataset::new(appearance.clone()));
    let marks = vec![
        FeatureMark::optional(
            Feature::additive(source(), "is_low", col("qty").lt(lit(100_i64))),
            parse_featstruct("[kind='fastener']").expect("featstruct"),
        ),
        // a colour is not something the Form licenses
        FeatureMark::optional(
            Feature::additive(source(), "painted", col("qty").gt(lit(0_i64))),
            parse_featstruct("[colour='red']").expect("featstruct"),
        ),
    ];
    let spec = ModelSpec {
        id: ModelId("model:parts".to_string()),
        kind: ModelKind::FeatureModel,
        input: ModelView::Features,
        output: ModelView::Features,
        description: None,
    };
    let meta_frame = MetaFrame::build(
        spec,
        Some(parse_featstruct("[kind='hardware']").expect("featstruct")),
        marks,
        Plan::from_dataset(Dataset::new(appearance.clone())),
    )?
    .with_schema(form.clone());
    let expanded = meta_frame.materialize(&PlanEnv::new(), EvalMode::Fit)?;
    println!("  admitted: {:?}", expanded.admission().admitted());
    println!("{}", expanded.admission().refusals_frame()?.dataframe());

    println!("== 6. the relational algebra, bound by the Form ==");
    let parts = parts.named("parts");
    let mut kinds = FormBuilder::with_hierarchy(parts.form().taxonomy().expect("a hierarchy"));
    kinds.license_sort("sort", "part")?;
    kinds.license_atoms("family", ["mechanical", "electrical"])?;
    let mut families = FormedFrame::define(kinds.build()?, Some("sort"))?.named("families");
    for (sort, family) in [("hardware", "mechanical"), ("electronic", "electrical")] {
        families.insert(Row::from([
            (s("sort"), FeatValue::text(sort)),
            (s("family"), FeatValue::text(family)),
        ]))?;
    }

    // What the Form does not allow is refused before Polars hears of it.
    for refusal in [
        parts.keeping("qty").unwrap_err(),
        parts.keeping_value("material", FeatValue::text("wood")).unwrap_err(),
        parts.keeping_under("kind", "gizmo").unwrap_err(),
        parts.joined_with(&families, "qty", "family", Keeping::Matched).unwrap_err(),
        parts.grouped(&["material"], &[Total::sum("kind")]).unwrap_err(),
    ] {
        println!("  refused: {refusal}");
    }

    let by_equality = parts.joined_with(&families, "kind", "sort", Keeping::Matched)?;
    println!(
        "\n  {}\n    {} of {} parts find a family: every kind is *below* `hardware` or `electronic`, and equality cannot see that",
        by_equality.sentence(),
        by_equality.len(),
        parts.len()
    );

    let told = parts
        .keeping_under("kind", "hardware")?
        .joined_under(&families, "kind", "sort", Keeping::Matched)?
        .grouped(&["family"], &[Total::Count, Total::sum("qty")])?;
    println!("\n  {}\n{}", told.sentence(), told.appearance()?.dataframe());

    let everyone = parts.joined_under(&families, "kind", "sort", Keeping::All)?;
    println!(
        "  {}\n    {} rows, each part once, with its family and the sort it was found under:\n{}",
        everyone.sentence(),
        everyone.len(),
        everyone.appearance()?.dataframe()
    );

    // It is still a DataFrame: the engine's own verbs apply to the appearance.
    let busiest = parts
        .grouped(&["material"], &[Total::sum("qty")])?
        .appearance()?
        .sort(&["sum_qty"], PolarsSortMultipleOptions::default().with_order_descending(true))?;
    println!("  quantity by material, most first:\n{}", busiest.dataframe());
    Ok(())
}
