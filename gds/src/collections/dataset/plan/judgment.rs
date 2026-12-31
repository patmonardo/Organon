//! What warrants or disputes the named row judgment in this stage?
//!
//! The warrant preserves admission, observed agreement and conflicts,
//! even when the Feature cannot supply witnesses. Row positions belong
//! to the appearance after this Plan. Evaluation requires a single
//! attribute test and the tested column to remain in the appearance.
//! See `doc/JUDGMENT-SUBJECT-AND-SCOPE.md`.

use super::{Admission, EvalMode, Plan, PlanContent, PlanResult, RefusalReason};
use crate::collections::dataframe::pl::DataFrame;
use crate::collections::dataset::core::frame::{Concept, Grounded, Judgment};
use crate::collections::dataset::feature::{
    concept::FeatureContent, format_featstruct, FeatStruct, Subject,
};
use crate::collections::dataset::meta_frame::{MetaFrame, MetaFrameMaterialization, StageRecord};
use crate::collections::dataset::model::seed::{
    check_seed, hidden_by_plan, one_test, verdict, SeedCheck, SeedReadError,
};
use crate::collections::dataset::model::{unify_under, MeaningSchema, ModelSpec, SeedForce};
use crate::collections::dataset::plan::prep::ModelEssence;
use crate::collections::dataset::Dataset;

impl<'s, 'p> Judgment<'s, 'p> for Plan {
    type Subject = &'s MetaFrameMaterialization;
    type Predicate = &'p str;
    type Standing = JudgmentWarrant<'s>;
    type Error = String;

    fn judge(
        subject: Self::Subject,
        predicate: Self::Predicate,
    ) -> Result<Self::Standing, Self::Error> {
        subject.judgment_warrant(predicate)
    }
}

impl<'a> Grounded<'a> for JudgmentWarrant<'_> {
    type Scope = RowScope<'a>;
    type Ground = WarrantGround<'a>;

    fn scope(&'a self) -> Self::Scope {
        RowScope {
            stage: self.stage,
            plan: self.frame.map(|frame| frame.plan().conceive()),
            feature: self
                .frame
                .and_then(|frame| frame.judgment(&self.judgment.feature))
                .map(|proposal| proposal.feature.conceive()),
            model: self.model,
            form: self.form,
            mode: self.mode,
        }
    }

    fn ground(&'a self) -> Self::Ground {
        WarrantGround {
            judgment: self.judgment,
            conflicts: &self.conflicts,
            model_standing: self.model_standing,
            seed: self.seed,
            tension: self.tension,
        }
    }
}

/// The Model and Form in force when the Plan observed these rows.
#[derive(Debug, Clone, Copy)]
pub struct RowScope<'a> {
    /// A detached report has no stage from which to recover row positions.
    pub stage: Option<&'a StageRecord>,
    /// Only the materialization can identify the authored Plan and Feature.
    pub plan: Option<PlanContent<'a>>,
    pub feature: Option<FeatureContent<'a>>,
    pub model: &'a ModelSpec,
    pub form: Option<&'a MeaningSchema>,
    pub mode: EvalMode,
}

/// A row judgment can be well formed and still disagree with the column.
#[derive(Debug)]
pub struct WarrantGround<'a> {
    pub judgment: &'a JudgmentEvaluation,
    pub conflicts: &'a [&'a JudgmentConflict],
    pub model_standing: ModelStanding,
    pub seed: Option<&'a SeedStanding>,
    pub tension: Option<&'a ModelTension>,
}

mod necessity;
pub use necessity::{HypotheticalJudgment, PlanNecessity, SortDivision};

/// Whether the Model admitted the judgment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Standing {
    Admitted,
    Refused {
        reason: RefusalReason,
        ground: String,
    },
}

/// A row on which the judgment's column and the Form's reading of its sentence differ.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Disagreement {
    /// The position in the appearance.
    pub row: usize,
    /// The value the sentence tests, on that row.
    pub value: String,
    /// What the Feature's column says.
    pub column_says: bool,
    /// What the Form's hierarchy says of that value.
    pub form_says: bool,
    pub ground: String,
}

/// How a judgment's column fares against the Form's reading of its sentence, over the rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evaluation {
    pub rows: usize,
    pub true_rows: usize,
    pub false_rows: usize,
    /// Rows where the column says nothing.
    pub unsaid_rows: usize,
    /// Rows where the column says true or false but the tested value is null.
    pub untested_rows: usize,
    pub disagreements: Vec<Disagreement>,
}

/// One judgment of each row, as the Model admitted it and the data bears it out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JudgmentEvaluation {
    pub feature: String,
    /// The mark, as written.
    pub sentence: String,
    pub standing: Standing,
    /// The attribute and the sort the sentence tests, if it is one attribute test.
    pub tests: Option<(String, String)>,
    /// The evaluation, or the ground on which there is none.
    pub evaluation: Result<Evaluation, String>,
}

