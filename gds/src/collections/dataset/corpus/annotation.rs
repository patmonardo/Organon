//! `Annotation` — the evidentiary `Feature` (R3 in the doctrine).
//!
//! See `gds/doc/SEMANTIC-DATASET.md` (seven-fold semantic support contract),
//! Root
//! Object **R3**, and the §"Four roles of a Feature" table. NLTK Ch11 is
//! the reference text for *why* annotation must carry provenance as part of
//! its identity rather than as metadata.
//!
//! An `Annotation` is **not a parallel concept to `Feature`**. It is a
//! `Feature` (R5) playing its **Annotation** role — the fourth of the four
//! Feature roles in the doctrine — with one additional commitment:
//!
//! - A *mandatory* provenance tuple
//!   `(layer, annotator, guideline_version, derivation)`.
//!
//! Provenance is part of the Annotation's identity. Two Annotations with
//! different annotators (or different guideline versions) are *different
//! Features*, even if they address the same Document path with the same
//! codomain. This is the contract that makes inter-annotator agreement
//! (κ, windowdiff) a first-class measurement on the `Corpus` (R7) rather
//! than on a downstream model.
//!
//! Position in the seven-fold support stack:
//!
//! Annotation lives on the **intensional** side as a Feature, but it
//! addresses a `Document` (extensional/evidentiary), and its presence on a
//! Document is what makes that Document's interpretation *witnessed*. It is
//! the bridge across the Document/Model meeting-point.
//!
//! Contract this module owes the kernel:
//!
//! - Provenance is *required*, not optional. An Annotation without
//!   provenance is a `Feature` in its Projection role, not an Annotation.
//! - Annotation equality reflects provenance. The kernel must not silently
//!   merge Annotations from different layers/annotators/guideline-versions.
//! - The `Corpus` (R7) groups Annotations by `(layer, guideline_version)`
//!   for agreement scoring; the layer dimension is part of the public API,
//!   not an implementation detail.
//!
use crate::collections::dataset::corpus::document::SpanUnit;
use crate::collections::dataset::feature::role::{
    FeatureDType, FeatureDescriptor, FeatureName, FeatureRole, Provenance,
};

/// A `FeatureDescriptor` constrained to its Annotation role.
///
/// `Annotation` is **not a parallel concept to `Feature`** — it is exactly
/// "Feature in its Annotation role" with the mandatory provenance tuple.
/// This wrapper exists for ergonomics and to make role-checking infallible.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Annotation {
    descriptor: FeatureDescriptor,
}

impl Annotation {
    pub fn new(name: impl Into<FeatureName>, dtype: FeatureDType, provenance: Provenance) -> Self {
        Self {
            descriptor: FeatureDescriptor::annotation(name, dtype, provenance),
        }
    }

    /// Try to view a generic `FeatureDescriptor` as an `Annotation`. Returns
    /// `None` if the descriptor's role is not `Annotation`.
    pub fn from_descriptor(descriptor: FeatureDescriptor) -> Option<Self> {
        if matches!(descriptor.role, FeatureRole::Annotation { .. }) {
            Some(Self { descriptor })
        } else {
            None
        }
    }

    pub fn descriptor(&self) -> &FeatureDescriptor {
        &self.descriptor
    }

    pub fn into_descriptor(self) -> FeatureDescriptor {
        self.descriptor
    }

    /// Provenance is part of the Annotation's identity (see doctrine §R3).
    pub fn provenance(&self) -> &Provenance {
        match &self.descriptor.role {
            FeatureRole::Annotation { provenance } => provenance,
            // Construction guarantees Annotation role.
            _ => unreachable!("Annotation invariant violated"),
        }
    }
}

/// An annotation on a document identified by its file ID, with a span, value,
/// and the provenance that makes the record evidentiary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnnotationRecord {
    pub document: String,
    pub span_start: u64,
    pub span_end: u64,
    pub span_unit: SpanUnit,
    pub value: String,
    pub layer: String,
    pub annotator: String,
    pub guideline_version: String,
    pub derivation: String,
}

impl AnnotationRecord {
    pub fn new(
        document: impl Into<String>,
        span_start: u64,
        span_end: u64,
        span_unit: SpanUnit,
        value: impl Into<String>,
        provenance: &Provenance,
    ) -> Self {
        Self {
            document: document.into(),
            span_start,
            span_end,
            span_unit,
            value: value.into(),
            layer: provenance.layer.clone(),
            annotator: provenance.annotator.clone(),
            guideline_version: provenance.guideline_version.clone(),
            derivation: provenance.derivation.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p() -> Provenance {
        Provenance::new("ner", "alice", "v1.2", "manual")
    }

    #[test]
    fn annotation_carries_provenance_in_identity() {
        let a = Annotation::new("ner_tag", FeatureDType::String, p());
        assert_eq!(a.provenance().annotator, "alice");
        assert!(matches!(
            a.descriptor().role,
            FeatureRole::Annotation { .. }
        ));
    }

    #[test]
    fn from_descriptor_rejects_non_annotation_roles() {
        let proj = FeatureDescriptor::projection("token", FeatureDType::String);
        assert!(Annotation::from_descriptor(proj).is_none());
        let ann = FeatureDescriptor::annotation("x", FeatureDType::String, p());
        assert!(Annotation::from_descriptor(ann).is_some());
    }
}
