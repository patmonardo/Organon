//! An Image records the Model, Feature decisions, constraints and provenance
//! of one execution. Building it reads the execution report without collecting
//! rows. FrameFolder saves the eight tables below under `history/image`.
//!
//! | frame | what it is |
//! |---|---|
//! | `image` | one row: `image_id`, `engine` |
//! | `models`, `model_ontologies` | the Model rows, and the ontology ids each carries (one row per id) |
//! | `features`, `feature_ontologies` | the Feature rows (`model_id` null for none), and their ontology ids |
//! | `constraints`, `queries` | `ontology_id`, `constraint_id` or `query_id`, `language`, `text` |
//! | `provenance` | `source`, `specification_id`, `runtime_mode`, `substrate`, `generated_at_unix_ms` |
//!
//! Reading requires one image row, a recognized runtime mode and an existing
//! Model or Feature for every ontology link.

use std::collections::BTreeMap;

use crate::collections::dataframe::pl::DataType;
use crate::collections::dataset::core::frame::{
    ConceptDriver, ConceptFrames, FrameError, FrameSchema,
};
use crate::collections::dataset::core::table::{Rows, Table};
use crate::collections::dataset::lab::compile::{
    OntologyDataFrameImage, OntologyDataFrameImageTables, OntologyImageConstraintRow,
    OntologyImageFeatureRow, OntologyImageModelRow, OntologyImageProvenanceRow,
    OntologyImageQueryRow, OntologyRuntimeMode,
};

use crate::collections::dataset::feature::featstruct::{format_featstruct, FeatStruct};
use crate::collections::dataset::feature::mediator::MediatorProvenance;
use crate::collections::dataset::plan::{
    execute_essence, ExecutedFeature, Execution, ExecutionAction, Modality, ModelEssence,
};

/// Options controlling image realization.
#[derive(Debug, Clone)]
pub struct ImageOptions {
    /// Logical engine name recorded on the image and provenance rows.
    pub engine: String,
    /// Substrate label recorded on provenance rows.
    pub substrate: String,
    /// Source identifier recorded on provenance rows.
    pub source: String,
    /// Runtime mode tag stamped on provenance rows.
    pub runtime_mode: OntologyRuntimeMode,
    /// Optional fixed timestamp for provenance rows. Useful for deterministic
    /// tests; production callers typically leave this `None` and patch it in
    /// at the boundary.
    pub generated_at_unix_ms: Option<u64>,
}

impl Default for ImageOptions {
    fn default() -> Self {
        Self {
            engine: "polars".to_string(),
            substrate: "dataframe/dataset".to_string(),
            source: "gdsl/sdsl".to_string(),
            runtime_mode: OntologyRuntimeMode::TranscendentalLogic,
            generated_at_unix_ms: None,
        }
    }
}

