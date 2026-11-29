//! Corpus manifest artifacts produced from Model mediators.
//!
//! A Corpus artifact is an evidentiary manifestation: it records what a Model
//! mediator has made available as source, document, annotation, or selection
//! evidence. DataFrame rows can represent it, but the artifact is not reducible
//! to the table representation.

use crate::collections::dataset::feature::mediator::ArtifactKind;
use crate::collections::dataset::feature::mediator::MediatorId;
use crate::collections::dataset::feature::mediator::MediatorProvenance;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CorpusArtifactId(pub String);

impl CorpusArtifactId {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for CorpusArtifactId {
    fn from(value: &str) -> Self {
        Self(value.to_string())
    }
}

impl From<String> for CorpusArtifactId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CorpusArtifactKind {
    SourceEvidence,
    DocumentEvidence,
    AnnotationEvidence,
    Selection,
}

impl CorpusArtifactKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SourceEvidence => "source-evidence",
            Self::DocumentEvidence => "document-evidence",
            Self::AnnotationEvidence => "annotation-evidence",
            Self::Selection => "selection",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpusArtifact {
    id: CorpusArtifactId,
    kind: CorpusArtifactKind,
    label: String,
    provenance: Vec<MediatorProvenance>,
}

impl CorpusArtifact {
    pub fn new(
        id: impl Into<CorpusArtifactId>,
        kind: CorpusArtifactKind,
        label: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            kind,
            label: label.into(),
            provenance: Vec::new(),
        }
    }

    pub fn from_model(
        id: impl Into<CorpusArtifactId>,
        kind: CorpusArtifactKind,
        label: impl Into<String>,
        model_id: impl Into<String>,
        source: impl Into<String>,
        derivation: impl Into<String>,
    ) -> Self {
        let provenance = MediatorProvenance::new(
            MediatorId::model(model_id),
            "corpus",
            source,
            "v1",
            derivation,
        )
        .with_artifact_kind(ArtifactKind::Corpus);
        Self::new(id, kind, label).with_provenance(provenance)
    }

    pub fn with_provenance(mut self, provenance: MediatorProvenance) -> Self {
        self.provenance
            .push(provenance.with_artifact_kind(ArtifactKind::Corpus));
        self
    }

    pub fn id(&self) -> &CorpusArtifactId {
        &self.id
    }

    pub fn kind(&self) -> CorpusArtifactKind {
        self.kind
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn provenance(&self) -> &[MediatorProvenance] {
        &self.provenance
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corpus_artifact_targets_model_as_corpus_artifact() {
        let artifact = CorpusArtifact::from_model(
            "corpus:selection:1",
            CorpusArtifactKind::Selection,
            "selected examples",
            "model:reader",
            "test",
            "fixture",
        );

        assert_eq!(artifact.kind(), CorpusArtifactKind::Selection);
        assert_eq!(artifact.provenance().len(), 1);
        let provenance = &artifact.provenance()[0];
        assert_eq!(provenance.mediator_id().value(), "model:reader");
        assert_eq!(provenance.artifact_kind(), Some(ArtifactKind::Corpus));
    }
}
