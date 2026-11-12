//! Box 2 — Feature execution (form unfolding).
//!
//! This module is the second stage of the Dataset substrate's three-band form
//! execution. It consumes a [`ModelEssence`] produced by
//! [`crate::collections::dataset::model::prep::prepare_model`] and lowers each
//! [`MarkedFeature`] onto a `GDSLazyFrame`, threading [`Modality`] through the
//! lowering so the resulting plan is *form-aware*, not just column-additive.
//!
//! Pipeline position:
//!
//! ```text
//! ┌──────────────────────────────────────────────────────────────┐
//! │ Box 1 — Model preparation                                    │
//! │   prepare_model(...) -> ModelEssence                         │
//! └─────────────────────────────────┬────────────────────────────┘
//!                                   │
//! ┌─────────────────────────────────▼────────────────────────────┐
//! │ Box 2 — Feature execution (this module)                      │
//! │   execute_essence(essence, lf) -> Execution                  │
//! │     - Necessary  → lower + mark as required column           │
//! │     - Contingent → lower as plain column                     │
//! │     - Impossible → skip; record contradiction                │
//! │     - Possible / Unknown → defer (skip)                      │
//! └─────────────────────────────────┬────────────────────────────┘
//!                                   │
//! ┌─────────────────────────────────▼────────────────────────────┐
//! │ Box 3 — Image realization                                    │
//! │   collect Execution -> OntologyDataFrameImage                │
//! └──────────────────────────────────────────────────────────────┘
//! ```
//!
//! What this module is *not*:
//! - Not a query optimizer (Polars Lazy already is).
//! - Not a runtime collector (Box 3 owns `.collect()`).
//! - Not a contradiction resolver (Box 1 detects, Box 3 reports, policy lives
//!   above the substrate).
//!
//! Lowering policy by modality:
//! - **Necessary** features run [`Feature::apply_to_lazyframe`] *and* their
//!   mark is lowered to a `GDSLazyFrame::filter` predicate so the runtime plan
//!   actually enforces the essence the model committed to. Only scalar
//!   top-level mark entries (`Text` / `Number` / `Bool`) targeting columns
//!   present in the lazy schema are lowered; structural mark entries
//!   (`Struct` / `List` / `Variable` / reentrances) are left untouched and
//!   stay symbolic in the receipt.
//! - **Contingent** features run [`Feature::apply_to_lazyframe`] without any
//!   constraint enforcement.
//! - **Impossible** features are skipped; Box 3 records the contradiction.
//! - **Possible / Unknown** are deferred (skipped).
//!
//! Features are **additive**: a Feature may only add columns. Before a
//! Necessary or Contingent feature is lowered, Box 2 admits it: its plan must
//! contain no `select` or `filter`, and the lowered plan must resolve against
//! the frame as Polars sees it (see [`lower_additive`]). A feature that fails
//! admission is skipped as [`ExecutionAction::SkippedUnrealizable`] with its
//! ground recorded on the receipt, and the frame is left as it was, so later
//! features still run.
//!
//! Box 2 still does not call `.collect()`. If a Necessary mark targets a
//! column that does not exist, schema probing fails closed: the constraint
//! is silently *not* lowered (Box 2 stays total), and the missing-column
//! contradiction surfaces at Box 3 collect time. Box 1 remains the place
//! where formally-impossible essence is detected; Box 2 only enforces what
//! the runtime schema actually exposes.

use crate::collections::dataframe::col;
use crate::collections::dataframe::lit;
use crate::collections::dataframe::GDSLazyFrame;

use crate::collections::dataset::feature::featstruct::{FeatStruct, FeatValue};
use crate::collections::dataset::feature::mediator::MediatorProvenance;
use crate::collections::dataset::feature::Feature;
use crate::collections::dataset::model::appropriateness::{EdgeTyping, MeaningSchema};
use crate::collections::dataset::model::dependency::{feature_labels, FeatureDependencies};
use crate::collections::dataset::model::prep::{
    MarkedFeature, Modality, ModelEssence, PreparationStep,
};