/// Two judgments whose sentences cannot both hold of one row, both true of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JudgmentConflict {
    pub left: String,
    pub right: String,
    /// The position in the appearance.
    pub row: usize,
    pub ground: String,
}

/// What the Model's seed asserts of the rows, and the rows it does not hold of or cannot be known of. The seed
/// is applied to the many in two places, reported **separately**: the Model's **input** (the source, before any Plan),
/// which is the Model's record and which a Plan cannot change; and the **appearance** the Plan produced. Under
/// [`SeedForce::Axiom`] a row outside the seed **challenges the Model**; under [`SeedForce::Focus`] it is outside
/// the Model's domain, not a counterexample. A null or missing tested value is *unknown*, with a ground.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedStanding {
    pub force: SeedForce,
    /// The seed, as written.
    pub sentence: String,
    /// The attribute and the sort the seed tests, if it is one attribute test.
    pub tests: Option<(String, String)>,
    /// The seed against the Model's input, as recorded when the stage ran, or the ground on which it cannot be read.
    pub input: Result<SeedCheck, String>,
    /// What the input standing means for the Model, stated. Nothing was changed: neither the rows nor the seed.
    pub verdict: String,
    /// The seed against the appearance the Plan produced, reported separately.
    pub appearance: Result<SeedCheck, String>,
    pub appearance_verdict: String,
    /// What the Plan hid, if it hid a counterexample the input has (by dropping the column or filtering rows). A **count
    /// comparison**: it cannot identify which rows disappeared.
    pub hidden_by_plan: Option<String>,
}

/// Empirical standing of the Model's seed on the input it actually saw.
/// `NotFalsified` is limited to checked rows; it does not prove a universal axiom.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelStanding {
    NoSeed,
    Focus,
    NotFalsified,
    Open,
    Challenged,
    Unreadable,
}

impl ModelStanding {
    fn from_seed(seed: Option<&SeedStanding>) -> Self {
        let Some(seed) = seed else {
            return Self::NoSeed;
        };
        if seed.force == SeedForce::Focus {
            return Self::Focus;
        }
        match &seed.input {
            Err(_) => Self::Unreadable,
            Ok(check) if !check.outside.is_empty() => Self::Challenged,
            Ok(check)
                if check.rows == 0
                    || check.unknown_rows() > 0
                    || check
                        .evidence
                        .as_ref()
                        .is_some_and(|evidence| evidence.is_partial()) =>
            {
                Self::Open
            }
            Ok(_) => Self::NotFalsified,
        }
    }
}

/// The empirical counterexample and the Model's own refusals remain visible together.
/// A refusal is under the current essence; this record does not claim which part of that essence caused it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelTension {
    pub counterexamples: usize,
    pub refusals_under_current_essence: Vec<String>,
    pub ground: String,
}

/// The Plan's post-execution analysis, retained by the MetaFrame.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct JudgmentReport {
    /// The Model's seed against the rows, when the Model has one.
    pub seed: Option<SeedStanding>,
    pub model_standing: ModelStanding,
    pub tension: Option<ModelTension>,
    pub judgments: Vec<JudgmentEvaluation>,
    pub conflicts: Vec<JudgmentConflict>,
}

/// The existing grounds for one row judgment in a materialized stage.
/// Admission, observed agreement, and the Model's own standing remain distinct.
#[derive(Debug, Clone)]
pub struct JudgmentWarrant<'a> {
    pub(crate) materialization: Option<&'a MetaFrameMaterialization>,
    pub frame: Option<&'a MetaFrame>,
    pub stage: Option<&'a StageRecord>,
    pub model: &'a ModelSpec,
    pub form: Option<&'a MeaningSchema>,
    pub mode: EvalMode,
    pub model_standing: ModelStanding,
    pub seed: Option<&'a SeedStanding>,
    pub tension: Option<&'a ModelTension>,
    pub judgment: &'a JudgmentEvaluation,
    pub conflicts: Vec<&'a JudgmentConflict>,
}

impl JudgmentReport {
    pub fn warrant<'a>(
        &'a self,
        model: &'a ModelSpec,
        form: Option<&'a MeaningSchema>,
        feature: &str,
        mode: EvalMode,
    ) -> Result<JudgmentWarrant<'a>, String> {
        let mut matches = self.judgments.iter().filter(|item| item.feature == feature);
        let judgment = matches
            .next()
            .ok_or_else(|| format!("no row judgment named `{feature}` in this stage"))?;
        if matches.next().is_some() {
            return Err(format!("row judgment name `{feature}` is ambiguous in this stage"));
        }
        let conflicts = self
            .conflicts
            .iter()
            .filter(|conflict| conflict.left == feature || conflict.right == feature)
            .collect();
        Ok(JudgmentWarrant {
            materialization: None,
            frame: None,
            stage: None,
            model,
            form,
            mode,
            model_standing: self.model_standing,
            seed: self.seed.as_ref(),
            tension: self.tension.as_ref(),
            judgment,
            conflicts,
        })
    }
}

impl Default for ModelStanding {
    fn default() -> Self {
        Self::NoSeed
    }
}

