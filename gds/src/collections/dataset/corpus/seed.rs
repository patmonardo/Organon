//! A Seed determines which subjects enter the initial Corpus. The Mediator
//! selects one sort for the first layer. Neither step annotates a document.

use super::{Corpus, CorpusError, LayerError, DOCUMENT_COL_FILEID};
use crate::collections::dataframe::col_exact;
use crate::collections::dataset::core::artifact::DatasetArtifactKind;
use crate::collections::dataset::core::frame::Grounded;
use crate::collections::dataset::core::table::Rows;
use crate::collections::dataset::feature::SeedMediator;
use crate::collections::dataset::model::{Meaning, RowRefusal};
use crate::collections::dataset::Dataset;

#[derive(Debug, thiserror::Error)]
pub enum CorpusSeedError {
    #[error("a seeded Corpus needs a Model key for document identity")]
    MissingKey,
    #[error("the Model must declare a text-valued attribute for `{0}`")]
    NotText(String),
    #[error(
        "cannot use `{attribute}` as `{column}` because the Model already declares `{column}`"
    )]
    ColumnConflict {
        attribute: String,
        column: &'static str,
    },
    #[error(transparent)]
    Material(#[from] RowRefusal),
    #[error(transparent)]
    Layer(#[from] LayerError),
    #[error(transparent)]
    Corpus(#[from] CorpusError),
}

/// Project the supporting Model rows into the Corpus document and text tables.
pub(super) fn documents(
    mediator: &SeedMediator<'_>,
    text: &str,
) -> Result<Corpus, CorpusSeedError> {
    let judgment = mediator.judgment();
    let principle = judgment.scope();
    let key = judgment.ground().key().ok_or(CorpusSeedError::MissingKey)?;
    let attributes = principle.form().entries();
    for (attribute, column) in [(key, DOCUMENT_COL_FILEID), (text, "text")] {
        if !matches!(
            attributes.get(attribute),
            Some(Meaning::Atoms(_) | Meaning::Sort(_))
        ) {
            return Err(CorpusSeedError::NotText(attribute.to_owned()));
        }
        if attribute != column && attributes.contains_key(column) {
            return Err(CorpusSeedError::ColumnConflict {
                attribute: attribute.to_owned(),
                column,
            });
        }
    }

    let witnesses = judgment.witness_frame()?;
    let rows = Rows::of_base("model", "witnesses", &witnesses);
    let ids = rows.text(key).map_err(CorpusError::from)?;
    let texts = rows.text(text).map_err(CorpusError::from)?;
    let mut corpus = Corpus::from_keyed_texts(ids.into_iter().zip(texts))?;
    let table = witnesses
        .dataframe()
        .with_columns_exprs(&[
            col_exact(key).alias(DOCUMENT_COL_FILEID),
            col_exact(text).alias("text"),
        ])
        .map_err(CorpusError::from)?;
    *corpus.dataset_mut() = Dataset::new(table).with_artifact_kind(DatasetArtifactKind::Corpus);

    Ok(corpus)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataset::{
        core::{frame::ConceptDriver, taxonomy::Taxonomy},
        corpus::CorpusFrames,
        parse_featstruct, MeaningSchema, ModelSpec, ModelTable, Row, SeedForce, SeedVerdict,
    };

    fn form() -> MeaningSchema {
        MeaningSchema::new()
            .with_taxonomy(Taxonomy::from_edges([("Source".into(), "File".into())]).unwrap())
            .atoms("name", ["b", "a", "private", "unknown"])
            .atoms("body", ["same text"])
            .sort("kind", "File")
            .sort("observed", "File")
            .agree("kind", "observed")
            .flag("public")
    }

    fn row(name: &str) -> Row {
        Row::from([
            ("name".into(), name.into()),
            ("body".into(), "same text".into()),
            ("observed".into(), "Source".into()),
        ])
    }

    #[test]
    fn the_whole_seed_selects_documents_and_the_layer_starts_without_annotations() {
        let spec = ModelSpec::features("public-files");
        let form = form();
        let seed = parse_featstruct("[kind=File, +public]").unwrap();
        let mut table = ModelTable::define(form.clone(), Some("name")).unwrap();
        for (key, public) in [
            ("b", Some(true)),
            ("private", Some(false)),
            ("unknown", None),
            ("a", Some(true)),
        ] {
            let mut subject = row(key);
            if let Some(value) = public {
                subject.insert("public".into(), value.into());
            }
            table.insert(subject).unwrap();
        }
        let principle = spec.discriminator(&form, &seed, SeedForce::Focus).unwrap();
        let judgment = principle.viability(&table).unwrap();
        let mediator = SeedMediator::new(&judgment, "kind").unwrap();
        let initial = CorpusFrames::from_seed(&mediator, "body").unwrap();
        assert!(matches!(
            judgment.at(&"private".into()),
            Ok(SeedVerdict::OutsideFocus { .. })
        ));
        assert!(matches!(
            judgment.at(&"unknown".into()),
            Ok(SeedVerdict::Open { .. })
        ));

        // Reconstruction requires no access to the original Model.
        let frames = initial.frames().unwrap();
        let restored = CorpusFrames::from_frames(&frames).unwrap();
        let corpus = &restored.corpus;
        assert_eq!(corpus.spec().principle(), Some(mediator.principle()));
        assert_eq!(corpus.spec().subject, "public-files");
        assert_eq!(corpus.spec().scope, "focus [+public, kind=File]");
        assert_eq!(
            corpus.document_texts().unwrap(),
            [
                ("b".into(), "same text".into()),
                ("a".into(), "same text".into()),
            ]
        );
        assert_eq!(corpus.source_count(), 1);
        assert_eq!(corpus.annotation_count(), 0);
        let rows = Rows::of("corpus", "text", corpus.dataset().table());
        assert_eq!(rows.bool("public").unwrap(), [true, true]);
        assert_eq!(rows.text("observed").unwrap(), ["Source", "Source"]);
        assert_eq!(rows.opt_text("kind").unwrap(), [None, None]);
        assert_eq!(
            restored
                .rules()
                .unwrap()
                .layer("kind")
                .unwrap()
                .judge("Source"),
            Ok("Source")
        );
        assert!(restored
            .grounds()
            .unwrap()
            .layer("kind")
            .unwrap()
            .reflection()
            .is_empty());
    }

    #[test]
    fn formation_requires_identity_and_observed_text_without_overwriting_another_column() {
        let spec = ModelSpec::features("files");
        let seed = parse_featstruct("[kind=File]").unwrap();
        let form = form().atoms("text", ["reserved"]);
        let principle = spec.discriminator(&form, &seed, SeedForce::Axiom).unwrap();
        for key in [None, Some("name")] {
            let mut table = ModelTable::define(form.clone(), key).unwrap();
            table.insert(row("a")).unwrap();
            let judgment = principle.viability(&table).unwrap();
            let mediator = SeedMediator::new(&judgment, "kind").unwrap();
            if key.is_none() {
                assert!(matches!(
                    CorpusFrames::from_seed(&mediator, "body"),
                    Err(CorpusSeedError::MissingKey)
                ));
            } else {
                assert!(matches!(
                    CorpusFrames::from_seed(&mediator, "body"),
                    Err(CorpusSeedError::ColumnConflict { column: "text", .. })
                ));
                assert!(matches!(
                    CorpusFrames::from_seed(&mediator, "public"),
                    Err(CorpusSeedError::NotText(_))
                ));
                assert!(matches!(
                    CorpusFrames::from_seed(&mediator, "text"),
                    Err(CorpusSeedError::Corpus(CorpusError::ObjectFrame(_)))
                ));
            }
        }
    }
}