/// One feature's outcome inside an execution pass.
///
/// Every feature in the input [`ModelEssence`] produces an
/// [`ExecutedFeature`], whether or not it was actually lowered onto the
/// `GDSLazyFrame`. This keeps Box 3's image construction deterministic and
/// total (no silent drops).
#[derive(Debug, Clone)]
pub struct ExecutedFeature {
    /// Optional feature name, carried through from [`Feature::name`].
    pub name: Option<String>,
    /// The mark this feature predicates, if any.
    pub mark: Option<FeatStruct>,
    /// Modality stamp from Box 1.
    pub modality: Modality,
    /// Whether Box 2 actually applied the feature to the `GDSLazyFrame`.
    pub applied: bool,
    /// Box 1's preparation step (carried through for Box 3 provenance).
    pub derivation: PreparationStep,
    /// Optional mediator provenance carried from Box 1 for later manifests.
    pub provenance: Option<MediatorProvenance>,
    /// Human-readable note for what Box 2 chose to do.
    pub action: ExecutionAction,
    /// Why the feature was refused, when `action` is
    /// [`ExecutionAction::SkippedUnrealizable`].
    pub ground: Option<String>,
}

/// What Box 2 did with a single feature.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutionAction {
    /// Lowered onto the `GDSLazyFrame` as a required column (Necessary mark).
    AppliedRequired,
    /// Lowered onto the `GDSLazyFrame` as a plain column (Contingent mark).
    AppliedContingent,
    /// Skipped because the mark contradicted the model's essence.
    SkippedImpossible,
    /// Skipped because preparation could not determine modality, or the
    /// modality is reserved for a future lowering policy.
    SkippedDeferred,
    /// Skipped because the feature is not additive or does not resolve against
    /// the frame; [`ExecutedFeature::ground`] says why.
    SkippedUnrealizable,
    /// Skipped because its mark is not appropriate to the Model's meaning schema;
    /// [`ExecutedFeature::ground`] lists the violations. The Form is checked
    /// before the Essence, so this takes precedence over `SkippedImpossible`.
    SkippedInappropriate,
    /// Skipped because a Feature it reads a column from was refused, so the column is
    /// not there; [`ExecutedFeature::ground`] names it and why it was refused.
    SkippedDependency,
    /// Skipped because it reads a column as one sort but the Feature that provides it
    /// only promises a broader one: the dependency is ill typed under the Model's Form.
    /// [`ExecutedFeature::ground`] says which.
    SkippedIllTyped,
}

impl ExecutionAction {
    pub fn is_applied(&self) -> bool {
        matches!(self, Self::AppliedRequired | Self::AppliedContingent)
    }

    /// The action as the image and the receipts name it: `applied-required`,
    /// `skipped-unrealizable`, and so on.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::AppliedRequired => "applied-required",
            Self::AppliedContingent => "applied-contingent",
            Self::SkippedImpossible => "skipped-impossible",
            Self::SkippedDeferred => "skipped-deferred",
            Self::SkippedUnrealizable => "skipped-unrealizable",
            Self::SkippedInappropriate => "skipped-inappropriate",
            Self::SkippedDependency => "skipped-dependency",
            Self::SkippedIllTyped => "skipped-ill-typed",
        }
    }
}

/// Receipt of one Box 2 execution pass over a [`ModelEssence`].
///
/// Holds the post-lowering `GDSLazyFrame` plus a per-feature [`ExecutedFeature`]
/// trace. Box 3 consumes this to materialize the
/// [`crate::collections::dataset::lab::compile::OntologyDataFrameImage`].
#[derive(Clone)]
pub struct Execution {
    /// The `GDSLazyFrame` after all applicable features have been lowered.
    pub lazyframe: GDSLazyFrame,
    /// One entry per input feature, in input order.
    pub features: Vec<ExecutedFeature>,
}

impl std::fmt::Debug for Execution {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Execution")
            .field("lazyframe", &"<GDSLazyFrame>")
            .field("features", &self.features)
            .finish()
    }
}

impl Execution {
    /// Iterate over features that were actually applied to the `GDSLazyFrame`.
    pub fn applied(&self) -> impl Iterator<Item = &ExecutedFeature> {
        self.features.iter().filter(|f| f.applied)
    }

    /// Iterate over features that were skipped because of an
    /// [`Modality::Impossible`] mark.
    pub fn impossibilities(&self) -> impl Iterator<Item = &ExecutedFeature> {
        self.features
            .iter()
            .filter(|f| f.action == ExecutionAction::SkippedImpossible)
    }

    /// Iterate over features refused because they are not additive or do not
    /// resolve against the frame.
    pub fn unrealizable(&self) -> impl Iterator<Item = &ExecutedFeature> {
        self.features
            .iter()
            .filter(|f| f.action == ExecutionAction::SkippedUnrealizable)
    }