impl PlanResult {
    /// Every Feature whose mark is a judgment of each row ([`Subject::Row`]): admitted or refused with its
    /// ground, evaluated against the appearance, and the conflicts among them. See the module docs.
    pub fn analyze_judgments(
        &self,
        essence: &ModelEssence,
        schema: Option<&MeaningSchema>,
        appearance: &Dataset,
        seed_input: Option<&Result<SeedCheck, SeedReadError>>,
    ) -> JudgmentReport {
        let admission = Admission::from_execution(&self.execution);
        let rows = essence.features.iter()
            .filter(|marked| marked.subject == Subject::Row)
            .filter_map(|marked| Some((marked.feature.name()?, marked.featstruct.as_ref())));
        JudgmentReport::from_evidence(
            essence.seed.as_ref(), essence.seed_force, schema, appearance.table().dataframe(),
            seed_input, &admission, rows,
        )
    }
}

impl JudgmentReport {
    /// The Model's seed against the Model's input (as recorded when the stage ran) and, separately, against the
    /// appearance, by its force. `None` if the Model has no seed.
    fn seed_standing(
        seed: Option<&FeatStruct>,
        force: SeedForce,
        schema: Option<&MeaningSchema>,
        appearance: &DataFrame,
        seed_input: Option<&Result<SeedCheck, SeedReadError>>,
    ) -> Option<SeedStanding> {
        let seed = seed?;
        let sentence = format_featstruct(seed);
        let recorded = seed_input.cloned();
        let appearance = check_seed(seed, schema, appearance, "appearance", None);
        let evidence = recorded.as_ref().and_then(|result| match result {
            Ok(check) => check.evidence.clone(),
            Err(error) => Some(error.evidence.clone()),
        });
        let input = recorded
            .map(|result| result.map_err(|error| error.ground))
            .unwrap_or_else(|| Err("no input check was recorded for this stage".to_string()));
        Some(SeedStanding {
            force,
            tests: one_test(seed),
            verdict: verdict(force, &sentence, "input", &input, evidence.as_ref()),
            appearance_verdict: verdict(
                force,
                &sentence,
                "appearance",
                &appearance,
                evidence.as_ref(),
            ),
            hidden_by_plan: hidden_by_plan(&input, &appearance),
            sentence,
            input,
            appearance,
        })
    }

    /// Live and reopened stages answer the same question from the same facts.
    /// The recorded input check precedes Plan filtering. Row positions refer
    /// to the saved appearance after filtering and projection.
    pub(crate) fn from_evidence<'a>(
        seed: Option<&FeatStruct>,
        force: SeedForce,
        schema: Option<&MeaningSchema>,
        df: &DataFrame,
        seed_input: Option<&Result<SeedCheck, SeedReadError>>,
        admission: &Admission,
        rows: impl Iterator<Item = (&'a str, Option<&'a FeatStruct>)>,
    ) -> Self {
        let mut report = Self {
            seed: Self::seed_standing(seed, force, schema, df, seed_input),
            ..Self::default()
        };
        report.model_standing = ModelStanding::from_seed(report.seed.as_ref());
        if report.model_standing == ModelStanding::Challenged {
            let counterexamples = report
                .seed
                .as_ref()
                .and_then(|seed| seed.input.as_ref().ok())
                .map_or(0, |check| check.outside.len());
            report.tension = Some(ModelTension {
                counterexamples,
                refusals_under_current_essence: admission.refused().iter()
                    .filter(|refusal| refusal.reason == RefusalReason::ContradictsEssence)
                    .map(|refusal| refusal.feature.clone())
                    .collect(),
                ground: "the input challenges the Model's axiom; refusals still express its current essence, not a denial of the counterexample. Neither the axiom nor the Feature admission was revised".to_string(),
            });
        }
        // admitted judgments that are one attribute test, with their truth columns, for the conflict pass
        let mut admitted: Vec<(String, FeatStruct, String)> = Vec::new();

        for (name, mark) in rows {
            let sentence = mark.map(format_featstruct).unwrap_or_default();
            let standing = match admission
                .refused()
                .iter()
                .find(|refusal| refusal.feature == name)
            {
                Some(refusal) => Standing::Refused {
                    reason: refusal.reason,
                    ground: refusal.ground.clone(),
                },
                None => Standing::Admitted,
            };
            let tests = mark.and_then(one_test);

            let evaluation = match (&standing, &tests) {
                (Standing::Refused { .. }, _) => {
                    Err("refused, so it added no column to evaluate".to_string())
                }
                (_, None) => {
                    Err("the sentence is not one attribute test, `[attribute='sort']`".to_string())
                }
                (_, Some((attribute, sort))) => {
                    let evaluated = evaluate(name, attribute, sort, schema, df);
                    if evaluated.is_ok() {
                        if let Some(mark) = mark {
                            admitted.push((name.to_owned(), mark.clone(), attribute.clone()));
                        }
                    }
                    evaluated
                }
            };
            report.judgments.push(JudgmentEvaluation {
                feature: name.to_owned(),
                sentence,
                standing,
                tests,
                evaluation,
            });
        }

        for (at, (left, left_mark, left_attribute)) in admitted.iter().enumerate() {
            for (right, right_mark, right_attribute) in &admitted[at + 1..] {
                // sentences that can both hold of one row are no conflict; only those that cannot
                if left_attribute != right_attribute
                    || unify_under(schema, left_mark, right_mark).is_some()
                {
                    continue;
                }
                let (Ok(a), Ok(b)) = (df.column(left), df.column(right)) else {
                    continue;
                };
                let (Ok(a), Ok(b)) = (a.bool(), b.bool()) else {
                    continue;
                };
                for row in 0..df.height() {
                    if a.get(row) == Some(true) && b.get(row) == Some(true) {
                        report.conflicts.push(JudgmentConflict {
                            left: left.clone(),
                            right: right.clone(),
                            row,
                            ground: format!(
                                "row {row}: `{left}` and `{right}` are both true, but {} and {} cannot both hold of one row",
                                format_featstruct(left_mark),
                                format_featstruct(right_mark)
                            ),
                        });
                    }
                }
            }
        }
        report
    }
}

