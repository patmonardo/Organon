//! Judgments of each row, read back from a materialized MetaFrame.
//!
//! A Feature whose mark is [`Subject::Row`] is a *test* applied to each row ("this row's kind is a mammal").
//! This reports, for each such Feature: whether the Model could admit it (with the ground if not), and, if it
//! appeared, how its column agrees with the Form's reading of its sentence over the rows of the appearance. And it
//! reports **conflicts**: two judgments whose sentences cannot both hold of one row (`[kind=mammal]` and
//! `[kind=fish]`) that are both true of the same row, with the row and a ground.
//!
//! Provisional (see `doc/JUDGMENT-SUBJECT-AND-SCOPE.md`). Rows are positions in the appearance *after the Plan*,
//! not stable row identities, and the attribute the sentence tests must still be a column of the appearance.
//! The sentence is read as one attribute test, `[attribute='sort']`; any other mark is reported as not evaluable.

use crate::collections::dataset::feature::featstruct::{format_featstruct, FeatStruct, FeatValue};
use crate::collections::dataset::meta_frame::{MetaFrameMaterialization, RefusalReason};
use crate::collections::dataset::model::appropriateness::unify_under;
use crate::collections::dataset::model::prep::{SeedForce, Subject};

/// Whether the Model admitted the judgment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Standing {
    Admitted,
    Refused { reason: RefusalReason, ground: String },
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

/// A row of the appearance that does not satisfy the Model's seed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutsideSeed {
    /// The position in the appearance.
    pub row: usize,
    /// The value the seed tests, on that row.
    pub value: String,
    pub ground: String,
}

/// What the Model's seed asserts of the rows actually present, and the rows it does not hold of. The seed is
/// applied to the many here: under [`SeedForce::Axiom`] a row outside it **challenges the Model**; under
/// [`SeedForce::Focus`] it is outside the Model's domain, not a counterexample.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedStanding {
    pub force: SeedForce,
    /// The seed, as written.
    pub sentence: String,
    /// The attribute and the sort the seed tests, if it is one attribute test.
    pub tests: Option<(String, String)>,
    /// The rows outside the seed, or the ground on which they cannot be read.
    pub outside: Result<Vec<OutsideSeed>, String>,
    /// What this means for the Model, stated. Nothing was changed: neither the rows nor the seed.
    pub verdict: String,
}

/// What [`MetaFrameMaterialization::judgments`] reads back.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct JudgmentReport {
    /// The Model's seed against the rows, when the Model has one.
    pub seed: Option<SeedStanding>,
    pub judgments: Vec<JudgmentEvaluation>,
    pub conflicts: Vec<JudgmentConflict>,
}

/// The attribute and sort of a mark that is one attribute test, `[attribute='sort']`.
fn one_test(mark: &FeatStruct) -> Option<(String, String)> {
    let FeatStruct::Dict(dict) = mark else {
        return None;
    };
    let mut entries = dict.iter();
    match (entries.next(), entries.next()) {
        (Some((attribute, FeatValue::Text(sort))), None) => Some((attribute.clone(), sort.clone())),
        _ => None,
    }
}

impl MetaFrameMaterialization {
    /// The Model's seed against the rows of the appearance, by its force. `None` if the Model has no seed.
    fn seed_standing(&self) -> Option<SeedStanding> {
        let essence = self.meta_frame().essence();
        let seed = essence.seed.as_ref()?;
        let force = essence.seed_force;
        let sentence = format_featstruct(seed);
        let tests = one_test(seed);
        let outside = match &tests {
            None => Err("the seed is not one attribute test, `[attribute='sort']`".to_string()),
            Some((attribute, sort)) => rows_outside(
                attribute,
                sort,
                self.meta_frame().schema(),
                self.appearance().table().dataframe(),
            ),
        };
        let verdict = match (&outside, force) {
            (Err(ground), _) => format!("the seed cannot be read against the rows: {ground}"),
            (Ok(rows), SeedForce::Axiom) if rows.is_empty() => {
                format!("the axiom {sentence} holds of every row of the appearance")
            }
            (Ok(rows), SeedForce::Axiom) => format!(
                "the axiom {sentence} is falsified by {} row(s) of the appearance: the Model is challenged. \
                 Neither the rows nor the seed was changed; revise the seed, or exclude those rows from the Model's domain.",
                rows.len()
            ),
            (Ok(rows), SeedForce::Focus) if rows.is_empty() => {
                format!("every row of the appearance is within the Model's focus {sentence}")
            }
            (Ok(rows), SeedForce::Focus) => format!(
                "{} row(s) of the appearance are outside the Model's focus {sentence}: they are not counterexamples, \
                 and questions about them are not refused on that ground.",
                rows.len()
            ),
        };
        Some(SeedStanding {
            force,
            sentence,
            tests,
            outside,
            verdict,
        })
    }

