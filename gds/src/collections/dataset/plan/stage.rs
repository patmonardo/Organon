//! One controlled MetaFrame stage: evidence, admission, download, and receipt.

use crate::collections::dataframe::GDSFrameError;
use crate::collections::dataset::base_frame::BaseFrame;
use crate::collections::dataset::core::taxonomy::Taxonomy;
use crate::collections::dataset::feature::featstruct::FeatStruct;
use crate::collections::dataset::lab::compile::OntologyDataFrameImage;
use crate::collections::dataset::link::component::Link;
use crate::collections::dataset::model::appropriateness::{
    unify_under, MeaningSchema, RealizedMeanings,
};
use crate::collections::dataset::model::component::realize_appearance;
use crate::collections::dataset::model::seed::{
    check_seed, one_test, Evidence, SeedCheck, SeedReadError,
};
use crate::collections::dataset::node::component::Node;
use crate::collections::dataset::path::component::Path;
use crate::collections::dataset::Dataset;
use std::collections::BTreeSet;

use super::component::{Plan, PlanInference, PlannerError, PlannerResult};
use super::decision::Admission;
use super::image::{realize_image, ImageOptions};
use super::judgment::JudgmentReport;
use super::prep::{ModelEssence, Subject};
use super::runtime::{EvalMode, PlanEnv, PlanError};

/// A row judgment the controller admitted under the Model's Form.
pub struct AdmittedRowJudgment<'a> {
    pub attribute: String,
    pub sort: String,
    pub taxonomy: &'a Taxonomy,
}

/// A Feature promised a sort for an added column and the data did not keep it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrokenPromise {
    pub feature: String,
    pub column: String,
    pub promised: String,
    pub offending: BTreeSet<String>,
}

/// The controller's complete result for one stage. MetaFrame retains this as
/// its appearance and history; it does not reinterpret admission or inference.
pub(crate) struct PlannedStage {
    pub appearance: Dataset,
    pub source_fingerprint: String,
    pub beginning: String,
    pub end: String,
    pub admission: Admission,
    pub image: OntologyDataFrameImage,
    pub base: BaseFrame,
    pub realized: Option<RealizedMeanings>,
    pub judgment_report: JudgmentReport,
    pub evidenced_essence: Option<FeatStruct>,
    pub seed_input: Option<Result<SeedCheck, SeedReadError>>,
    pub inferences: Vec<PlanInference>,
}

impl Plan {
    /// Check the admitted Features' column promises against the appearance.
    pub(crate) fn broken_promises(
        essence: &ModelEssence,
        schema: Option<&MeaningSchema>,
        admission: &Admission,
        appearance: &Node,
    ) -> Vec<BrokenPromise> {
        let Some(schema) = schema else {
            return Vec::new();
        };
        let mut broken = Vec::new();
        for (index, marked) in essence.features.iter().enumerate() {
            let feature = marked
                .feature
                .name()
                .map(str::to_string)
                .unwrap_or_else(|| format!("feature-{index}"));
            if !admission.is_admitted(&feature) {
                continue;
            }
            for column in marked.feature.added_columns() {
                let Some(promised) = schema.sort_said_of(marked.structure.as_ref(), &column) else {
                    continue;
                };
                let Ok(values) = appearance.dataframe().get_column(&column) else {
                    continue;
                };
                let Ok(values) = values.str() else {
                    continue;
                };
                let offending: BTreeSet<String> = values
                    .into_iter()
                    .flatten()
                    .filter(|value| !schema.keeps_promise(&column, &promised, value))
                    .map(str::to_string)
                    .collect();
                if !offending.is_empty() {
                    broken.push(BrokenPromise {
                        feature: feature.clone(),
                        column,
                        promised,
                        offending,
                    });
                }
            }
        }
        broken
    }

    /// Resolve admission and lowering against the bound source without collecting rows.
    pub(crate) fn prepare_stage(
        &self,
        essence: &ModelEssence,
        schema: Option<&MeaningSchema>,
        appearance: &Dataset,
        env: &PlanEnv,
        mode: EvalMode,
    ) -> Result<PlannerResult, PlannerError> {
        let input = self.source_lazyframe(appearance, env, mode);
        let source_node = Node::new(appearance.table().clone());
        self.plan_stage(essence, schema, &source_node, input, |premise, admitted| {
            let judgment = Self::admitted_row_judgment(essence, schema, admitted, premise)?;
            Ok((judgment.attribute, judgment.sort, judgment.taxonomy))
        })
    }