/// A judgment's column against the Form's reading of its sentence.
fn evaluate(
    name: &str,
    attribute: &str,
    sort: &str,
    schema: Option<&MeaningSchema>,
    df: &DataFrame,
) -> Result<Evaluation, String> {
    let taxonomy = schema.and_then(|schema| schema.taxonomy()).ok_or_else(|| {
        "the Model's Form has no hierarchy to read the sentence under".to_string()
    })?;
    if !taxonomy.contains(sort) {
        return Err(format!("the Form's hierarchy has no sort `{sort}`"));
    }
    let truth = df
        .column(name)
        .ok()
        .and_then(|column| column.bool().ok())
        .ok_or_else(|| format!("the appearance has no boolean column `{name}`"))?;
    let tested = df
        .column(attribute)
        .ok()
        .and_then(|column| column.str().ok())
        .ok_or_else(|| {
            format!("the appearance has no column `{attribute}` (the Plan did not keep it)")
        })?;

    let cases = taxonomy.cases(sort);
    let mut evaluation = Evaluation {
        rows: df.height(),
        true_rows: 0,
        false_rows: 0,
        unsaid_rows: 0,
        untested_rows: 0,
        disagreements: Vec::new(),
    };
    for row in 0..df.height() {
        let Some(said) = truth.get(row) else {
            evaluation.unsaid_rows += 1;
            continue;
        };
        if said {
            evaluation.true_rows += 1;
        } else {
            evaluation.false_rows += 1;
        }
        let Some(value) = tested.get(row) else {
            evaluation.untested_rows += 1;
            continue;
        };
        let form_says = cases.contains(value);
        if form_says != said {
            let ground = if said {
                format!("row {row}: `{name}` is true, but `{attribute}` = `{value}` is not at or below `{sort}` in the Form")
            } else {
                format!("row {row}: `{name}` is false, but `{attribute}` = `{value}` is at or below `{sort}` in the Form")
            };
            evaluation.disagreements.push(Disagreement {
                row,
                value: value.to_string(),
                column_says: said,
                form_says,
                ground,
            });
        }
    }
    Ok(evaluation)
}

#[cfg(test)]
mod tests {
    use crate::collections::dataframe::{col, lit, GDSExpr};
    use crate::collections::dataset::feature::featstruct::parse_featstruct;
    use crate::collections::dataset::feature::Feature;
    use crate::collections::dataset::meta_frame::{MetaFrame, MetaFrameMaterialization};
    use crate::collections::dataset::model::builder::FormBuilder;
    use crate::collections::dataset::model::{MeaningSchema, ModelId, ModelKind, ModelSpec, ModelView};
    use crate::collections::dataset::plan::prep::{JudgmentInput, Modality};
    use crate::collections::dataset::plan::{EvalMode, Plan, PlanEnv};
    use crate::collections::dataset::core::table::Table;
    use crate::collections::dataset::Dataset;
    use crate::tbl_def;

    use super::*;

    fn things() -> Dataset {
        Dataset::new(
            tbl_def!(
                (thing: ["rex", "moby", "fin", "oak"]),
                (kind: ["dog", "whale", "trout", "tree"]),
            )
            .expect("table"),
        )
    }

    fn animals(whale_under: &str) -> MeaningSchema {
        let mut form = FormBuilder::new();
        form.root_sort("thing").unwrap();
        for (sort, under) in [
            ("animal", "thing"),
            ("plant", "thing"),
            ("mammal", "animal"),
            ("fish", "animal"),
            ("dog", "mammal"),
            ("whale", whale_under),
            ("trout", "fish"),
            ("tree", "plant"),
        ] {
            form.sort_under(sort, under).unwrap();
        }
        form.license_sort("kind", "thing").unwrap();
        form.build().unwrap()
    }