    /// Iterate over features that were deferred (Possible / Unknown).
    pub fn deferred(&self) -> impl Iterator<Item = &ExecutedFeature> {
        self.features
            .iter()
            .filter(|f| f.action == ExecutionAction::SkippedDeferred)
    }

    /// Total number of features stamped with each modality, derived from the
    /// receipt rather than the source essence.
    pub fn count(&self, modality: Modality) -> usize {
        self.features
            .iter()
            .filter(|f| f.modality == modality)
            .count()
    }
}

/// Lower a single [`MarkedFeature`] onto `lf` according to its modality.
///
/// Returns the (possibly updated) `GDSLazyFrame` and an [`ExecutedFeature`]
/// receipt. `Necessary` features additionally have their scalar mark
/// entries lowered to `filter` predicates against existing columns; see
/// [`enforce_necessary_mark`].
pub fn execute_marked(lf: GDSLazyFrame, marked: &MarkedFeature) -> (GDSLazyFrame, ExecutedFeature) {
    execute_marked_in(lf, marked, None)
}

/// Like [`execute_marked`], with the Model's meaning schema. A feature whose mark
/// is not appropriate to the schema is not executed: the Form is what the faculty
/// can disclose at all, so it is checked before the Essence.
pub fn execute_marked_in(
    lf: GDSLazyFrame,
    marked: &MarkedFeature,
    schema: Option<&MeaningSchema>,
) -> (GDSLazyFrame, ExecutedFeature) {
    let name = marked.feature.name().map(|s| s.to_string());
    let mark = marked.mark.clone();
    let modality = marked.modality;
    let derivation = marked.derivation.clone();
    let provenance = marked.provenance.clone();

    let admit = |lf: GDSLazyFrame, applied_action: ExecutionAction| match lower_additive(
        lf.clone(),
        &marked.feature,
    ) {
        Ok(lowered) => {
            let next = match (&marked.mark, modality) {
                (Some(m), Modality::Necessary) => enforce_necessary_mark(lowered, m),
                _ => lowered,
            };
            (next, true, applied_action, None)
        }
        Err(ground) => (
            lf,
            false,
            ExecutionAction::SkippedUnrealizable,
            Some(ground),
        ),
    };

    let ill_typed = schema.and_then(|schema| {
        let found = schema.check(marked.mark.as_ref()?);
        (!found.is_empty()).then(|| {
            let violations: Vec<String> = found.iter().map(ToString::to_string).collect();
            format!(
                "not appropriate to the Model's meaning schema: {}",
                violations.join("; ")
            )
        })
    });

    let (next_lf, applied, action, ground) = if let Some(ground) = ill_typed {
        (
            lf,
            false,
            ExecutionAction::SkippedInappropriate,
            Some(ground),
        )
    } else {
        match modality {
            Modality::Necessary => admit(lf, ExecutionAction::AppliedRequired),
            Modality::Contingent => admit(lf, ExecutionAction::AppliedContingent),
            Modality::Impossible => (lf, false, ExecutionAction::SkippedImpossible, None),
            Modality::Possible | Modality::Unknown => {
                (lf, false, ExecutionAction::SkippedDeferred, None)
            }
        }
    };

    (
        next_lf,
        ExecutedFeature {
            name,
            mark,
            modality,
            applied,
            derivation,
            provenance,
            action,
            ground,
        },
    )
}

/// Admit one additive feature onto `lf`, or say why it cannot be.
///
/// A feature is admitted when its plan only adds columns (no `select`, no
/// `filter`), none of those columns already exists in `lf` (a feature adds a
/// column, it does not overwrite one), and the lowered plan resolves against
/// `lf` as Polars sees it, so a feature that reads a column the frame does not
/// have is refused here, before anything runs. The error is the ground recorded
/// on the receipt.
pub fn lower_additive(lf: GDSLazyFrame, feature: &Feature) -> Result<GDSLazyFrame, String> {
    if let Some((index, kind)) = feature.plan().first_non_additive_step() {
        return Err(format!(
            "step {index} `{kind}` is not additive: a Feature may only add columns"
        ));
    }
    let input = resolve(&lf)?;
    if let Some(name) = feature
        .plan()
        .added_columns()
        .into_iter()
        .find(|name| input.schema().contains(name.as_str()))
    {
        return Err(format!(
            "column `{name}` already exists in the frame: a Feature adds a column, it does not overwrite one"
        ));
    }
    let lowered = feature.apply_to_lazyframe(lf);
    resolve(&lowered)?;
    Ok(lowered)
}