    /// Run the stage under its prepared Model and Form, then return its receipt.
    pub(crate) fn evaluate(
        &self,
        essence: &ModelEssence,
        schema: Option<&MeaningSchema>,
        env: &PlanEnv,
        mode: EvalMode,
        expected_source: Option<&str>,
    ) -> Result<PlannedStage, PlannerError> {
        // Bind to the full source before cutting a Preview from it.
        let source = self.source_dataset(env, EvalMode::Fit)?;
        let actual = source.table().fingerprint();
        if let Some(expected) = expected_source {
            if actual != expected {
                return Err(PlannerError::SourceMismatch {
                    expected: expected.to_owned(),
                    actual,
                });
            }
        }
        let source_rows = source.row_count();
        let mut appearance = match mode {
            EvalMode::Preview => source.head(env.preview_rows()),
            EvalMode::Fit => source,
        };
        let beginning = match mode {
            EvalMode::Fit => actual.clone(),
            EvalMode::Preview => appearance.table().fingerprint(),
        };
        let evidence = Evidence {
            preview: mode == EvalMode::Preview,
            rows_checked: appearance.row_count(),
            source_rows,
            fingerprint: beginning.clone(),
        };
        let seed_input = essence.seed.as_ref().map(|seed| {
            check_seed(
                seed,
                schema,
                appearance.table().dataframe(),
                "input",
                Some(evidence.clone()),
            )
            .map_err(|ground| SeedReadError { ground, evidence })
        });

        let planned = self.prepare_stage(essence, schema, &appearance, env, mode)?;
        let admission = Admission::from_execution(&planned.execution);
        debug_assert_eq!(planned.admitted.as_slice(), admission.admitted());
        let link = Link::new(planned.execution.lazyframe.clone());
        let path = Path::new(planned.downloaded.clone());
        path.plan()
            .resolved()
            .map_err(|error| unresolved(&error.to_string(), &admission))?;

        let node = path.collect().map_err(frame_error)?;
        *appearance.table_mut() = node.dataframe().clone();
        let base = BaseFrame::from_components(node, link, path);
        let judgment_report =
            planned.analyze_judgments(essence, schema, &appearance, seed_input.as_ref());
        let end = appearance.table().fingerprint();
        let realized = schema.map(|schema| realize_appearance(schema, &base));
        let image = realize_image(essence, &planned.execution, &ImageOptions::default());
        let evidenced_essence = evidenced_essence(essence, &planned.execution, schema);

        Ok(PlannedStage {
            appearance,
            source_fingerprint: actual,
            beginning,
            end,
            admission,
            image,
            base,
            realized,
            judgment_report,
            evidenced_essence,
            seed_input,
            inferences: planned.inferences,
        })
    }

    pub(crate) fn admitted_row_judgment<'a>(
        essence: &'a ModelEssence,
        schema: Option<&'a MeaningSchema>,
        admitted: &[String],
        feature: &str,
    ) -> Result<AdmittedRowJudgment<'a>, String> {
        if !admitted.iter().any(|name| name == feature) {
            return Err(format!("premise Feature `{feature}` was not admitted"));
        }
        let marked = essence
            .features
            .iter()
            .find(|marked| marked.feature.name() == Some(feature) && marked.subject == Subject::Row)
            .ok_or_else(|| format!("`{feature}` is not a judgment of each row"))?;
        let (attribute, sort) = marked
            .structure
            .as_ref()
            .and_then(one_test)
            .ok_or_else(|| format!("`{feature}` is not one attribute-and-sort judgment"))?;
        let taxonomy = schema
            .and_then(|schema| schema.taxonomy())
            .ok_or_else(|| "the Model's Form has no taxonomy".to_string())?;
        Ok(AdmittedRowJudgment {
            attribute,
            sort,
            taxonomy,
        })
    }
}

fn evidenced_essence(
    essence: &ModelEssence,
    execution: &super::exec::Execution,
    schema: Option<&MeaningSchema>,
) -> Option<FeatStruct> {
    let mut current = essence.seed.clone();
    for (marked, executed) in essence.features.iter().zip(&execution.features) {
        let Some(mark) = marked
            .structure
            .as_ref()
            .filter(|_| executed.applied && marked.subject == Subject::Model)
        else {
            continue;
        };
        current = Some(match current {
            None => mark.clone(),
            Some(essence) => unify_under(schema, &essence, mark).unwrap_or(essence),
        });
    }
    current
}

fn frame_error(error: crate::collections::dataframe::pl::PolarsError) -> PlannerError {
    PlannerError::Plan(PlanError::Frame(GDSFrameError::from(error)))
}

fn unresolved(error: &str, admission: &Admission) -> PlannerError {
    let reason = error.lines().next().unwrap_or(error).to_string();
    let refused = admission
        .refused()
        .iter()
        .filter(|refusal| reason.contains(&format!("\"{}\"", refusal.feature)))
        .map(|refusal| {
            format!(
                "; Feature `{}` was refused ({}): {}",
                refusal.feature,
                refusal.reason.as_str(),
                refusal.ground
            )
        })
        .collect::<String>();
    PlannerError::Unresolved { reason, refused }
}
