//! One Feature as a Judgment, through the MetaFrame client path, and what happens to it when a
//! branch of the classification changes. The path is the existing one: a Model and its Form, a
//! DataFrame, `MetaFrame::build` / `with_schema` / `materialize`, then inspection (the appearance
//! and the admission, with a ground for each refusal). No Feature or Plan code is changed for it.
//!
//! The case is not the barking dog: the Form does not relate *dog* to *bark* (two attributes, no
//! relation). What it does relate is subsumption in the hierarchy: `dog` under `mammal`, `whale`
//! under `fish`. So the judgments here are "kind is a mammal" and "kind is a fish", and the sentence
//! of each is a mark, `[kind='mammal']`.
//!
//! Provisional reading, as in the ADR (section 2026-11-13): the Model is more than the Form. Here the
//! Model is its spec, an essence seed, the Form's constraint (`kind` holds a sort of `thing`), and
//! the branches of the classification below it, which can be revised. The code has no separate type for
//! the branches (the Form holds the Taxonomy); this example draws the line by which edits are made.
//!
//! Run with:
//!   cargo run -p gds --example dataset_judgment

use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::meta_frame::MetaFrame;
use gds::collections::dataset::model::appropriateness::MeaningSchema;
use gds::collections::dataset::model::builder::FormBuilder;
use gds::collections::dataset::plan::{EvalMode, PlanEnv};
use gds::collections::dataset::prelude::*;
use gds::tbl_def;

/// The Form as constraint plus branches. The constraint is `kind` holding a sort of `thing`; the
/// branches are the edges below it.
fn the_form() -> Result<FormBuilder, Box<dyn std::error::Error>> {
    let mut form = FormBuilder::new();
    form.root_sort("thing")?;
    for (sort, under) in [
        ("animal", "thing"),
        ("plant", "thing"),
        ("mammal", "animal"),
        ("fish", "animal"),
        ("dog", "mammal"),
        ("cat", "mammal"),
        ("whale", "fish"), // the branch that will be reclassified
        ("trout", "fish"),
        ("tree", "plant"),
    ] {
        form.sort_under(sort, under)?;
    }
    form.license_sort("kind", "thing")?;
    Ok(form)
}

/// A Feature as a Judgment: the sentence is the mark `[kind='<sort>']`; its extension is the column
/// of rows whose kind is that sort or any sort below it *in the Form's hierarchy as it stands*.
fn judgment(form: &MeaningSchema, name: &str, sort: &str) -> Result<FeatureMark, Box<dyn std::error::Error>> {
    let hierarchy = form.taxonomy().expect("a hierarchy");
    let mut kinds: Vec<String> = hierarchy.descendants(sort)?.into_iter().collect();
    kinds.push(sort.to_string());
    let holds = kinds
        .iter()
        .fold(lit(false), |any, kind| any.or(col("kind").eq(lit(kind.as_str()))));
    let source = PlanSource::Value(things());
    Ok(FeatureMark::optional(
        Feature::additive(source, name, holds),
        parse_featstruct(&format!("[kind='{sort}']")).expect("a mark"),
    ))
}

fn things() -> Dataset {
    Dataset::new(
        tbl_def!(
            (thing: ["rex", "tom", "moby", "fin", "oak"]),
            (kind: ["dog", "cat", "whale", "trout", "tree"]),
        )
        .expect("a table"),
    )
}

/// The Model's essence: it is about animals.
fn the_model() -> (ModelSpec, FeatStruct) {
    (
        ModelSpec {
            id: ModelId("model:things".to_string()),
            kind: ModelKind::FeatureModel,
            input: ModelView::Features,
            output: ModelView::Features,
            description: None,
        },
        parse_featstruct("[kind='animal']").expect("a mark"),
    )
}

/// The client call: Model and Form, a DataFrame, Judgments, a Plan; admit and appear.
fn client_call(
    form: &MeaningSchema,
    judgments: &[(&str, &str)],
    plan: Plan,
) -> Result<MetaFrame, Box<dyn std::error::Error>> {
    let (spec, essence) = the_model();
    let mut marks = Vec::new();
    for (name, sort) in judgments {
        marks.push(judgment(form, name, sort)?);
    }
    Ok(MetaFrame::build(spec, Some(essence), marks, plan)?.with_schema(form.clone()))
}

/// The kinds the DataFrame actually holds.
const KINDS: [&str; 5] = ["dog", "cat", "whale", "trout", "tree"];