    /// "kind is <sort>", its extension taken from `built_under`'s hierarchy.
    fn judgment(built_under: &MeaningSchema, name: &str, sort: &str) -> JudgmentInput {
        let mut kinds: Vec<String> = built_under
            .taxonomy()
            .unwrap()
            .descendants(sort)
            .unwrap()
            .into_iter()
            .collect();
        kinds.push(sort.to_string());
        let holds: GDSExpr = kinds.iter().fold(lit(false), |any, kind| {
            any.or(col("kind").eq(lit(kind.as_str())))
        });
        JudgmentInput::optional(
            Feature::additive(name, holds),
            parse_featstruct(&format!("[kind='{sort}']")).expect("mark"),
        )
        .of_each_row()
    }

    fn materialize(form: &MeaningSchema, marks: Vec<JudgmentInput>) -> MetaFrameMaterialization {
        materialize_under(form, marks, SeedForce::default())
    }

    fn materialize_under(
        form: &MeaningSchema,
        marks: Vec<JudgmentInput>,
        force: SeedForce,
    ) -> MetaFrameMaterialization {
        let spec = ModelSpec {
            id: ModelId("model:things".to_string()),
            kind: ModelKind::FeatureModel,
            input: ModelView::Features,
            output: ModelView::Features,
            description: None,
        };
        MetaFrame::build(
            spec,
            Some(parse_featstruct("[kind='animal']").expect("seed")),
            marks,
            Plan::from_dataset(things()),
        )
        .expect("meta frame")
        .with_seed_force(force)
        .with_schema(form.clone())
        .materialize(&PlanEnv::new(), EvalMode::Fit)
        .expect("materialize")
    }

    #[test]
    fn one_judgment_warrant_keeps_model_tension_and_observed_agreement_distinct() {
        let form = animals("fish");
        let out = materialize(&form, vec![judgment(&form, "is_mammal", "mammal")]);
        let warrant = out.judgment_warrant("is_mammal").expect("named judgment");

        assert_eq!(warrant.model.id.0, "model:things");
        assert!(warrant.form.is_some());
        assert_eq!(warrant.mode, EvalMode::Fit);
        assert_eq!(warrant.model_standing, ModelStanding::Challenged);
        assert!(warrant.tension.is_some());
        assert!(matches!(&warrant.judgment.standing, Standing::Admitted));
        assert!(warrant.judgment.evaluation.as_ref().unwrap().disagreements.is_empty());
        assert!(warrant.conflicts.is_empty());
        assert!(out.judgment_warrant("unknown").unwrap_err().contains("no row judgment"));
    }

    #[test]
    fn a_null_tested_value_is_counted_as_untested_in_a_row_judgment() {
        let appearance = Dataset::new(
            Table::new("plan")
                .opt_text("kind", vec![Some("dog".into()), None])
                .opt_bool("is_dog", vec![Some(true), Some(false)])
                .build()
                .unwrap(),
        );
        let form = animals("fish");

        let evaluation = evaluate(
            "is_dog", "kind", "dog", Some(&form), appearance.table().dataframe(),
        ).unwrap();

        assert_eq!(evaluation.rows, 2);
        assert_eq!(evaluation.untested_rows, 1);
        assert!(evaluation.disagreements.is_empty());
    }

    #[test]
    fn sibling_judgments_are_admitted_in_either_order_and_the_unaskable_one_is_refused() {
        let form = animals("fish");
        for order in [["is_mammal", "is_fish"], ["is_fish", "is_mammal"]] {
            let sort = |name: &str| {
                if name == "is_mammal" {
                    "mammal"
                } else {
                    "fish"
                }
            };
            let mut marks: Vec<JudgmentInput> = order
                .iter()
                .map(|name| judgment(&form, name, sort(name)))
                .collect();
            marks.push(judgment(&form, "is_plant", "plant"));
            let out = materialize(&form, marks);
            let admitted: std::collections::BTreeSet<&str> = out
                .admission()
                .admitted()
                .iter()
                .map(String::as_str)
                .collect();
            assert_eq!(
                admitted,
                ["is_fish", "is_mammal"].into_iter().collect(),
                "order {order:?}"
            );
            let refusal = out
                .admission()
                .refused()
                .iter()
                .find(|refusal| refusal.feature == "is_plant")
                .unwrap();
            assert!(refusal.ground.contains("contradicts"), "{}", refusal.ground);
            assert!(out
                .meta_frame()
                .essence()
                .features
                .iter()
                .all(|m| m.modality != Modality::Necessary));
        }
    }

    #[test]
    fn each_judgment_agrees_with_the_forms_reading_and_siblings_do_not_conflict_on_fresh_features()
    {
        let form = animals("fish");
        let out = materialize(
            &form,
            vec![
                judgment(&form, "is_mammal", "mammal"),
                judgment(&form, "is_fish", "fish"),
            ],
        );
        let report = out.judgments();
        assert_eq!(report.judgments.len(), 2);
        for judgment in &report.judgments {
            let evaluation = judgment.evaluation.as_ref().expect("evaluable");
            assert_eq!(evaluation.rows, 4);
            assert!(
                evaluation.disagreements.is_empty(),
                "{:?}",
                judgment.feature
            );
        }
        let fish = report
            .judgments
            .iter()
            .find(|j| j.feature == "is_fish")
            .unwrap()
            .evaluation
            .as_ref()
            .unwrap();
        assert_eq!((fish.true_rows, fish.false_rows), (2, 2)); // whale and trout
        assert!(report.conflicts.is_empty());
    }