/// Build the Image from a prepared Model and its execution report.
/// Each proposed Feature contributes its action and provenance in declaration
/// order. Constraints record the accumulated essence, contradictions and
/// refusal grounds. Mediators can contribute additional provenance.
pub fn realize_image(
    essence: &ModelEssence,
    execution: &Execution,
    opts: &ImageOptions,
) -> OntologyDataFrameImage {
    let model_id = essence.spec.id.0.clone();
    let ontology_ids = vec![model_id.clone()];

    let models = vec![OntologyImageModelRow {
        model_id: model_id.clone(),
        label: model_id.clone(),
        kind: model_kind_label(&essence.spec.kind),
        ontology_ids: ontology_ids.clone(),
    }];

    let features = execution
        .features
        .iter()
        .enumerate()
        .map(|(idx, ef)| feature_row(idx, ef, &model_id, &ontology_ids))
        .collect::<Vec<_>>();

    let mut constraints = Vec::new();
    if let Some(acc) = &essence.accumulated {
        constraints.push(constraint_row(&model_id, "essence", "featstruct", acc));
    }
    for (idx, ef) in execution
        .features
        .iter()
        .enumerate()
        .filter(|(_, ef)| ef.action == ExecutionAction::SkippedImpossible)
    {
        if let Some(mark) = &ef.featstruct {
            constraints.push(constraint_row(
                &model_id,
                &format!("contradiction-{idx}"),
                "featstruct-contradiction",
                mark,
            ));
        }
    }

    for (idx, ef) in execution.features.iter().enumerate() {
        if let Some(ground) = &ef.ground {
            constraints.push(OntologyImageConstraintRow {
                ontology_id: model_id.clone(),
                constraint_id: format!("constraint:{model_id}:unrealizable-{idx}"),
                language: match ef.action {
                    ExecutionAction::SkippedInappropriate => "appropriateness",
                    ExecutionAction::SkippedDependency => "dependency",
                    ExecutionAction::SkippedIllTyped => "dependency-type",
                    _ => "realizability",
                }
                .to_string(),
                text: ground.clone(),
            });
        }
    }

    let mut provenance = execution
        .features
        .iter()
        .map(|ef| provenance_row(&model_id, ef, opts))
        .collect::<Vec<_>>();
    if let Some(model_provenance) = &essence.model_provenance {
        provenance.push(mediator_provenance_row(model_provenance, opts));
    }
    provenance.extend(
        execution
            .features
            .iter()
            .filter_map(|ef| ef.provenance.as_ref())
            .map(|feature_provenance| mediator_provenance_row(feature_provenance, opts)),
    );

    OntologyDataFrameImage {
        image_id: format!("ontology-image:{}", model_id),
        engine: opts.engine.clone(),
        tables: OntologyDataFrameImageTables {
            models,
            features,
            constraints,
            queries: Vec::new(),
            provenance,
        },
    }
}

/// Execute the prepared Features and return both the Image and the lazy computation.
pub fn realize_from_essence(
    essence: &ModelEssence,
    lf: crate::collections::dataframe::GDSLazyFrame,
    opts: &ImageOptions,
) -> (OntologyDataFrameImage, Execution) {
    let exec = execute_essence(essence, lf);
    let image = realize_image(essence, &exec, opts);
    (image, exec)
}

// -----------------------------------------------------------------------------
// Internal row builders
// -----------------------------------------------------------------------------

fn model_kind_label(kind: &crate::collections::dataset::model::ModelKind) -> String {
    use crate::collections::dataset::model::ModelKind;
    match kind {
        ModelKind::Tagger => "tagger".to_string(),
        ModelKind::Parser => "parser".to_string(),
        ModelKind::Segmenter => "segmenter".to_string(),
        ModelKind::LanguageModel => "language-model".to_string(),
        ModelKind::Semantic => "semantic".to_string(),
        ModelKind::FeatureModel => "feature-model".to_string(),
        ModelKind::Composite => "composite".to_string(),
        ModelKind::Custom(name) => format!("custom:{name}"),
    }
}

fn feature_row(
    index: usize,
    ef: &ExecutedFeature,
    model_id: &str,
    ontology_ids: &[String],
) -> OntologyImageFeatureRow {
    let label = ef
        .name
        .clone()
        .unwrap_or_else(|| format!("feature-{index}"));
    let kind = ef.action.as_str();
    OntologyImageFeatureRow {
        feature_id: format!("feature:{model_id}:{index}:{}", sanitize(&label)),
        model_id: Some(model_id.to_string()),
        label,
        kind: kind.to_string(),
        ontology_ids: ontology_ids.to_vec(),
    }
}

fn constraint_row(
    model_id: &str,
    suffix: &str,
    language: &str,
    fs: &FeatStruct,
) -> OntologyImageConstraintRow {
    OntologyImageConstraintRow {
        ontology_id: model_id.to_string(),
        constraint_id: format!("constraint:{model_id}:{suffix}"),
        language: language.to_string(),
        text: format_featstruct(fs),
    }
}