/// Two answers to "what did the revision do to `[kind='<sort>']`?":
/// - possible meaning under the Form: the cases of "is <sort>" (the sort and every sort below it), whether or not any row has them;
/// - the answer over the values present: that difference, restricted to the kinds the DataFrame holds. These are
///   kind labels, not rows (three whale rows would still say `whale` once); which rows flip needs row identity.
fn report_two_horizons(older: &MeaningSchema, newer: &MeaningSchema, rows: [&str; 5]) {
    let (before, after) = (older.taxonomy().expect("a hierarchy"), newer.taxonomy().expect("a hierarchy"));
    println!("    {:<18} {:<36} {}", "sentence", "possible meaning (the Form)", "over the values present (kinds)");
    for sort in ["mammal", "fish", "dog", "animal", "plant"] {
        let cases = before.cases_changed(after, sort);
        let seen = cases.on_values(rows);
        let possible = if cases.is_unchanged() {
            "unchanged".to_string()
        } else {
            format!("gains {:?}, loses {:?}", cases.gained, cases.lost)
        };
        let result = if seen.is_unchanged() {
            "unchanged".to_string()
        } else {
            format!("true: {:?}, false: {:?}", seen.became_true, seen.became_false)
        };
        println!("    {:<18} {:<36} {}", format!("[kind='{sort}']"), possible, result);
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = PlanEnv::new();
    let builder = the_form()?;
    let form = builder.build()?;

    println!("== the Model: more than its Form ==");
    println!("  spec        model:things (a feature model)");
    println!("  essence     [kind='animal']  (what the Model is about)");
    println!("  constraint  `kind` holds a sort of `thing`  (the Form)");
    println!(
        "  branches    {} edges below it  (the classification: empirical, revisable)",
        form.taxonomy().expect("a hierarchy").dag().edges().len()
    );

    println!("\n== judgments: sentences, and whether each can exist under the Model ==");
    // All three sentences are licensed by the Form (`kind` holds a sort of `thing`). Whether each can exist
    // is a different question, asked of the Model's essence: see what is refused below, and why.
    let judgments = [("is_mammal", "mammal"), ("is_fish", "fish"), ("is_plant", "plant")];
    let everything = client_call(
        &form,
        &judgments,
        Plan::from_dataset(things()).project(["thing", "kind", "is_mammal"]),
    )?;
    let mut marks = Vec::new();
    for (name, sort) in judgments {
        marks.push(format!("{name}: [kind='{sort}']"));
    }
    println!("  sentences: {}", marks.join("   "));
    let expanded = everything.materialize(&env, EvalMode::Fit)?;
    println!("  admitted:  {:?}", expanded.admission().admitted());
    for refusal in expanded.admission().refused() {
        println!("  refused:   {:?}  because {}", refusal.feature, refusal.ground);
    }
    println!("{}", expanded.appearance().table().dataframe());
    println!(
        "  The Model's essence accumulates marks by unification: `is_mammal` narrowed [kind='animal'] to\n  [kind='mammal'], so the sibling sentence [kind='fish'] cannot also exist in this Model (and\n  [kind='plant'] contradicts the seed). The first judgment to claim `kind` decides what the later ones may say.\n"
    );

    println!("== the Plan expresses the inference: keep what the judgment holds of ==");
    let fish_plan = || Plan::from_dataset(things()).select_where("is_fish").project(["thing", "kind", "is_fish"]);
    let before = client_call(&form, &[("is_fish", "fish")], fish_plan())?;
    let kept_before = before.materialize(&env, EvalMode::Fit)?;
    println!("  select_where(is_fish), under the hierarchy as it is:");
    println!("{}", kept_before.appearance().table().dataframe());

    println!("== a branch changes: `whale` is reclassified from `fish` to `mammal` ==");
    let mut revision = FormBuilder::revising(form.clone());
    let moved = revision.move_sort("whale", "fish", "mammal")?;
    println!("  edit:    {}  ->  {}", moved.edit, moved.compatibility);
    if let Some(diff) = &moved.taxonomy {
        println!("           no longer: {:?}", diff.lost_subsumptions);
        println!("           now:       {:?}", diff.gained_subsumptions);
    }
    let revised = revision.build()?;
    println!("  what the revision does to each judgment, in two different senses:");
    report_two_horizons(&form, &revised, KINDS);

    println!("  the constraint is not a branch: {}", revision.drop_sort("thing").unwrap_err());

    let proposal = before.propose_form(&revised)?;
    println!(
        "  the Model asked, before taking it: {}; marks that stop being appropriate: {:?}; start: {:?}",
        proposal.compatibility(),
        proposal.newly_inappropriate,
        proposal.newly_appropriate
    );
    println!(
        "  hierarchy fingerprint: {}  ->  {}",
        form.taxonomy().expect("a hierarchy").fingerprint()?,
        revised.taxonomy().expect("a hierarchy").fingerprint()?
    );

    println!("\n== the same sentence, the same Plan, under the revised hierarchy ==");
    let after = client_call(&revised, &[("is_fish", "fish")], fish_plan())?;
    let kept_after = after.materialize(&env, EvalMode::Fit)?;
    println!("  sentence unchanged: [kind='fish'];  admitted: {:?}", kept_after.admission().admitted());
    println!("{}", kept_after.appearance().table().dataframe());
    println!(
        "  rows kept: {} -> {}. The sentence and the Plan are the same; the branch changed, and the Feature was\n  rebuilt from the revised hierarchy (an old Feature object would still hold the old extension).",
        kept_before.appearance().row_count(),
        kept_after.appearance().row_count()
    );

    println!("\n== a branch grows: `salmon` is added under `fish` ==");
    let mut growth = FormBuilder::revising(form.clone());
    let grown = growth.sort_under("salmon", "fish")?;
    println!("  edit:    {}  ->  {}", grown.edit, grown.compatibility);
    report_two_horizons(&form, &growth.build()?, KINDS);
    println!(
        "  `is_fish` keeps the same answer over the values present, and can now mean something it could not: the\n  semantic change is real, and hidden if only the current data is reported."
    );
    Ok(())
}