    #[test]
    fn a_stale_feature_disagrees_with_the_revised_form_and_conflicts_with_a_fresh_sibling() {
        let (old, revised) = (animals("fish"), animals("mammal"));
        // `is_fish` was extended under the old hierarchy; `is_mammal` under the revised one; both read under the revised Form
        let out = materialize(
            &revised,
            vec![
                judgment(&old, "is_fish", "fish"),
                judgment(&revised, "is_mammal", "mammal"),
            ],
        );
        let report = out.judgments();

        let fish = report
            .judgments
            .iter()
            .find(|j| j.feature == "is_fish")
            .unwrap()
            .evaluation
            .as_ref()
            .unwrap();
        assert_eq!(fish.disagreements.len(), 1);
        assert_eq!(fish.disagreements[0].value, "whale");
        assert!(fish.disagreements[0].column_says && !fish.disagreements[0].form_says);
        assert!(fish.disagreements[0]
            .ground
            .contains("is not at or below `fish`"));
        let mammal = report
            .judgments
            .iter()
            .find(|j| j.feature == "is_mammal")
            .unwrap()
            .evaluation
            .as_ref()
            .unwrap();
        assert!(mammal.disagreements.is_empty());

        assert_eq!(report.conflicts.len(), 1);
        assert_eq!(report.conflicts[0].row, 1); // the whale row
        assert!(report.conflicts[0].ground.contains("both true"));
    }

    #[test]
    fn a_judgment_the_plan_hides_the_tested_column_of_has_no_evaluation_and_says_why() {
        let form = animals("fish");
        let spec = ModelSpec {
            id: ModelId("model:things".to_string()),
            kind: ModelKind::FeatureModel,
            input: ModelView::Features,
            output: ModelView::Features,
            description: None,
        };
        let out = MetaFrame::build(
            spec,
            Some(parse_featstruct("[kind='animal']").expect("seed")),
            vec![judgment(&form, "is_fish", "fish")],
            Plan::from_dataset(things()).project(["thing", "is_fish"]),
        )
        .unwrap()
        .with_schema(form)
        .materialize(&PlanEnv::new(), EvalMode::Fit)
        .unwrap();
        let reason = out.judgments().judgments[0].evaluation.clone().unwrap_err();
        assert!(reason.contains("the Plan did not keep it"), "{reason}");
    }

    #[test]
    fn the_oak_row_challenges_an_axiom_and_is_merely_outside_a_focus() {
        let form = animals("fish");
        let marks = || vec![judgment(&form, "is_plant", "plant")];

        // an axiom: every row is an animal. `oak` (a tree) is a counterexample, and the question is refused.
        let axiom = materialize_under(&form, marks(), SeedForce::Axiom);
        let standing = axiom.judgments().seed.expect("the Model has a seed");
        assert_eq!(standing.force, SeedForce::Axiom);
        let input = standing.input.clone().expect("readable");
        assert_eq!(input.outside.len(), 1);
        assert_eq!(
            (input.outside[0].row, input.outside[0].value.as_str()),
            (3, "tree")
        );
        assert!(
            standing
                .verdict
                .contains("is falsified by 1 row(s) of the input")
                && standing.verdict.contains("challenged"),
            "{}",
            standing.verdict
        );
        assert!(standing
            .verdict
            .contains("Neither the rows nor the seed was changed"));
        assert!(axiom
            .admission()
            .refused()
            .iter()
            .any(|r| r.feature == "is_plant"));
        let report = axiom.judgments();
        assert_eq!(report.model_standing, ModelStanding::Challenged);
        let tension = report
            .tension
            .expect("counterexample and current refusal are reported together");
        assert_eq!(tension.counterexamples, 1);
        assert!(tension
            .refusals_under_current_essence
            .contains(&"is_plant".to_string()));
        assert!(tension
            .ground
            .contains("not a denial of the counterexample"));
        assert_eq!(
            axiom.appearance().row_count(),
            4,
            "the oak row is still in the appearance"
        );
        assert!(standing.hidden_by_plan.is_none(), "no Plan hid it");

        // a focus: the same row is outside the Model's domain, not a counterexample, and the question is asked
        let focus = materialize_under(&form, marks(), SeedForce::Focus);
        let report = focus.judgments();
        assert_eq!(report.model_standing, ModelStanding::Focus);
        assert!(report.tension.is_none());
        let standing = report.seed.expect("the Model has a seed");
        assert!(
            standing.verdict.contains("outside the Model's focus")
                && standing.verdict.contains("not counterexamples"),
            "{}",
            standing.verdict
        );
        assert!(focus
            .admission()
            .admitted()
            .iter()
            .any(|name| name == "is_plant"));
        let plant = report.judgments[0].evaluation.as_ref().expect("evaluated");
        assert_eq!((plant.true_rows, plant.false_rows), (1, 3)); // oak is the plant
    }

