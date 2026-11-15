//! Judgments of each row, through the MetaFrame client path, and what happens to them when a branch of
//! the classification changes. The path is the existing one: a Model and its Form, a DataFrame,
//! `MetaFrame::build` / `with_schema` / `materialize`, then inspection.
//!
//! A Feature's mark can now say what it is *about* (`Subject`). A mark of the Model ("this Model is about
//! animals") is unified into the Model's one essence, in listed order, as before. A mark of *each row*
//! (`.of_each_row()`: "this row's kind is a mammal") is a test applied to every row, so its answer varies by
//! row. It is checked against the Model's essence and never added to it, so sibling judgments are admitted
//! in either order, and then each is evaluated against the data with a ground for any disagreement.
//!
//! The case is not the barking dog: the Form does not relate *dog* to *bark* (two attributes, no relation).
//! What it does relate is subsumption in the hierarchy: `dog` under `mammal`, `whale` under `fish`.
//!
//! Provisional reading, as in the ADR (section 2026-11-13) and `doc/JUDGMENT-SUBJECT-AND-SCOPE.md`: the Model
//! is more than the Form. Here the Model is its spec, an essence seed, the Form's constraint (`kind` holds a
//! sort of `thing`), and the branches of the classification below it, which can be revised.
//!
//! Run with:
//!   cargo run -p gds --example dataset_judgment

use gds::collections::dataframe::pl::NamedFrom;
use gds::collections::dataframe::{col, lit, pl, GDSDataFrame};
use gds::collections::dataset::meta_frame::MetaFrame;
use gds::collections::dataset::plan::{JudgmentReport, Standing};
use gds::collections::dataset::model::appropriateness::MeaningSchema;
use gds::collections::dataset::model::builder::FormBuilder;
use gds::collections::dataset::model::prep::SeedForce;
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