fn provenance_row(
    model_id: &str,
    ef: &ExecutedFeature,
    opts: &ImageOptions,
) -> OntologyImageProvenanceRow {
    let modality_tag = match ef.modality {
        Modality::Necessary => "necessary",
        Modality::Contingent => "contingent",
        Modality::Possible => "possible",
        Modality::Impossible => "impossible",
        Modality::Unknown => "unknown",
    };
    let action_tag = ef.action.as_str();
    let feature_tag = ef.name.as_deref().unwrap_or("<anon>");
    OntologyImageProvenanceRow {
        source: opts.source.clone(),
        specification_id: format!(
            "{model_id}::{feature_tag}::{modality_tag}::{action_tag}::{note}{ground}",
            note = sanitize(&ef.derivation.note),
            ground = ef
                .ground
                .as_deref()
                .map(|ground| format!("::ground::{}", sanitize(ground)))
                .unwrap_or_default(),
        ),
        runtime_mode: opts.runtime_mode,
        substrate: opts.substrate.clone(),
        generated_at_unix_ms: opts.generated_at_unix_ms.unwrap_or(0),
    }
}

fn mediator_provenance_row(
    provenance: &MediatorProvenance,
    opts: &ImageOptions,
) -> OntologyImageProvenanceRow {
    let mediator_id = provenance.mediator_id();
    let binding = provenance
        .binding_id()
        .map(|id| sanitize(id.as_str()))
        .unwrap_or_else(|| "unbound".to_string());
    let artifact = provenance
        .artifact_kind()
        .map(|kind| kind.as_str().to_string())
        .unwrap_or_else(|| "unspecified".to_string());
    OntologyImageProvenanceRow {
        source: provenance.source().to_string(),
        specification_id: format!(
            "mediator::{kind}::{id}::binding::{binding}::artifact::{artifact}::layer::{layer}::version::{version}::derivation::{derivation}",
            kind = mediator_id.kind().as_str(),
            id = sanitize(mediator_id.value()),
            layer = sanitize(provenance.layer()),
            version = sanitize(provenance.version()),
            derivation = sanitize(provenance.derivation()),
        ),
        runtime_mode: opts.runtime_mode,
        substrate: opts.substrate.clone(),
        generated_at_unix_ms: opts.generated_at_unix_ms.unwrap_or(0),
    }
}

fn sanitize(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.') {
            out.push(ch.to_ascii_lowercase());
        } else {
            out.push('_');
        }
    }
    if out.is_empty() {
        "unnamed".to_string()
    } else {
        out
    }
}

const IMAGE: &str = "image";
const IMAGE_MODELS: &str = "models";
const IMAGE_MODEL_ONTOLOGIES: &str = "model_ontologies";
const IMAGE_FEATURES: &str = "features";
const IMAGE_FEATURE_ONTOLOGIES: &str = "feature_ontologies";
const IMAGE_CONSTRAINTS: &str = "constraints";
const IMAGE_QUERIES: &str = "queries";
const IMAGE_PROVENANCE: &str = "provenance";

const RUNTIME_MODE: &str = "transcendental-logic";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageFrames(pub OntologyDataFrameImage);

impl ConceptDriver for ImageFrames {
    const COMPONENT: &'static str = "image";

    fn schemas() -> Vec<FrameSchema> {
        let text = || DataType::String;
        let rows = |name: &str, columns: [&str; 4]| {
            FrameSchema::closed(name, columns.map(|column| (column, text())))
        };
        vec![
            FrameSchema::closed(IMAGE, [("image_id", text()), ("engine", text())]),
            FrameSchema::closed(
                IMAGE_MODELS,
                [("model_id", text()), ("label", text()), ("kind", text())],
            ),
            FrameSchema::closed(
                IMAGE_MODEL_ONTOLOGIES,
                [("model_id", text()), ("ontology_id", text())],
            ),
            rows(IMAGE_FEATURES, ["feature_id", "model_id", "label", "kind"]),
            FrameSchema::closed(
                IMAGE_FEATURE_ONTOLOGIES,
                [("feature_id", text()), ("ontology_id", text())],
            ),
            rows(
                IMAGE_CONSTRAINTS,
                ["ontology_id", "constraint_id", "language", "text"],
            ),
            rows(
                IMAGE_QUERIES,
                ["ontology_id", "query_id", "language", "text"],
            ),
            FrameSchema::closed(
                IMAGE_PROVENANCE,
                [
                    ("source", text()),
                    ("specification_id", text()),
                    ("runtime_mode", text()),
                    ("substrate", text()),
                    ("generated_at_unix_ms", DataType::UInt64),
                ],
            ),
        ]
    }