    fn spec() -> ModelSpec {
        ModelSpec {
            id: ModelId("model:things".to_string()),
            kind: ModelKind::FeatureModel,
            input: ModelView::Features,
            output: ModelView::Features,
            description: None,
        }
    }

    /// An animal axiom over `data`, with a Plan of the caller's, and one Feature to keep the MetaFrame well formed.
    fn under_plan(data: Dataset, plan: impl FnOnce(Plan) -> Plan) -> MetaFrameMaterialization {
        let form = animals("fish");
        let feature = JudgmentInput::contingent(Feature::additive("len",
            col("thing").str().len_chars(),
        ));
        MetaFrame::build(
            spec(),
            Some(parse_featstruct("[kind='animal']").expect("seed")),
            vec![feature, judgment(&form, "is_mammal", "mammal")],
            plan(Plan::from_dataset(data)),
        )
        .unwrap()
        .with_schema(form)
        .materialize(&PlanEnv::new(), EvalMode::Fit)
        .unwrap()
    }

    #[test]
    fn a_plan_that_filters_the_counterexample_away_does_not_remove_it_from_the_models_record() {
        // keeps only the mammal rows: the oak row (a tree) is filtered out of the appearance
        let out = under_plan(things(), |plan| {
            plan.select_where("is_mammal")
                .project(["thing", "kind", "is_mammal"])
        });
        assert_eq!(out.appearance().row_count(), 1);
        let standing = out.judgments().seed.expect("a seed");

        let input = standing.input.as_ref().expect("readable");
        assert_eq!(
            input.outside.len(),
            1,
            "the input standing still has the oak row"
        );
        assert!(
            standing
                .verdict
                .contains("falsified by 1 row(s) of the input"),
            "{}",
            standing.verdict
        );
        let shown = standing.appearance.as_ref().expect("readable");
        assert!(
            shown.outside.is_empty(),
            "the appearance no longer shows it"
        );
        assert!(
            standing
                .appearance_verdict
                .contains("holds of every row of the appearance"),
            "{}",
            standing.appearance_verdict
        );
        let hidden = standing
            .hidden_by_plan
            .expect("the report says the Plan hid it");
        assert!(
            hidden.contains("the Plan removed 1") && hidden.contains("The input standing stands"),
            "{hidden}"
        );
        // and the record is on the stage, not recomputed from the appearance
        assert!(
            out.history()
                .last()
                .unwrap()
                .seed_input
                .as_ref()
                .unwrap()
                .as_ref()
                .unwrap()
                .outside
                .len()
                == 1
        );
    }

    #[test]
    fn a_plan_that_drops_the_tested_column_does_not_remove_the_counterexample_from_the_record() {
        let out = under_plan(things(), |plan| {
            plan.select_where("is_mammal")
                .project(["thing", "is_mammal"])
        });
        let standing = out.judgments().seed.expect("a seed");
        assert_eq!(standing.input.as_ref().expect("readable").outside.len(), 1);
        let appearance = standing.appearance.as_ref().expect("readable");
        assert_eq!(
            appearance.column_missing.as_deref(),
            Some("the appearance has no column `kind`")
        );
        assert!(
            standing
                .appearance_verdict
                .contains("neither confirmed nor falsified"),
            "{}",
            standing.appearance_verdict
        );
        let hidden = standing
            .hidden_by_plan
            .expect("the report says the Plan hid it");
        assert!(
            hidden.contains("dropped the tested column")
                && hidden.contains("not visible in the appearance"),
            "{hidden}"
        );
    }

    #[test]
    fn a_null_or_missing_tested_value_is_unknown_with_a_ground_and_never_satisfies_the_axiom() {
        // a null kind: not counted as an animal, not counted as a counterexample: unknown
        let with_null = Dataset::new(
            Table::new("plan")
                .text("thing", ["rex", "ghost"])
                .opt_text("kind", vec![Some("dog".into()), None])
                .build()
                .unwrap(),
        );
        let out = under_plan(with_null, |plan| plan);
        let standing = out.judgments().seed.expect("a seed");
        let input = standing.input.as_ref().expect("readable");
        assert_eq!(
            (input.holds, input.outside.len(), input.unknown.len()),
            (1, 0, 1)
        );
        assert!(
            input.unknown[0].ground.contains("is null in the input"),
            "{}",
            input.unknown[0].ground
        );
        assert_eq!(input.unknown[0].row, 1);
        assert!(
            standing.verdict.contains("not confirmed of them"),
            "{}",
            standing.verdict
        );
        assert!(
            !standing
                .verdict
                .contains("holds of every row of the input."),
            "{}",
            standing.verdict
        );

        // no `kind` column at all: every row is unknown, with the ground naming the column
        let without = Dataset::new(tbl_def!((thing: ["rex", "moby"])).expect("table"));
        let spec_form = animals("fish");
        let missing = MetaFrame::build(
            spec(),
            Some(parse_featstruct("[kind='animal']").expect("seed")),
            vec![JudgmentInput::contingent(Feature::additive("len",
                col("thing").str().len_chars(),
            ))],
            Plan::from_dataset(without),
        )
        .unwrap()
        .with_schema(spec_form)
        .materialize(&PlanEnv::new(), EvalMode::Fit)
        .unwrap();
        let standing = missing.judgments().seed.expect("a seed");
        let input = standing.input.as_ref().expect("readable");
        assert_eq!(
            input.column_missing.as_deref(),
            Some("the input has no column `kind`")
        );
        assert_eq!(input.unknown_rows(), 2);
        assert!(
            standing.verdict.contains("neither confirmed nor falsified")
                && standing.verdict.contains("all 2 row(s) are unknown"),
            "{}",
            standing.verdict
        );
    }

