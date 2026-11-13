//! The MetaFrame is the MetaFrame *of a DataFrame*: this is its own game, with no Corpus and no
//! Language in it. A parts inventory is the domain.
//!
//! The Form defines the table (a column for each attribute it licenses, typed by what it may hold),
//! its rows are judged by the Form (insert, update, delete), a DataFrame that already exists can be
//! taken under a Form, and a revised Form says which rows it would refuse before it is taken. The
//! appearance is an ordinary DataFrame, so the traditional relational processing applies to it;
//! and one join is not traditional: through the Form's sort hierarchy, where a `bolt` is a kind of
//! `hardware` and equality cannot see it.
//!
//! Run with:
//!   cargo run -p gds --example dataset_meta_frame

use gds::collections::dataframe::{col, lit, JoinType, PolarsSortMultipleOptions};
use gds::collections::dataframe::pl::NamedFrom;
use gds::collections::dataframe::{pl, GDSDataFrame};
use gds::collections::dataset::core::dag_frame::closure;
use gds::collections::dataset::feature::featstruct::FeatValue;
use gds::collections::dataset::meta_frame::MetaFrame;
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

    println!("== 6. relational games on the appearance ==");
    let by_material = appearance
        .group_by(&["material"], &[col("qty").sum().alias("qty")])?
        .sort(&["qty"], PolarsSortMultipleOptions::default().with_order_descending(true))?;
    println!("quantity by material, most first:\n{}", by_material.dataframe());

    // A family table keyed by the sorts above the parts' kinds.
    let families = tbl_def!(
        (sort: ["hardware", "electronic"]),
        (family: ["mechanical", "electrical"]),
    )?;
    let by_equality =
        appearance.join(&families, &["kind"], &["sort"], JoinType::Inner.into(), None)?;
    println!("  by equality, {} of {} parts find a family (every kind is *below* `hardware` or `electronic`, and equality cannot see that)", by_equality.height(), appearance.height());

    // Through the hierarchy: every part joined to each sort at or above its kind.
    let taxonomy = form.taxonomy().expect("the Form has a hierarchy");
    let above = closure(&taxonomy.to_frame()?)?.select_columns(&["node", "ancestor"])?;
    let sorts: Vec<String> = taxonomy.sorts().cloned().collect();
    let itself = GDSDataFrame::new(pl::DataFrame::new(
        sorts.len(),
        vec![
            pl::Series::new("node".into(), sorts.clone()).into(),
            pl::Series::new("ancestor".into(), sorts).into(),
        ],
    )?);
    let at_or_above = above.vstack(&itself)?;
    let by_subsumption = appearance
        .join(&at_or_above, &["kind"], &["node"], JoinType::Inner.into(), None)?
        .join(&families, &["ancestor"], &["sort"], JoinType::Inner.into(), None)?
        .group_by(&["family"], &[col("qty").sum().alias("qty")])?
        .sort(&["family"], PolarsSortMultipleOptions::default())?;
    println!("  through the hierarchy, quantity by family:\n{}", by_subsumption.dataframe());
    Ok(())
}
