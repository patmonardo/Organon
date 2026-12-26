//! The image a stage realized (Box 3): the ontology image tables of its Model and Features, as frames.
//!
//! | frame | what it is |
//! |---|---|
//! | `image` | one row: `image_id`, `engine` |
//! | `models`, `model_ontologies` | the Model rows, and the ontology ids each carries (one row per id) |
//! | `features`, `feature_ontologies` | the Feature rows (`model_id` null for none), and their ontology ids |
//! | `constraints`, `queries` | `ontology_id`, `constraint_id` or `query_id`, `language`, `text` |
//! | `provenance` | `source`, `specification_id`, `runtime_mode`, `substrate`, `generated_at_unix_ms` |
//!
//! Reading back is checking: a runtime mode that is not one, ontology ids for a Model or Feature that is not there, and an `image` that is not
//! one row are refused with a ground.

use std::collections::BTreeMap;

use crate::collections::dataframe::pl::DataType;
use crate::collections::dataset::core::frame::{ConceptDriver, ConceptFrames, FrameError, FrameSchema};
use crate::collections::dataset::core::table::{Rows, Table};
use crate::collections::dataset::lab::compile::{
    OntologyDataFrameImage, OntologyDataFrameImageTables, OntologyImageConstraintRow,
    OntologyImageFeatureRow, OntologyImageModelRow, OntologyImageProvenanceRow,
    OntologyImageQueryRow, OntologyRuntimeMode,
};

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
            FrameSchema::closed(IMAGE_MODEL_ONTOLOGIES, [("model_id", text()), ("ontology_id", text())]),
            rows(IMAGE_FEATURES, ["feature_id", "model_id", "label", "kind"]),
            FrameSchema::closed(IMAGE_FEATURE_ONTOLOGIES, [("feature_id", text()), ("ontology_id", text())]),
            rows(IMAGE_CONSTRAINTS, ["ontology_id", "constraint_id", "language", "text"]),
            rows(IMAGE_QUERIES, ["ontology_id", "query_id", "language", "text"]),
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
        let (model_owner, model_id) = ontology_pairs(t.models.iter().map(|r| (&r.model_id, &r.ontology_ids)));
        let (feature_owner, feature_id) = ontology_pairs(t.features.iter().map(|r| (&r.feature_id, &r.ontology_ids)));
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
                Table::new(c).text("model_id", model_owner).text("ontology_id", model_id).build()?,
            )
            .with(
                IMAGE_FEATURES,
                Table::new(c)
                    .text("feature_id", t.features.iter().map(|r| r.feature_id.clone()))
                    .opt_text("model_id", t.features.iter().map(|r| r.model_id.clone()).collect())
                    .text("label", t.features.iter().map(|r| r.label.clone()))
                    .text("kind", t.features.iter().map(|r| r.kind.clone()))
                    .build()?,
            )
            .with(
                IMAGE_FEATURE_ONTOLOGIES,
                Table::new(c).text("feature_id", feature_owner).text("ontology_id", feature_id).build()?,
            )
            .with(
                IMAGE_CONSTRAINTS,
                Table::new(c)
                    .text("ontology_id", t.constraints.iter().map(|r| r.ontology_id.clone()))
                    .text("constraint_id", t.constraints.iter().map(|r| r.constraint_id.clone()))
                    .text("language", t.constraints.iter().map(|r| r.language.clone()))
                    .text("text", t.constraints.iter().map(|r| r.text.clone()))
                    .build()?,
            )
            .with(
                IMAGE_QUERIES,
                Table::new(c)
                    .text("ontology_id", t.queries.iter().map(|r| r.ontology_id.clone()))
                    .text("query_id", t.queries.iter().map(|r| r.query_id.clone()))
                    .text("language", t.queries.iter().map(|r| r.language.clone()))
                    .text("text", t.queries.iter().map(|r| r.text.clone()))
                    .build()?,
            )
            .with(
                IMAGE_PROVENANCE,
                Table::new(c)
                    .text("source", t.provenance.iter().map(|r| r.source.clone()))
                    .text("specification_id", t.provenance.iter().map(|r| r.specification_id.clone()))
                    .text("runtime_mode", t.provenance.iter().map(|_| RUNTIME_MODE))
                    .text("substrate", t.provenance.iter().map(|r| r.substrate.clone()))
                    .u64("generated_at_unix_ms", t.provenance.iter().map(|r| r.generated_at_unix_ms).collect())
                    .build()?,
            ))
    }

    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError> {
        Self::check(frames)?;
        let c = Self::COMPONENT;

        let head = frames.rows(c, IMAGE)?;
        head.one()?;
        let (image_id, engine) = (head.text("image_id")?.remove(0), head.text("engine")?.remove(0));

        let mut model_ids = ontology_groups(frames.rows(c, IMAGE_MODEL_ONTOLOGIES)?, "model_id")?;
        let mut feature_ids = ontology_groups(frames.rows(c, IMAGE_FEATURE_ONTOLOGIES)?, "feature_id")?;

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
            .map(|(((feature_id, model_id), label), kind)| OntologyImageFeatureRow {
                ontology_ids: feature_ids.remove(&feature_id).unwrap_or_default(),
                feature_id,
                model_id,
                label,
                kind,
            })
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
            .map(|(((ontology_id, constraint_id), language), text)| OntologyImageConstraintRow {
                ontology_id,
                constraint_id,
                language,
                text,
            })
            .collect();
        let rows = frames.rows(c, IMAGE_QUERIES)?;
        let queries = rows
            .text("ontology_id")?
            .into_iter()
            .zip(rows.text("query_id")?)
            .zip(rows.text("language")?)
            .zip(rows.text("text")?)
            .map(|(((ontology_id, query_id), language), text)| OntologyImageQueryRow {
                ontology_id,
                query_id,
                language,
                text,
            })
            .collect();

        let rows = frames.rows(c, IMAGE_PROVENANCE)?;
        let mut provenance = Vec::new();
        for (((source, specification_id), mode), (substrate, stamp)) in rows
            .text("source")?
            .into_iter()
            .zip(rows.text("specification_id")?)
            .zip(rows.text("runtime_mode")?)
            .zip(rows.text("substrate")?.into_iter().zip(rows.u64("generated_at_unix_ms")?))
        {
            if mode != RUNTIME_MODE {
                return Err(FrameError::refused(c, format!("`{mode}` is not a runtime mode")));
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
fn ontology_pairs<'a>(owners: impl Iterator<Item = (&'a String, &'a Vec<String>)>) -> (Vec<String>, Vec<String>) {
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
fn ontology_groups(rows: Rows<'_>, owner: &str) -> Result<BTreeMap<String, Vec<String>>, FrameError> {
    let mut grouped: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (who, id) in rows.text_pairs(owner, "ontology_id")? {
        grouped.entry(who).or_default().push(id);
    }
    Ok(grouped)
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
        let ghost = frames.get("model_ontologies").unwrap().with_columns(&[crate::collections::dataframe::lit("model:ghost").alias("model_id")]).unwrap();
        assert!(refusal::<ImageFrames>(&frames.replacing("model_ontologies", ghost)).contains("model:ghost"));
        // A runtime mode that is not one.
        let mode = frames.get("provenance").unwrap().with_columns(&[crate::collections::dataframe::lit("oracle").alias("runtime_mode")]).unwrap();
        assert!(refusal::<ImageFrames>(&frames.replacing("provenance", mode)).contains("`oracle` is not a runtime mode"));
    }
}