    fn to_frames(&self) -> Result<ConceptFrames, FrameError> {
        let c = Self::COMPONENT;
        let image = &self.0;
        let t = &image.tables;
        let (model_owner, model_id) =
            ontology_pairs(t.models.iter().map(|r| (&r.model_id, &r.ontology_ids)));
        let (feature_owner, feature_id) =
            ontology_pairs(t.features.iter().map(|r| (&r.feature_id, &r.ontology_ids)));
        Ok(ConceptFrames::new()
            .with(
                IMAGE,
                Table::new(c)
                    .text("image_id", [image.image_id.clone()])
                    .text("engine", [image.engine.clone()])
                    .build()?,
            )
            .with(
                IMAGE_MODELS,
                Table::new(c)
                    .text("model_id", t.models.iter().map(|r| r.model_id.clone()))
                    .text("label", t.models.iter().map(|r| r.label.clone()))
                    .text("kind", t.models.iter().map(|r| r.kind.clone()))
                    .build()?,
            )
            .with(
                IMAGE_MODEL_ONTOLOGIES,
                Table::new(c)
                    .text("model_id", model_owner)
                    .text("ontology_id", model_id)
                    .build()?,
            )
            .with(
                IMAGE_FEATURES,
                Table::new(c)
                    .text(
                        "feature_id",
                        t.features.iter().map(|r| r.feature_id.clone()),
                    )
                    .opt_text(
                        "model_id",
                        t.features.iter().map(|r| r.model_id.clone()).collect(),
                    )
                    .text("label", t.features.iter().map(|r| r.label.clone()))
                    .text("kind", t.features.iter().map(|r| r.kind.clone()))
                    .build()?,
            )
            .with(
                IMAGE_FEATURE_ONTOLOGIES,
                Table::new(c)
                    .text("feature_id", feature_owner)
                    .text("ontology_id", feature_id)
                    .build()?,
            )
            .with(
                IMAGE_CONSTRAINTS,
                Table::new(c)
                    .text(
                        "ontology_id",
                        t.constraints.iter().map(|r| r.ontology_id.clone()),
                    )
                    .text(
                        "constraint_id",
                        t.constraints.iter().map(|r| r.constraint_id.clone()),
                    )
                    .text("language", t.constraints.iter().map(|r| r.language.clone()))
                    .text("text", t.constraints.iter().map(|r| r.text.clone()))
                    .build()?,
            )
            .with(
                IMAGE_QUERIES,
                Table::new(c)
                    .text(
                        "ontology_id",
                        t.queries.iter().map(|r| r.ontology_id.clone()),
                    )
                    .text("query_id", t.queries.iter().map(|r| r.query_id.clone()))
                    .text("language", t.queries.iter().map(|r| r.language.clone()))
                    .text("text", t.queries.iter().map(|r| r.text.clone()))
                    .build()?,
            )
            .with(
                IMAGE_PROVENANCE,
                Table::new(c)
                    .text("source", t.provenance.iter().map(|r| r.source.clone()))
                    .text(
                        "specification_id",
                        t.provenance.iter().map(|r| r.specification_id.clone()),
                    )
                    .text("runtime_mode", t.provenance.iter().map(|_| RUNTIME_MODE))
                    .text(
                        "substrate",
                        t.provenance.iter().map(|r| r.substrate.clone()),
                    )
                    .u64(
                        "generated_at_unix_ms",
                        t.provenance
                            .iter()
                            .map(|r| r.generated_at_unix_ms)
                            .collect(),
                    )
                    .build()?,
            ))
    }

    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError> {
        Self::check(frames)?;
        let c = Self::COMPONENT;

        let head = frames.rows(c, IMAGE)?;
        head.one()?;
        let (image_id, engine) = (
            head.text("image_id")?.remove(0),
            head.text("engine")?.remove(0),
        );

        let mut model_ids = ontology_groups(frames.rows(c, IMAGE_MODEL_ONTOLOGIES)?, "model_id")?;
        let mut feature_ids =
            ontology_groups(frames.rows(c, IMAGE_FEATURE_ONTOLOGIES)?, "feature_id")?;

        let rows = frames.rows(c, IMAGE_MODELS)?;
        let models: Vec<OntologyImageModelRow> = rows
            .text("model_id")?
            .into_iter()
            .zip(rows.text("label")?)
            .zip(rows.text("kind")?)
            .map(|((model_id, label), kind)| OntologyImageModelRow {
                ontology_ids: model_ids.remove(&model_id).unwrap_or_default(),
                model_id,
                label,
                kind,
            })
            .collect();
        if let Some(stray) = model_ids.keys().next() {
            return Err(FrameError::refused(c, format!("`{IMAGE_MODEL_ONTOLOGIES}` has ids for `{stray}`, which is not a Model of the image")));
        }

        let rows = frames.rows(c, IMAGE_FEATURES)?;
        let features: Vec<OntologyImageFeatureRow> = rows
            .text("feature_id")?
            .into_iter()
            .zip(rows.opt_text("model_id")?)
            .zip(rows.text("label")?)
            .zip(rows.text("kind")?)
            .map(
                |(((feature_id, model_id), label), kind)| OntologyImageFeatureRow {
                    ontology_ids: feature_ids.remove(&feature_id).unwrap_or_default(),
                    feature_id,
                    model_id,
                    label,
                    kind,
                },
            )
            .collect();
        if let Some(stray) = feature_ids.keys().next() {
            return Err(FrameError::refused(c, format!("`{IMAGE_FEATURE_ONTOLOGIES}` has ids for `{stray}`, which is not a Feature of the image")));
        }

        let rows = frames.rows(c, IMAGE_CONSTRAINTS)?;
        let constraints = rows
            .text("ontology_id")?
            .into_iter()
            .zip(rows.text("constraint_id")?)
            .zip(rows.text("language")?)
            .zip(rows.text("text")?)
            .map(
                |(((ontology_id, constraint_id), language), text)| OntologyImageConstraintRow {
                    ontology_id,
                    constraint_id,
                    language,
                    text,
                },
            )
            .collect();
        let rows = frames.rows(c, IMAGE_QUERIES)?;
        let queries = rows
            .text("ontology_id")?
            .into_iter()
            .zip(rows.text("query_id")?)
            .zip(rows.text("language")?)
            .zip(rows.text("text")?)
            .map(
                |(((ontology_id, query_id), language), text)| OntologyImageQueryRow {
                    ontology_id,
                    query_id,
                    language,
                    text,
                },
            )
            .collect();

        let rows = frames.rows(c, IMAGE_PROVENANCE)?;
        let mut provenance = Vec::new();
        for (((source, specification_id), mode), (substrate, stamp)) in rows
            .text("source")?
            .into_iter()
            .zip(rows.text("specification_id")?)
            .zip(rows.text("runtime_mode")?)
            .zip(
                rows.text("substrate")?
                    .into_iter()
                    .zip(rows.u64("generated_at_unix_ms")?),
            )
        {
            if mode != RUNTIME_MODE {
                return Err(FrameError::refused(
                    c,
                    format!("`{mode}` is not a runtime mode"),
                ));
            }
            provenance.push(OntologyImageProvenanceRow {
                source,
                specification_id,
                runtime_mode: OntologyRuntimeMode::TranscendentalLogic,
                substrate,
                generated_at_unix_ms: stamp,
            });
        }
        Ok(Self(OntologyDataFrameImage {
            image_id,
            engine,
            tables: OntologyDataFrameImageTables {
                models,
                features,
                constraints,
                queries,
                provenance,
            },
        }))
    }
}