fn resolve(lf: &GDSLazyFrame) -> Result<crate::collections::dataframe::GDSIrPlan, String> {
    lf.plan().resolved().map_err(|error| {
        let reason = error.to_string();
        format!(
            "does not resolve against the frame: {}",
            reason.lines().next().unwrap_or(&reason)
        )
    })
}

/// Execute every feature in `essence` against `lf`, providers before readers.
///
/// Walks the essence's features in the order their dependencies imply (see
/// [`FeatureDependencies`]: a Feature that reads a column another adds runs after it,
/// ties keep the declared order), lowering each via [`execute_marked`]. The receipts
/// come back in the declared order. A Feature whose provider was refused, and whose
/// column is therefore missing, is skipped as [`ExecutionAction::SkippedDependency`].
/// If the dependencies are cyclic there is no order, and the declared one is used: the
/// Features on the cycle then fail to resolve and are refused as unrealizable (a
/// MetaFrame refuses the cycle outright, earlier). The accumulated essence on
/// `essence` is *not* applied as a global `filter` here — global essence enforcement
/// is Box 3 / image realization concern. Box 2 only commits to *per-feature* form
/// unfolding.
pub fn execute_essence(essence: &ModelEssence, lf: GDSLazyFrame) -> Execution {
    execute_essence_in(essence, lf, None)
}

/// Like [`execute_essence`], with the Model's meaning schema; see
/// [`execute_marked_in`].
pub fn execute_essence_in(
    essence: &ModelEssence,
    lf: GDSLazyFrame,
    schema: Option<&MeaningSchema>,
) -> Execution {
    let count = essence.features.len();
    let dependencies = FeatureDependencies::of(&essence.features).ok();
    let order: Vec<usize> = match &dependencies {
        Some(dependencies) => dependencies.order(),
        None => (0..count).collect(),
    };
    let labels = feature_labels(&essence.features);

    let mut current = lf;
    let mut slots: Vec<Option<ExecutedFeature>> = vec![None; count];
    for index in order {
        let marked = &essence.features[index];
        let blocked = dependencies
            .as_ref()
            .and_then(|dependencies| blocked_by(dependencies, index, &slots, &labels, &current));
        // Only a Feature that would otherwise run has its dependencies typed: the Form and
        // the Essence are checked first, and a refused provider has already blocked it.
        let ill_typed = match (&blocked, &dependencies, schema) {
            (None, Some(dependencies), Some(schema))
                if matches!(marked.modality, Modality::Necessary | Modality::Contingent) =>
            {
                ill_typed_by(dependencies, index, essence, &slots, &labels, schema)
            }
            _ => None,
        };
        let (next, executed) = match (blocked, ill_typed) {
            (Some(ground), _) => (
                current,
                skipped_for(marked, ExecutionAction::SkippedDependency, ground),
            ),
            (None, Some(ground)) => (
                current,
                skipped_for(marked, ExecutionAction::SkippedIllTyped, ground),
            ),
            (None, None) => execute_marked_in(current, marked, schema),
        };
        current = next;
        slots[index] = Some(executed);
    }
    Execution {
        lazyframe: current,
        features: slots
            .into_iter()
            .map(|slot| slot.expect("every feature is in the order"))
            .collect(),
    }
}

/// Why `index` cannot run: a Feature it reads a column from was not applied, and the
/// column is not in the frame some other way. `None` if nothing blocks it.
fn blocked_by(
    dependencies: &FeatureDependencies,
    index: usize,
    slots: &[Option<ExecutedFeature>],
    labels: &[String],
    current: &GDSLazyFrame,
) -> Option<String> {
    let refused: Vec<(usize, &str)> = dependencies
        .providers_of(index)
        .into_iter()
        .filter(|(provider, _)| slots[*provider].as_ref().is_some_and(|slot| !slot.applied))
        .collect();
    if refused.is_empty() {
        return None;
    }
    let schema = current.clone().collect_schema().ok()?;
    let grounds: Vec<String> = refused
        .into_iter()
        .filter(|(_, column)| !schema.contains(column))
        .map(|(provider, column)| {
            let slot = slots[provider].as_ref().expect("checked above");
            let why = match &slot.ground {
                Some(ground) => format!("{}: {ground}", slot.action.as_str()),
                None => slot.action.as_str().to_string(),
            };
            format!(
                "depends on `{}` for column `{column}`, which was not admitted ({why})",
                labels[provider]
            )
        })
        .collect();
    (!grounds.is_empty()).then(|| grounds.join("; "))
}