/// A judgment of each row: the sentence is the mark `[kind='<sort>']`; its column is true for the rows whose
/// kind is that sort or any sort below it *in the hierarchy of `built_under`, as it stood when it was built*.
fn judgment(built_under: &MeaningSchema, name: &str, sort: &str) -> Result<FeatureMark, Box<dyn std::error::Error>> {
    let hierarchy = built_under.taxonomy().expect("a hierarchy");
    let mut kinds: Vec<String> = hierarchy.descendants(sort)?.into_iter().collect();
    kinds.push(sort.to_string());
    let holds = kinds
        .iter()
        .fold(lit(false), |any, kind| any.or(col("kind").eq(lit(kind.as_str()))));
    Ok(FeatureMark::optional(
        Feature::additive(PlanSource::Value(things()), name, holds),
        parse_featstruct(&format!("[kind='{sort}']")).expect("a mark"),
    )
    .of_each_row())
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

/// The client call: Model and Form, judgments (already built), a Plan.
fn client_call(form: &MeaningSchema, marks: Vec<FeatureMark>, plan: Plan) -> Result<MetaFrame, Box<dyn std::error::Error>> {
    let (spec, essence) = the_model();
    Ok(MetaFrame::build(spec, Some(essence), marks, plan)?.with_schema(form.clone()))
}

fn print_report(report: &JudgmentReport) {
    println!("    Model standing: {:?}", report.model_standing);
    if let Some(tension) = &report.tension {
        println!("    {}", tension.ground);
        println!("    {} counterexample(s); refusals under the current essence: {:?}",
            tension.counterexamples, tension.refusals_under_current_essence);
    }
    for judgment in &report.judgments {
        let standing = match &judgment.standing {
            Standing::Admitted => "admitted".to_string(),
            Standing::Refused { reason, ground } => format!("REFUSED ({}): {ground}", reason.as_str()),
        };
        println!("    {:<10} {:<16} {}", judgment.feature, judgment.sentence, standing);
        match &judgment.evaluation {
            Ok(evaluation) => {
                println!(
                    "               over {} rows: {} true, {} false; {} disagree with the Form",
                    evaluation.rows,
                    evaluation.true_rows,
                    evaluation.false_rows,
                    evaluation.disagreements.len()
                );
                for disagreement in &evaluation.disagreements {
                    println!("                 {}", disagreement.ground);
                }
            }
            Err(ground) => println!("               not evaluated: {ground}"),
        }
    }
    for conflict in &report.conflicts {
        println!("    CONFLICT {}", conflict.ground);
    }
    if report.conflicts.is_empty() {
        println!("    no two incompatible judgments are both true of one row");
    }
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

    println!("\n== judgments of each row: admitted in either order ==");
    let sorts = [("is_mammal", "mammal"), ("is_fish", "fish"), ("is_plant", "plant")];
    for order in [[0, 1, 2], [1, 0, 2]] {
        let marks = order
            .iter()
            .map(|at| judgment(&form, sorts[*at].0, sorts[*at].1))
            .collect::<Result<Vec<_>, _>>()?;
        let listed: Vec<&str> = order.iter().map(|at| sorts[*at].0).collect();
        let out = client_call(&form, marks, Plan::from_dataset(things()))?.materialize(&env, EvalMode::Fit)?;
        let mut admitted: Vec<&String> = out.admission().admitted().iter().collect();
        admitted.sort();
        println!("  listed {:?}  ->  admitted {:?}", listed, admitted);
        for refusal in out.admission().refused() {
            println!("      refused {:?} because {}", refusal.feature, refusal.ground);
        }
    }
    println!("  (`is_plant` is licensed by the Form. It is refused here because the seed is read as an axiom: see the oak row, below.)");

    let marks = vec![judgment(&form, "is_mammal", "mammal")?, judgment(&form, "is_fish", "fish")?];
    let out = client_call(&form, marks, Plan::from_dataset(things()))?.materialize(&env, EvalMode::Fit)?;
    println!("\n== each judgment, evaluated against the data ==");
    print_report(&out.judgments());
    println!("{}", out.appearance().table().dataframe());

    println!("\n== typed inference: dog judgment entails mammal ==");
    let dog_plan = Plan::from_dataset(things()).infer_subsort("is_dog", "mammal", "inferred_mammal");
    let inferred = client_call(&form, vec![judgment(&form, "is_dog", "dog")?], dog_plan)?
        .materialize(&env, EvalMode::Fit)?;
    let ground = &inferred.history().last().expect("stage").inferences[0];
    println!("  {} => {} by the Form (taxonomy {})", ground.specific_sort, ground.general_sort, ground.taxonomy_fingerprint);
    println!("  null means this inference makes no claim for that row");
    println!("{}", inferred.appearance().table().dataframe());

    println!("\n== what the seed asserts: the oak row ==");
    println!("  The seed is [kind='animal'], and the DataFrame holds `oak`, a tree. The Model has to say what the seed claims of the rows.");
    for force in [SeedForce::Axiom, SeedForce::Focus] {
        let marks = vec![judgment(&form, "is_mammal", "mammal")?, judgment(&form, "is_plant", "plant")?];
        let out = client_call(&form, marks, Plan::from_dataset(things()))?
            .with_seed_force(force)
            .materialize(&env, EvalMode::Fit)?;
        let report = out.judgments();
        println!("\n  the seed read as {force:?}:");
        if let Some(seed) = &report.seed {
            println!("    the Model's input:  {}", seed.verdict);
            for outside in seed.input.iter().flat_map(|check| &check.outside) {
                println!("      {}", outside.ground);
            }
            println!("    the appearance:     {}", seed.appearance_verdict);
        }
        print_report(&report);
        println!("    the appearance has {} rows", out.appearance().row_count());
    }

    println!("\n== a Plan cannot make the counterexample disappear from the Model's record ==");
    let keeps_mammals = || Plan::from_dataset(things()).select_where("is_mammal");
    for (what, plan) in [
        ("filters the oak row away", keeps_mammals().project(["thing", "kind", "is_mammal"])),
        ("filters the row and drops the `kind` column", keeps_mammals().project(["thing", "is_mammal"])),
    ] {
        let marks = vec![judgment(&form, "is_mammal", "mammal")?];
        let out = client_call(&form, marks, plan)?.materialize(&env, EvalMode::Fit)?;
        let seed = out.judgments().seed.expect("a seed");
        println!("  a Plan that {what}; the appearance has {} row(s):", out.appearance().row_count());
        println!("    the Model's input:  {}", seed.verdict);
        println!("    the appearance:     {}", seed.appearance_verdict);
        if let Some(hidden) = &seed.hidden_by_plan {
            println!("    reported:           {hidden}");
        }
    }

    println!("\n== preview evidence is not full evidence ==");
    for (what, env, mode) in [
        ("Preview, 2 rows", PlanEnv::new().with_preview_rows(2), EvalMode::Preview),
        ("Fit", PlanEnv::new(), EvalMode::Fit),
    ] {
        let marks = vec![judgment(&form, "is_mammal", "mammal")?];
        let out = client_call(&form, marks, Plan::from_dataset(things()))?.materialize(&env, mode)?;
        let seed = out.judgments().seed.expect("a seed");
        println!("  {what}:");
        println!("    {}", seed.verdict);
    }

    println!("\n== a null or missing tested value is unknown, never a pass ==");
    let with_null = Dataset::new(GDSDataFrame::new(pl::DataFrame::new(
        2,
        vec![
            pl::Series::new("thing".into(), ["rex", "ghost"]).into(),
            pl::Series::new("kind".into(), [Some("dog"), None]).into(),
        ],
    )?));
    let without_kind = Dataset::new(tbl_def!((thing: ["rex", "ghost"]))?);
    for (what, data) in [("a null kind", with_null), ("no `kind` column", without_kind)] {
        let feature = FeatureMark::contingent(Feature::additive(
            PlanSource::Value(data.clone()),
            "len",
            col("thing").str().len_chars(),
        ));
        let out = client_call(&form, vec![feature], Plan::from_dataset(data))?.materialize(&env, EvalMode::Fit)?;
        let seed = out.judgments().seed.expect("a seed");
        println!("  {what}:");
        println!("    {}", seed.verdict);
        for unknown in seed.input.iter().flat_map(|check| &check.unknown) {
            println!("      {}", unknown.ground);
        }
    }

    println!("\n== selection by a judgment: keep the rows where it holds ==");
    let fish_plan = || Plan::from_dataset(things()).select_where("is_fish").project(["thing", "kind", "is_fish"]);
    let before = client_call(&form, vec![judgment(&form, "is_fish", "fish")?], fish_plan())?;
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
    let after = client_call(&revised, vec![judgment(&revised, "is_fish", "fish")?], fish_plan())?;
    let kept_after = after.materialize(&env, EvalMode::Fit)?;
    println!("  sentence unchanged: [kind='fish'];  admitted: {:?}", kept_after.admission().admitted());
    println!("{}", kept_after.appearance().table().dataframe());
    println!(
        "  rows kept: {} -> {}. The sentence and the Plan are the same; the branch changed, and the Feature was\n  rebuilt from the revised hierarchy (an old Feature object would still hold the old extension).",
        kept_before.appearance().row_count(),
        kept_after.appearance().row_count()
    );

    println!("\n== a Feature that was not rebuilt: `is_fish` extended under the old hierarchy, read under the revised Form ==");
    let stale = vec![judgment(&form, "is_fish", "fish")?, judgment(&revised, "is_mammal", "mammal")?];
    let out = client_call(&revised, stale, Plan::from_dataset(things()))?.materialize(&env, EvalMode::Fit)?;
    print_report(&out.judgments());
    println!("  Both judgments are admitted; the data bears them out differently. Rows are positions in the appearance.");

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