/// `(owner, ontology id)` pairs, one per id, for owners that carry a list.
fn ontology_pairs<'a>(
    owners: impl Iterator<Item = (&'a String, &'a Vec<String>)>,
) -> (Vec<String>, Vec<String>) {
    let (mut who, mut id) = (vec![], vec![]);
    for (owner, ids) in owners {
        for one in ids {
            who.push(owner.clone());
            id.push(one.clone());
        }
    }
    (who, id)
}

/// The ontology ids a frame lists, grouped by their owner.
fn ontology_groups(
    rows: Rows<'_>,
    owner: &str,
) -> Result<BTreeMap<String, Vec<String>>, FrameError> {
    let mut grouped: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (who, id) in rows.text_pairs(owner, "ontology_id")? {
        grouped.entry(who).or_default().push(id);
    }
    Ok(grouped)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataset::feature::featstruct::{FeatDict, FeatStruct, FeatValue};
    use crate::collections::dataset::feature::mediator::{
        ArtifactKind, MediatorId, MediatorProvenance,
    };
    use crate::collections::dataset::feature::Feature;
    use crate::collections::dataset::model::{ModelId, ModelKind, ModelSpec, ModelView};
    use crate::collections::dataset::plan::prep::{
        prepare_model, prepare_model_with_provenance, JudgmentInput,
    };
    use crate::tbl;

    fn spec() -> ModelSpec {
        ModelSpec {
            id: ModelId("m".to_string()),
            kind: ModelKind::FeatureModel,
            input: ModelView::Tokens,
            output: ModelView::Features,
            description: None,
        }
    }

    fn feature(name: &str) -> Feature {
        Feature::empty().named(name)
    }

    fn dict(pairs: &[(&str, FeatValue)]) -> FeatStruct {
        let mut d = FeatDict::new();
        for (k, v) in pairs {
            d.insert((*k).to_string(), v.clone());
        }
        FeatStruct::Dict(d)
    }

    fn opts() -> ImageOptions {
        ImageOptions {
            generated_at_unix_ms: Some(1234),
            ..Default::default()
        }
    }

    fn feature_provenance(id: &str) -> MediatorProvenance {
        MediatorProvenance::new(MediatorId::feature(id), "feature", "test", "v1", "unit")
            .with_artifact_kind(ArtifactKind::Language)
    }

    fn model_provenance(id: &str) -> MediatorProvenance {
        MediatorProvenance::new(MediatorId::model(id), "model", "test", "v1", "unit")
    }

    #[test]
    fn image_has_one_model_row_keyed_to_essence_id() {
        let essence = prepare_model(spec(), None, vec![]).unwrap();
        let lf = tbl!((a: i64 => [1])).unwrap().lazy().into();
        let exec = execute_essence(&essence, lf);
        let image = realize_image(&essence, &exec, &opts());
        assert_eq!(image.tables.models.len(), 1);
        assert_eq!(image.tables.models[0].model_id, "m");
        assert_eq!(image.tables.models[0].kind, "feature-model");
        assert_eq!(image.image_id, "ontology-image:m");
    }

    #[test]
    fn feature_row_kind_encodes_execution_action() {
        let seed = dict(&[("pos", FeatValue::text("noun"))]);
        let bad = dict(&[("pos", FeatValue::text("verb"))]);
        let ok = dict(&[("num", FeatValue::text("sg"))]);

        let essence = prepare_model(
            spec(),
            Some(seed),
            vec![
                JudgmentInput::required(feature("a"), bad),
                JudgmentInput::optional(feature("b"), ok),
                JudgmentInput::contingent(feature("c")),
            ],
        )
        .unwrap();
        let lf = tbl!((a: i64 => [1])).unwrap().lazy().into();
        let exec = execute_essence(&essence, lf);
        let image = realize_image(&essence, &exec, &opts());

        // Feature rows: one per ExecutedFeature, deterministic order.
        assert_eq!(image.tables.features.len(), 3);
        assert_eq!(image.tables.features[0].kind, "skipped-impossible");
        assert_eq!(image.tables.features[1].kind, "applied-contingent");
        assert_eq!(image.tables.features[2].kind, "applied-contingent");

        // All feature rows are tied to the model.
        for row in &image.tables.features {
            assert_eq!(row.model_id.as_deref(), Some("m"));
            assert_eq!(row.ontology_ids, vec!["m".to_string()]);
        }

        // Provenance: one row per executed feature.
        assert_eq!(image.tables.provenance.len(), 3);
        assert!(image.tables.provenance[0]
            .specification_id
            .contains("impossible"));
        assert!(image.tables.provenance[1]
            .specification_id
            .contains("contingent"));
    }

    #[test]
    fn constraint_rows_carry_essence_and_contradictions() {
        let seed = dict(&[("pos", FeatValue::text("noun"))]);
        let bad = dict(&[("pos", FeatValue::text("verb"))]);

        let essence = prepare_model(
            spec(),
            Some(seed),
            vec![JudgmentInput::required(feature("clash"), bad)],
        )
        .unwrap();
        let lf = tbl!((a: i64 => [1])).unwrap().lazy().into();
        let exec = execute_essence(&essence, lf);
        let image = realize_image(&essence, &exec, &opts());

        // One row for accumulated essence + one for the contradiction.
        assert_eq!(image.tables.constraints.len(), 2);
        assert_eq!(
            image.tables.constraints[0].constraint_id,
            "constraint:m:essence"
        );
        assert_eq!(image.tables.constraints[0].language, "featstruct");
        assert_eq!(
            image.tables.constraints[1].constraint_id,
            "constraint:m:contradiction-0"
        );
        assert_eq!(
            image.tables.constraints[1].language,
            "featstruct-contradiction"
        );
    }

    #[test]
    fn empty_essence_produces_minimal_image() {
        let essence = prepare_model(spec(), None, vec![]).unwrap();
        let lf = tbl!((a: i64 => [1])).unwrap().lazy().into();
        let exec = execute_essence(&essence, lf);
        let image = realize_image(&essence, &exec, &opts());

        assert_eq!(image.tables.models.len(), 1);
        assert!(image.tables.features.is_empty());
        assert!(image.tables.constraints.is_empty());
        assert!(image.tables.provenance.is_empty());
        assert_eq!(image.engine, "polars");
    }

    #[test]
    fn realize_from_essence_threads_through() {
        let m = dict(&[("pos", FeatValue::text("noun"))]);
        let essence =
            prepare_model(spec(), None, vec![JudgmentInput::required(feature("a"), m)]).unwrap();
        let lf = tbl!((a: i64 => [1])).unwrap().lazy().into();
        let (image, exec) = realize_from_essence(&essence, lf, &opts());
        assert_eq!(image.tables.features.len(), 1);
        assert_eq!(image.tables.features[0].kind, "applied-required");
        assert_eq!(exec.applied().count(), 1);
    }

    #[test]
    fn realize_image_includes_mediator_provenance_rows() {
        let model_provenance = model_provenance("model:m");
        let feature_provenance = feature_provenance("feature:a");
        let essence = prepare_model_with_provenance(
            spec(),
            None,
            vec![JudgmentInput::contingent(feature("a")).with_provenance(feature_provenance)],
            model_provenance,
        )
        .unwrap();
        let lf = tbl!((a: i64 => [1])).unwrap().lazy().into();
        let exec = execute_essence(&essence, lf);
        let image = realize_image(&essence, &exec, &opts());

        assert_eq!(image.tables.provenance.len(), 3);
        assert!(image
            .tables
            .provenance
            .iter()
            .any(|row| row.specification_id.starts_with("mediator::model::model_m")));
        assert!(image.tables.provenance.iter().any(|row| row
            .specification_id
            .starts_with("mediator::feature::feature_a")));
    }

    #[test]
    fn refused_features_appear_as_realizability_constraints_with_their_ground() {
        use crate::collections::dataframe::{col, lit};

        let essence = prepare_model(
            spec(),
            None,
            vec![
                JudgmentInput::contingent(Feature::additive("double", col("a") * lit(2_i64))),
                JudgmentInput::contingent(Feature::additive("ghost", col("nope") * lit(2_i64))),
            ],
        )
        .unwrap();
        let lf = tbl!((a: i64 => [1, 2])).unwrap().lazy().into();
        let exec = execute_essence(&essence, lf);

        let image = realize_image(&essence, &exec, &opts());

        let kinds: Vec<&str> = image
            .tables
            .features
            .iter()
            .map(|f| f.kind.as_str())
            .collect();
        assert_eq!(kinds, ["applied-contingent", "skipped-unrealizable"]);
        let row = image
            .tables
            .constraints
            .iter()
            .find(|row| row.language == "realizability")
            .expect("a realizability row");
        assert!(row.text.contains("nope"), "{}", row.text);
        assert!(image
            .tables
            .provenance
            .iter()
            .any(|row| row.specification_id.contains("::ground::")));
    }
}