/// Why `index` cannot run for the type of what it reads: a provider that actually supplied
/// a column it reads promises a sort the reader does not accept. `None` if every
/// dependency is well typed or untyped.
fn ill_typed_by(
    dependencies: &FeatureDependencies,
    index: usize,
    essence: &ModelEssence,
    slots: &[Option<ExecutedFeature>],
    labels: &[String],
    schema: &MeaningSchema,
) -> Option<String> {
    let grounds: Vec<String> = dependencies
        .providers_of(index)
        .into_iter()
        .filter(|(provider, _)| slots[*provider].as_ref().is_some_and(|slot| slot.applied))
        .filter_map(|(provider, column)| {
            match schema.type_edge(
                column,
                essence.features[provider].mark.as_ref(),
                essence.features[index].mark.as_ref(),
            ) {
                EdgeTyping::IllTyped {
                    requires, provides, ..
                } => Some(format!(
                    "reads `{column}` as `{requires}`, but `{}` provides only `{provides}`",
                    labels[provider]
                )),
                _ => None,
            }
        })
        .collect();
    (!grounds.is_empty()).then(|| grounds.join("; "))
}

fn skipped_for(marked: &MarkedFeature, action: ExecutionAction, ground: String) -> ExecutedFeature {
    ExecutedFeature {
        name: marked.feature.name().map(str::to_string),
        mark: marked.mark.clone(),
        modality: marked.modality,
        applied: false,
        derivation: marked.derivation.clone(),
        provenance: marked.provenance.clone(),
        action,
        ground: Some(ground),
    }
}

/// Lower a `Necessary` mark to `GDSLazyFrame::filter` predicates.
///
/// Walks the top-level entries of `mark` (when it is a `FeatStruct::Dict`)
/// and adds a `col(key) == lit(value)` filter for each scalar entry whose
/// key matches a column in `lf`'s lazy schema. Structural entries
/// (`Struct` / `List` / `Variable` / reentrances) and entries targeting
/// unknown columns are left untouched — they remain symbolic on the
/// [`ExecutedFeature::mark`] receipt for Box 3 to record.
///
/// If schema probing fails (e.g. an upstream Polars planning error), this
/// returns `lf` unchanged so Box 2 stays total. The downstream
/// `.collect()` will surface the original error.
pub fn enforce_necessary_mark(lf: GDSLazyFrame, mark: &FeatStruct) -> GDSLazyFrame {
    let dict = match mark {
        FeatStruct::Dict(d) => d,
        // Non-dict marks have no top-level column mapping to enforce.
        FeatStruct::List(_) => return lf,
    };

    let schema = match lf.clone().collect_schema() {
        Ok(s) => s,
        Err(_) => return lf,
    };

    let mut current = lf;
    for (key, value) in dict {
        if !schema.contains(key.as_str()) {
            continue;
        }
        let predicate = match value {
            FeatValue::Text(s) => col(key.as_str()).eq(lit(s.clone())),
            FeatValue::Number(n) => col(key.as_str()).eq(lit(*n)),
            FeatValue::Bool(b) => col(key.as_str()).eq(lit(*b)),
            // Structural / symbolic entries are not lowered to predicates.
            _ => continue,
        };
        current = current.filter(predicate);
    }
    current
}