    /// Every Feature whose mark is a judgment of each row ([`Subject::Row`]): admitted or refused with its
    /// ground, evaluated against the appearance, and the conflicts among them. See the module docs.
    pub fn judgments(&self) -> JudgmentReport {
        let schema = self.meta_frame().schema();
        let df = self.appearance().table().dataframe();
        let mut report = JudgmentReport {
            seed: self.seed_standing(),
            ..JudgmentReport::default()
        };
        // admitted judgments that are one attribute test, with their truth columns, for the conflict pass
        let mut admitted: Vec<(String, FeatStruct, String)> = Vec::new();

        for marked in self
            .meta_frame()
            .essence()
            .features
            .iter()
            .filter(|marked| marked.subject == Subject::Row)
        {
            let Some(name) = marked.feature.name().map(str::to_string) else {
                continue;
            };
            let sentence = marked.mark.as_ref().map(format_featstruct).unwrap_or_default();
            let standing = match self.admission().refused().iter().find(|refusal| refusal.feature == name) {
                Some(refusal) => Standing::Refused {
                    reason: refusal.reason,
                    ground: refusal.ground.clone(),
                },
                None => Standing::Admitted,
            };
            let tests = marked.mark.as_ref().and_then(one_test);

            let evaluation = match (&standing, &tests) {
                (Standing::Refused { .. }, _) => Err("refused, so it added no column to evaluate".to_string()),
                (_, None) => Err("the sentence is not one attribute test, `[attribute='sort']`".to_string()),
                (_, Some((attribute, sort))) => {
                    let evaluated = evaluate(&name, attribute, sort, schema, df);
                    if evaluated.is_ok() {
                        if let Some(mark) = &marked.mark {
                            admitted.push((name.clone(), mark.clone(), attribute.clone()));
                        }
                    }
                    evaluated
                }
            };
            report.judgments.push(JudgmentEvaluation {
                feature: name,
                sentence,
                standing,
                tests,
                evaluation,
            });
        }

        for (at, (left, left_mark, left_attribute)) in admitted.iter().enumerate() {
            for (right, right_mark, right_attribute) in &admitted[at + 1..] {
                // sentences that can both hold of one row are no conflict; only those that cannot
                if left_attribute != right_attribute || unify_under(schema, left_mark, right_mark).is_some() {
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

/// The rows whose `attribute` is not the sort `sort` or any sort below it, in the Form's hierarchy.
fn rows_outside(
    attribute: &str,
    sort: &str,
    schema: Option<&crate::collections::dataset::model::appropriateness::MeaningSchema>,
    df: &crate::collections::dataframe::pl::DataFrame,
) -> Result<Vec<OutsideSeed>, String> {
    let taxonomy = schema
        .and_then(|schema| schema.taxonomy())
        .ok_or_else(|| "the Model's Form has no hierarchy to read the seed under".to_string())?;
    if !taxonomy.contains(sort) {
        return Err(format!("the Form's hierarchy has no sort `{sort}`"));
    }
    let tested = df
        .column(attribute)
        .ok()
        .and_then(|column| column.str().ok())
        .ok_or_else(|| format!("the appearance has no column `{attribute}` (the Plan did not keep it)"))?;
    let cases = taxonomy.cases(sort);
    Ok((0..df.height())
        .filter_map(|row| {
            let value = tested.get(row)?;
            (!cases.contains(value)).then(|| OutsideSeed {
                row,
                value: value.to_string(),
                ground: format!("row {row}: `{attribute}` = `{value}` is not at or below `{sort}`"),
            })
        })
        .collect())
}

/// A judgment's column against the Form's reading of its sentence.
fn evaluate(
    name: &str,
    attribute: &str,
    sort: &str,
    schema: Option<&crate::collections::dataset::model::appropriateness::MeaningSchema>,
    df: &crate::collections::dataframe::pl::DataFrame,
) -> Result<Evaluation, String> {
    let taxonomy = schema
        .and_then(|schema| schema.taxonomy())
        .ok_or_else(|| "the Model's Form has no hierarchy to read the sentence under".to_string())?;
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
        .ok_or_else(|| format!("the appearance has no column `{attribute}` (the Plan did not keep it)"))?;

    let cases = taxonomy.cases(sort);
    let mut evaluation = Evaluation {
        rows: df.height(),
        true_rows: 0,
        false_rows: 0,
        unsaid_rows: 0,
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
    use crate::collections::dataset::meta_frame::MetaFrame;
    use crate::collections::dataset::model::appropriateness::MeaningSchema;
    use crate::collections::dataset::model::builder::FormBuilder;
    use crate::collections::dataset::model::prep::{FeatureMark, Modality, SeedForce};
    use crate::collections::dataset::model::{ModelId, ModelKind, ModelSpec, ModelView};
    use crate::collections::dataset::plan::{EvalMode, Plan, PlanEnv, PlanSource};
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
    fn judgment(built_under: &MeaningSchema, name: &str, sort: &str) -> FeatureMark {
        let mut kinds: Vec<String> = built_under.taxonomy().unwrap().descendants(sort).unwrap().into_iter().collect();
        kinds.push(sort.to_string());
        let holds: GDSExpr = kinds.iter().fold(lit(false), |any, kind| any.or(col("kind").eq(lit(kind.as_str()))));
        FeatureMark::optional(
            Feature::additive(PlanSource::Value(things()), name, holds),
            parse_featstruct(&format!("[kind='{sort}']")).expect("mark"),
        )
        .of_each_row()
    }

    fn materialize(form: &MeaningSchema, marks: Vec<FeatureMark>) -> MetaFrameMaterialization {
        materialize_under(form, marks, SeedForce::default())
    }

    fn materialize_under(form: &MeaningSchema, marks: Vec<FeatureMark>, force: SeedForce) -> MetaFrameMaterialization {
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
    fn sibling_judgments_are_admitted_in_either_order_and_the_unaskable_one_is_refused() {
        let form = animals("fish");
        for order in [["is_mammal", "is_fish"], ["is_fish", "is_mammal"]] {
            let sort = |name: &str| if name == "is_mammal" { "mammal" } else { "fish" };
            let mut marks: Vec<FeatureMark> = order.iter().map(|name| judgment(&form, name, sort(name))).collect();
            marks.push(judgment(&form, "is_plant", "plant"));
            let out = materialize(&form, marks);
            let admitted: std::collections::BTreeSet<&str> = out.admission().admitted().iter().map(String::as_str).collect();
            assert_eq!(admitted, ["is_fish", "is_mammal"].into_iter().collect(), "order {order:?}");
            let refusal = out.admission().refused().iter().find(|refusal| refusal.feature == "is_plant").unwrap();
            assert!(refusal.ground.contains("contradicts"), "{}", refusal.ground);
            assert!(out.meta_frame().essence().features.iter().all(|m| m.modality != Modality::Necessary));
        }
    }

    #[test]
    fn each_judgment_agrees_with_the_forms_reading_and_siblings_do_not_conflict_on_fresh_features() {
        let form = animals("fish");
        let out = materialize(&form, vec![judgment(&form, "is_mammal", "mammal"), judgment(&form, "is_fish", "fish")]);
        let report = out.judgments();
        assert_eq!(report.judgments.len(), 2);
        for judgment in &report.judgments {
            let evaluation = judgment.evaluation.as_ref().expect("evaluable");
            assert_eq!(evaluation.rows, 4);
            assert!(evaluation.disagreements.is_empty(), "{:?}", judgment.feature);
        }
        let fish = report.judgments.iter().find(|j| j.feature == "is_fish").unwrap().evaluation.as_ref().unwrap();
        assert_eq!((fish.true_rows, fish.false_rows), (2, 2)); // whale and trout
        assert!(report.conflicts.is_empty());
    }

    #[test]
    fn a_stale_feature_disagrees_with_the_revised_form_and_conflicts_with_a_fresh_sibling() {
        let (old, revised) = (animals("fish"), animals("mammal"));
        // `is_fish` was extended under the old hierarchy; `is_mammal` under the revised one; both read under the revised Form
        let out = materialize(&revised, vec![judgment(&old, "is_fish", "fish"), judgment(&revised, "is_mammal", "mammal")]);
        let report = out.judgments();

        let fish = report.judgments.iter().find(|j| j.feature == "is_fish").unwrap().evaluation.as_ref().unwrap();
        assert_eq!(fish.disagreements.len(), 1);
        assert_eq!(fish.disagreements[0].value, "whale");
        assert!(fish.disagreements[0].column_says && !fish.disagreements[0].form_says);
        assert!(fish.disagreements[0].ground.contains("is not at or below `fish`"));
        let mammal = report.judgments.iter().find(|j| j.feature == "is_mammal").unwrap().evaluation.as_ref().unwrap();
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
        let outside = standing.outside.expect("readable");
        assert_eq!(outside.len(), 1);
        assert_eq!((outside[0].row, outside[0].value.as_str()), (3, "tree"));
        assert!(standing.verdict.contains("is falsified by 1 row(s)") && standing.verdict.contains("challenged"), "{}", standing.verdict);
        assert!(standing.verdict.contains("Neither the rows nor the seed was changed"));
        assert!(axiom.admission().refused().iter().any(|r| r.feature == "is_plant"));
        assert_eq!(axiom.appearance().row_count(), 4, "the oak row is still in the appearance");

        // a focus: the same row is outside the Model's domain, not a counterexample, and the question is asked
        let focus = materialize_under(&form, marks(), SeedForce::Focus);
        let report = focus.judgments();
        let standing = report.seed.expect("the Model has a seed");
        assert!(standing.verdict.contains("outside the Model's focus") && standing.verdict.contains("not counterexamples"), "{}", standing.verdict);
        assert!(focus.admission().admitted().iter().any(|name| name == "is_plant"));
        let plant = report.judgments[0].evaluation.as_ref().expect("evaluated");
        assert_eq!((plant.true_rows, plant.false_rows), (1, 3)); // oak is the plant
    }

    #[test]
    fn a_seed_that_every_row_satisfies_holds_and_a_seed_the_plan_hides_cannot_be_read() {
        let form = animals("fish");
        let spec = || ModelSpec {
            id: ModelId("model:things".to_string()),
            kind: ModelKind::FeatureModel,
            input: ModelView::Features,
            output: ModelView::Features,
            description: None,
        };
        let build = |plan: Plan| {
            MetaFrame::build(
                spec(),
                Some(parse_featstruct("[kind='thing']").expect("seed")),
                vec![judgment(&form, "is_fish", "fish")],
                plan,
            )
            .unwrap()
            .with_schema(form.clone())
            .materialize(&PlanEnv::new(), EvalMode::Fit)
            .unwrap()
        };
        let everything = build(Plan::from_dataset(things())).judgments().seed.unwrap();
        assert!(everything.verdict.contains("holds of every row"), "{}", everything.verdict);
        let hidden = build(Plan::from_dataset(things()).project(["thing", "is_fish"])).judgments().seed.unwrap();
        assert!(hidden.verdict.contains("cannot be read against the rows"), "{}", hidden.verdict);
    }
}