#[cfg(test)]
mod image_tests {
    use super::*;
    use crate::collections::dataset::core::frame::testing::{refusal, round_trip};

    fn image() -> ImageFrames {
        ImageFrames(OntologyDataFrameImage {
            image_id: "image:curation".to_string(),
            engine: "gds".to_string(),
            tables: OntologyDataFrameImageTables {
                models: vec![OntologyImageModelRow {
                    model_id: "model:curation".to_string(),
                    label: "curation".to_string(),
                    kind: "feature-model".to_string(),
                    ontology_ids: vec!["o1".to_string(), "o2".to_string()],
                }],
                features: vec![
                    OntologyImageFeatureRow {
                        feature_id: "f:chars".to_string(),
                        model_id: Some("model:curation".to_string()),
                        label: "chars".to_string(),
                        kind: "additive".to_string(),
                        ontology_ids: vec![],
                    },
                    OntologyImageFeatureRow {
                        feature_id: "f:long".to_string(),
                        model_id: None,
                        label: "long".to_string(),
                        kind: "additive".to_string(),
                        ontology_ids: vec!["o2".to_string()],
                    },
                ],
                constraints: vec![OntologyImageConstraintRow {
                    ontology_id: "o1".to_string(),
                    constraint_id: "c1".to_string(),
                    language: "featstruct".to_string(),
                    text: "[num='sg']".to_string(),
                }],
                queries: vec![],
                provenance: vec![OntologyImageProvenanceRow {
                    source: "stage 0".to_string(),
                    specification_id: "spec".to_string(),
                    runtime_mode: OntologyRuntimeMode::TranscendentalLogic,
                    substrate: "polars".to_string(),
                    generated_at_unix_ms: 1_700_000_000_000,
                }],
            },
        })
    }

    #[test]
    fn an_image_round_trips_through_eight_frames_and_refuses_what_is_not_an_image() {
        let before = image();
        assert_eq!(before.frames().expect("frames").names().count(), 8);
        assert_eq!(round_trip(&before), before);

        // Ontology ids for a Model that is not in the image.
        let frames = before.frames().unwrap();
        let ghost = frames
            .get("model_ontologies")
            .unwrap()
            .with_columns(&[crate::collections::dataframe::lit("model:ghost").alias("model_id")])
            .unwrap();
        assert!(
            refusal::<ImageFrames>(&frames.replacing("model_ontologies", ghost))
                .contains("model:ghost")
        );
        // A runtime mode that is not one.
        let mode = frames
            .get("provenance")
            .unwrap()
            .with_columns(&[crate::collections::dataframe::lit("oracle").alias("runtime_mode")])
            .unwrap();
        assert!(
            refusal::<ImageFrames>(&frames.replacing("provenance", mode))
                .contains("`oracle` is not a runtime mode")
        );
    }
}