/// Execute a standalone [`Feature`] without modality (treated as Contingent).
///
/// Convenience for callers that have a `Feature` but no `ModelEssence` yet.
/// Equivalent to [`Feature::apply_to_lazyframe`] but returns a one-element
/// [`Execution`] receipt so the caller has uniform downstream handling.
pub fn execute_feature(lf: GDSLazyFrame, feature: &Feature) -> Execution {
    let (next, applied, action, ground) = match lower_additive(lf.clone(), feature) {
        Ok(lowered) => (lowered, true, ExecutionAction::AppliedContingent, None),
        Err(ground) => (
            lf,
            false,
            ExecutionAction::SkippedUnrealizable,
            Some(ground),
        ),
    };
    let executed = ExecutedFeature {
        name: feature.name().map(|s| s.to_string()),
        mark: None,
        modality: Modality::Contingent,
        applied,
        derivation: PreparationStep {
            feature_name: feature.name().map(|s| s.to_string()),
            modality: Modality::Contingent,
            note: "executed without preparation — contingent by default".to_string(),
        },
        provenance: None,
        action,
        ground,
    };
    Execution {
        lazyframe: next,
        features: vec![executed],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataset::feature::featstruct::{FeatDict, FeatStruct, FeatValue};
    use crate::collections::dataset::feature::mediator::{MediatorId, MediatorProvenance};
    use crate::collections::dataset::model::prep::{prepare_model, FeatureMark};
    use crate::collections::dataset::model::{ModelId, ModelKind, ModelSpec, ModelView};
    use crate::collections::dataset::plan::{Plan, PlanSource};
    use crate::tbl;

    fn spec() -> ModelSpec {
        ModelSpec {
            id: ModelId("test".to_string()),
            kind: ModelKind::FeatureModel,
            input: ModelView::Tokens,
            output: ModelView::Features,
            description: None,
        }
    }

    fn feature(name: &str) -> Feature {
        Feature::new(Plan::new(PlanSource::Var("x".to_string()))).named(name)
    }

    fn dict(pairs: &[(&str, FeatValue)]) -> FeatStruct {
        let mut d = FeatDict::new();
        for (k, v) in pairs {
            d.insert((*k).to_string(), v.clone());
        }
        FeatStruct::Dict(d)
    }

    fn provenance(id: &str) -> MediatorProvenance {
        MediatorProvenance::new(MediatorId::feature(id), "feature", "test", "v1", "unit")
    }

    fn lf() -> GDSLazyFrame {
        tbl!((a: i64 => [1, 2, 3])).unwrap().lazy().into()
    }

    #[test]
    fn execute_essence_runs_executable_and_skips_impossibles() {
        let seed = dict(&[("pos", FeatValue::text("noun"))]);
        let bad = dict(&[("pos", FeatValue::text("verb"))]);
        let ok = dict(&[("num", FeatValue::text("sg"))]);

        let essence = prepare_model(
            spec(),
            Some(seed),
            vec![
                FeatureMark::required(feature("a"), bad),
                FeatureMark::optional(feature("b"), ok),
                FeatureMark::contingent(feature("c")),
            ],
        )
        .unwrap();

        let exec = execute_essence(&essence, lf());

        // Three receipts, one per input feature.
        assert_eq!(exec.features.len(), 3);

        // a is Impossible -> skipped.
        assert_eq!(exec.features[0].action, ExecutionAction::SkippedImpossible);
        assert!(!exec.features[0].applied);

        // b is Contingent -> applied as contingent.
        assert_eq!(exec.features[1].action, ExecutionAction::AppliedContingent);
        assert!(exec.features[1].applied);

        // c is Contingent -> applied as contingent.
        assert_eq!(exec.features[2].action, ExecutionAction::AppliedContingent);
        assert!(exec.features[2].applied);

        assert_eq!(exec.applied().count(), 2);
        assert_eq!(exec.impossibilities().count(), 1);
        assert_eq!(exec.deferred().count(), 0);
    }

    #[test]
    fn necessary_features_tagged_as_required() {
        let m = dict(&[("pos", FeatValue::text("noun"))]);
        let essence =
            prepare_model(spec(), None, vec![FeatureMark::required(feature("a"), m)]).unwrap();
        let exec = execute_essence(&essence, lf());
        assert_eq!(exec.features[0].action, ExecutionAction::AppliedRequired);
        assert_eq!(exec.features[0].modality, Modality::Necessary);
    }

    #[test]
    fn execute_feature_yields_contingent_singleton() {
        let exec = execute_feature(lf(), &feature("solo"));
        assert_eq!(exec.features.len(), 1);
        assert_eq!(exec.features[0].action, ExecutionAction::AppliedContingent);
        assert!(exec.features[0].applied);
    }

    #[test]
    fn mediator_provenance_survives_execution() {
        let provenance = provenance("feature:solo");
        let essence = prepare_model(
            spec(),
            None,
            vec![FeatureMark::contingent(feature("solo")).with_provenance(provenance.clone())],
        )
        .unwrap();

        let exec = execute_essence(&essence, lf());

        assert_eq!(exec.features[0].provenance.as_ref(), Some(&provenance));
    }

    #[test]
    fn empty_essence_returns_unchanged_lazyframe_and_empty_receipt() {
        let essence = prepare_model(spec(), None, vec![]).unwrap();
        let exec = execute_essence(&essence, lf());
        assert!(exec.features.is_empty());
        assert_eq!(exec.applied().count(), 0);
    }

    #[test]
    fn necessary_text_mark_filters_rows_on_matching_column() {
        let frame = tbl!(
            (pos: ["noun", "verb", "noun"]),
            (n: i64 => [1, 2, 3]),
        )
        .unwrap()
        .lazy()
        .into();

        let m = dict(&[("pos", FeatValue::text("noun"))]);
        let essence =
            prepare_model(spec(), None, vec![FeatureMark::required(feature("a"), m)]).unwrap();
        let exec = execute_essence(&essence, frame);

        let collected = exec.lazyframe.collect().unwrap();
        assert_eq!(collected.height(), 2);
        let pos = collected.column("pos").unwrap().str().unwrap();
        assert!(pos.into_no_null_iter().all(|v| v == "noun"));
    }

    #[test]
    fn necessary_int_and_bool_marks_chain_filters() {
        let frame = tbl!(
            (k: i64 => [1, 1, 2, 1]),
            (ok: [true, false, true, true]),
        )
        .unwrap()
        .lazy()
        .into();

        let m = dict(&[("k", FeatValue::Number(1)), ("ok", FeatValue::Bool(true))]);
        let essence =
            prepare_model(spec(), None, vec![FeatureMark::required(feature("a"), m)]).unwrap();
        let exec = execute_essence(&essence, frame);

        let collected = exec.lazyframe.collect().unwrap();
        assert_eq!(collected.height(), 2);
    }

    #[test]
    fn necessary_mark_with_unknown_column_does_not_filter() {
        let frame = tbl!((a: i64 => [1, 2, 3])).unwrap().lazy().into();

        // mark targets `pos`, which does not exist in the frame schema.
        let m = dict(&[("pos", FeatValue::text("noun"))]);
        let essence =
            prepare_model(spec(), None, vec![FeatureMark::required(feature("x"), m)]).unwrap();
        let exec = execute_essence(&essence, frame);

        // Unknown column => filter not lowered, frame still collects all rows.
        let collected = exec.lazyframe.collect().unwrap();
        assert_eq!(collected.height(), 3);
        // Receipt still records Necessary + AppliedRequired.
        assert_eq!(exec.features[0].modality, Modality::Necessary);
        assert_eq!(exec.features[0].action, ExecutionAction::AppliedRequired);
    }

    #[test]
    fn necessary_mark_with_structural_value_is_left_symbolic() {
        let frame = tbl!((pos: ["noun", "verb"])).unwrap().lazy().into();

        // Struct-valued mark entry has no scalar lowering; should not filter.
        let nested = dict(&[("inner", FeatValue::text("x"))]);
        let mut outer = FeatDict::new();
        outer.insert("agreement".to_string(), FeatValue::Struct(nested));
        let m = FeatStruct::Dict(outer);

        let essence =
            prepare_model(spec(), None, vec![FeatureMark::required(feature("a"), m)]).unwrap();
        let exec = execute_essence(&essence, frame);

        let collected = exec.lazyframe.collect().unwrap();
        assert_eq!(collected.height(), 2);
    }

    #[test]
    fn contingent_mark_does_not_filter() {
        let frame = tbl!((pos: ["noun", "verb", "noun"])).unwrap().lazy().into();

        let m = dict(&[("pos", FeatValue::text("noun"))]);
        // optional => Contingent (not Necessary), so no enforcement.
        let essence =
            prepare_model(spec(), None, vec![FeatureMark::optional(feature("a"), m)]).unwrap();
        let exec = execute_essence(&essence, frame);

        let collected = exec.lazyframe.collect().unwrap();
        assert_eq!(collected.height(), 3);
        assert_eq!(exec.features[0].action, ExecutionAction::AppliedContingent);
    }

    fn additive(name: &str, expr: crate::collections::dataframe::GDSExpr) -> Feature {
        Feature::additive(PlanSource::Var("x".to_string()), name, expr)
    }

    fn column_names(lf: GDSLazyFrame) -> Vec<String> {
        lf.collect()
            .unwrap()
            .get_column_names()
            .iter()
            .map(|name| name.to_string())
            .collect()
    }

    #[test]
    fn additive_features_compose_and_later_ones_read_earlier_ones() {
        let essence = prepare_model(
            spec(),
            None,
            vec![
                FeatureMark::contingent(additive("double", col("a") * lit(2_i64))),
                FeatureMark::contingent(additive("quad", col("double") * lit(2_i64))),
            ],
        )
        .unwrap();

        let exec = execute_essence(&essence, lf());

        assert!(exec
            .features
            .iter()
            .all(|f| f.applied && f.ground.is_none()));
        let df = exec.lazyframe.collect().unwrap();
        assert_eq!(
            df.column("quad")
                .unwrap()
                .i64()
                .unwrap()
                .into_no_null_iter()
                .collect::<Vec<_>>(),
            [4, 8, 12]
        );
    }

    #[test]
    fn a_select_feature_is_refused_with_its_ground_and_does_not_poison_the_rest() {
        let drops_columns =
            Feature::new(Plan::new(PlanSource::Var("x".to_string())).select([col("a")]))
                .named("only_a");
        let essence = prepare_model(
            spec(),
            None,
            vec![
                FeatureMark::contingent(additive("double", col("a") * lit(2_i64))),
                FeatureMark::contingent(drops_columns),
                FeatureMark::contingent(additive("triple", col("a") * lit(3_i64))),
            ],
        )
        .unwrap();

        let exec = execute_essence(&essence, lf());

        assert_eq!(
            exec.features[1].action,
            ExecutionAction::SkippedUnrealizable
        );
        assert!(!exec.features[1].applied);
        let ground = exec.features[1].ground.as_deref().unwrap();
        assert!(ground.contains("`select` is not additive"), "{ground}");
        assert_eq!(exec.unrealizable().count(), 1);
        assert_eq!(column_names(exec.lazyframe), ["a", "double", "triple"]);
    }

    #[test]
    fn a_feature_reading_a_missing_column_is_refused_before_anything_runs() {
        let essence = prepare_model(
            spec(),
            None,
            vec![
                FeatureMark::contingent(additive("ghost", col("nope") * lit(2_i64))),
                FeatureMark::contingent(additive("double", col("a") * lit(2_i64))),
            ],
        )
        .unwrap();

        let exec = execute_essence(&essence, lf());

        assert_eq!(
            exec.features[0].action,
            ExecutionAction::SkippedUnrealizable
        );
        let ground = exec.features[0].ground.as_deref().unwrap();
        assert!(ground.contains("does not resolve"), "{ground}");
        assert!(ground.contains("nope"), "{ground}");
        assert_eq!(column_names(exec.lazyframe), ["a", "double"]);
    }

    #[test]
    fn an_unrealizable_necessary_feature_enforces_nothing() {
        let essence = prepare_model(
            spec(),
            None,
            vec![FeatureMark::required(
                additive("ghost", col("nope") * lit(2_i64)),
                dict(&[("a", FeatValue::Number(1))]),
            )],
        )
        .unwrap();
        assert_eq!(essence.features[0].modality, Modality::Necessary);

        let exec = execute_essence(&essence, lf());

        // Had the mark been enforced, `a == 1` would have kept one row.
        assert_eq!(
            exec.features[0].action,
            ExecutionAction::SkippedUnrealizable
        );
        assert_eq!(exec.lazyframe.collect().unwrap().height(), 3);
    }

    #[test]
    fn a_feature_that_would_overwrite_an_existing_column_is_refused() {
        let essence = prepare_model(
            spec(),
            None,
            vec![
                FeatureMark::contingent(additive("a", col("a") * lit(10_i64))),
                FeatureMark::contingent(additive("double", col("a") * lit(2_i64))),
                FeatureMark::contingent(additive("double", col("a") * lit(3_i64))),
            ],
        )
        .unwrap();

        let exec = execute_essence(&essence, lf());

        // `a` exists in the source and `double` was added by the feature before it.
        assert_eq!(
            exec.features[0].action,
            ExecutionAction::SkippedUnrealizable
        );
        assert_eq!(exec.features[1].action, ExecutionAction::AppliedContingent);
        assert_eq!(
            exec.features[2].action,
            ExecutionAction::SkippedUnrealizable
        );
        let ground = exec.features[2].ground.as_deref().unwrap();
        assert!(ground.contains("`double` already exists"), "{ground}");
        let df = exec.lazyframe.collect().unwrap();
        assert_eq!(
            df.column("double")
                .unwrap()
                .i64()
                .unwrap()
                .into_no_null_iter()
                .collect::<Vec<_>>(),
            [2, 4, 6]
        );
    }

    #[test]
    fn execute_feature_reports_an_unrealizable_singleton() {
        let exec = execute_feature(lf(), &additive("ghost", col("nope") * lit(2_i64)));

        assert_eq!(
            exec.features[0].action,
            ExecutionAction::SkippedUnrealizable
        );
        assert!(exec.features[0].ground.is_some());
        assert_eq!(exec.lazyframe.collect().unwrap().width(), 1);
    }
}