    #[test]
    fn a_seed_that_every_row_satisfies_holds_of_the_input() {
        let form = animals("fish");
        let out = MetaFrame::build(
            spec(),
            Some(parse_featstruct("[kind='thing']").expect("seed")),
            vec![judgment(&form, "is_fish", "fish")],
            Plan::from_dataset(things()),
        )
        .unwrap()
        .with_schema(form)
        .materialize(&PlanEnv::new(), EvalMode::Fit)
        .unwrap();
        let standing = out.judgments().seed.unwrap();
        assert!(
            standing.verdict.contains("holds of every row of the input"),
            "{}",
            standing.verdict
        );
        assert!(standing.hidden_by_plan.is_none());
    }

    #[test]
    fn a_preview_standing_is_over_the_preview_rows_and_says_so_and_a_full_one_does_not() {
        let form = animals("fish");
        let run = |env: &PlanEnv, mode: EvalMode| {
            MetaFrame::build(
                spec(),
                Some(parse_featstruct("[kind='animal']").expect("seed")),
                vec![judgment(&form, "is_mammal", "mammal")],
                Plan::from_dataset(things()),
            )
            .unwrap()
            .with_schema(form.clone())
            .materialize(env, mode)
            .unwrap()
        };

        // Preview: the Model is given the first 2 of 4 rows (rex the dog, moby the whale); the oak is not among them
        let preview = run(&PlanEnv::new().with_preview_rows(2), EvalMode::Preview);
        let preview_report = preview.judgments();
        assert_eq!(preview_report.model_standing, ModelStanding::Open);
        let standing = preview_report.seed.expect("a seed");
        let evidence = standing
            .input
            .as_ref()
            .unwrap()
            .evidence
            .clone()
            .expect("the input check records its evidence");
        assert!(evidence.preview && evidence.is_partial());
        assert_eq!((evidence.rows_checked, evidence.source_rows), (2, 4));
        assert_eq!(
            evidence.fingerprint,
            preview.history().last().unwrap().beginning,
            "the fingerprint of exactly the rows seen"
        );
        assert!(
            standing
                .verdict
                .contains("preview input (2 of 4 source rows)"),
            "{}",
            standing.verdict
        );
        assert!(
            standing.verdict.contains("not over the full source"),
            "{}",
            standing.verdict
        );
        assert!(
            standing
                .appearance_verdict
                .contains("not over the full source"),
            "{}",
            standing.appearance_verdict
        );
        assert!(
            standing.input.as_ref().unwrap().outside.is_empty(),
            "the counterexample is outside what was previewed"
        );

        // Fit: all 4 rows, the oak is a counterexample, and the verdict makes no claim about a preview
        let fit = run(&PlanEnv::new(), EvalMode::Fit);
        let fit_report = fit.judgments();
        assert_eq!(fit_report.model_standing, ModelStanding::Challenged);
        let standing = fit_report.seed.expect("a seed");
        let evidence = standing
            .input
            .as_ref()
            .unwrap()
            .evidence
            .clone()
            .expect("evidence");
        assert!(!evidence.preview && !evidence.is_partial());
        assert_eq!((evidence.rows_checked, evidence.source_rows), (4, 4));
        assert_eq!(evidence.named(), "input");
        assert!(
            !standing.verdict.contains("preview"),
            "{}",
            standing.verdict
        );
        assert_eq!(standing.input.as_ref().unwrap().outside.len(), 1);
    }

    #[test]
    fn hidden_by_plan_says_it_is_a_count_comparison_and_cannot_say_which_rows() {
        let out = under_plan(things(), |plan| {
            plan.select_where("is_mammal")
                .project(["thing", "kind", "is_mammal"])
        });
        let hidden = out
            .judgments()
            .seed
            .unwrap()
            .hidden_by_plan
            .expect("hidden");
        assert!(
            hidden.starts_with("by count:") && hidden.contains("cannot say which rows"),
            "{hidden}"
        );
    }
}
