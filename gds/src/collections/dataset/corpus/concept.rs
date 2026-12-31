//! An annotation layer under a Form: the Corpus as the Valuation of a Model.
//!
//! A Corpus holds evidence: Documents, and Annotations of them by layer, annotator and
//! guideline version. A **layer** is a Model at work: its faculty is the annotator, and the
//! meanings it can disclose are its tagset. [`LayerForm`] writes that Form down as a
//! [`Taxonomy`] (the tagset's hierarchy) and the sort it licenses, and the Corpus then
//! stands to the Form as a Valuation stands to a schema:
//! [`super::Corpus::layer_valuation`] reads the layer's annotations as the meanings they realize.
//!
//! What the Form gives the Corpus that a table of strings does not:
//!
//! - **Admission with reasons.** An annotation whose value is not a sort of the tagset, or
//!   not below the sort the layer licenses, is *refused with its ground*, as a MetaFrame
//!   refuses a Feature; refusals are rows (document, span, value, ground), not silence.
//! - **A pinned guideline.** The Form's fingerprint is the guideline: a
//!   [`LayerForm::guideline_version`] names the exact hierarchy, so a layer annotated under
//!   another version of the tagset is *stale*, and says so ([`super::LayerValuation::stale_guidelines`]).
//! - **The hierarchy's statistics.** Counts roll up the Taxonomy ([`super::LayerValuation::rolled_up`]):
//!   how many `NN`, how many `N`, how many words, once each, through a closure table and a
//!   `group_by`. [`super::LayerValuation::reflection`] is the set of meanings at every level that
//!   the data supports.
//!
//! The Form is the Model's: this reuses [`MeaningSchema`] and its Valuation
//! (`realized_in`, `violations_of`, `reflect`), not a second notion of a tagset.

use std::fmt;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::collections::dataset::core::taxonomy::{
    Compatibility, Taxonomy, TaxonomyDiff, TaxonomyError,
};
use crate::collections::dataset::feature::role::Provenance;
use crate::collections::dataset::model::{Meaning, MeaningSchema};

use super::{Corpus, CorpusSpec};
use crate::collections::dataframe::pl::PolarsError;
use crate::collections::dataset::base_frame::BaseFrame;
use crate::collections::dataset::core::frame::{Concept, FrameError};
use crate::collections::dataset::core::graph::DagFrameError;

impl Concept for Corpus {
    type Driver = super::CorpusFrames;
    type Content<'a> = CorpusContent<'a>;

    fn conceive(&self) -> Self::Content<'_> {
        CorpusContent {
            spec: self.spec(),
            documents: self.documents(),
            annotations: self.annotations(),
        }
    }
}

/// Document and annotation domains available to a LayerForm.
#[derive(Clone, Copy)]
pub struct CorpusContent<'a> {
    pub spec: &'a CorpusSpec,
    pub documents: &'a BaseFrame,
    pub annotations: &'a BaseFrame,
}

/// The attribute a layer's values are held under in its Form, and the column of a layer's
/// Valuation frame.
pub const LAYER_VALUE: &str = "value";

/// A layer that cannot be given a Form, or read under one.
#[derive(Debug)]
pub enum LayerError {
    Taxonomy(TaxonomyError),
    Frame(String),
    /// The sort the layer is to license is not in its Taxonomy.
    UnknownSort(String),
    DuplicateLayer(String),
    UnknownLayer(String),
    /// The Model's Form has no type hierarchy, so it has no tagset to give.
    NoTagset,
    /// The Model's Form does not license the layer as an attribute holding a sort.
    NotLicensed(String),
    /// A stored Form's tagset no longer gives the guideline it was pinned as.
    GuidelineMismatch {
        stored: String,
        recomputed: String,
    },
}

impl fmt::Display for LayerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Taxonomy(e) => write!(f, "layer: {e}"),
            Self::Frame(e) => write!(f, "layer: {e}"),
            Self::UnknownSort(sort) => write!(f, "layer: no sort `{sort}` in the tagset"),
            Self::UnknownLayer(name) => write!(f, "layer: no Form declared for `{name}`"),
            Self::DuplicateLayer(name) => write!(f, "layer: multiple Forms for `{name}`"),
            Self::NoTagset => write!(f, "layer: the Model's Form has no type hierarchy to take a tagset from"),
            Self::NotLicensed(layer) => write!(
                f,
                "layer: the Model's Form does not license `{layer}` as an attribute holding a sort"
            ),
            Self::GuidelineMismatch { stored, recomputed } => write!(
                f,
                "layer: the stored Form was pinned as `{stored}` but its tagset gives `{recomputed}`"
            ),
        }
    }
}

impl std::error::Error for LayerError {}

impl From<TaxonomyError> for LayerError {
    fn from(e: TaxonomyError) -> Self {
        Self::Taxonomy(e)
    }
}

/// How an annotation's `value` names its sort.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ValueReading {
    /// The whole value is the sort: `PER`, `NN`.
    Whole,
    /// The sort follows the last `c`: `the/DT`, which is how a tag layer is written.
    After(char),
}

/// A [`LayerForm`] as it is stored: the layer, its tagset by value, the sort it licenses, and
/// the guideline it was pinned as. Reading it back recomputes the guideline from the tagset, so
/// a stored Form that no longer matches its pin is refused, not trusted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayerFormRecord {
    pub layer: String,
    pub licensed: String,
    pub reading: ValueReading,
    pub taxonomy: Taxonomy,
    pub guideline_version: String,
}

/// The Form of an annotation layer: its tagset, and the sort the layer licenses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerForm {
    layer: String,
    licensed: String,
    taxonomy: Taxonomy,
    reading: ValueReading,
}

impl LayerForm {
    /// A layer whose values are the sort `licensed` of the tagset, or any sort below it.
    pub fn new(
        layer: impl Into<String>,
        taxonomy: Taxonomy,
        licensed: impl Into<String>,
    ) -> Result<Self, LayerError> {
        let licensed = licensed.into();
        if !taxonomy.contains(&licensed) {
            return Err(LayerError::UnknownSort(licensed));
        }
        Ok(Self {
            layer: layer.into(),
            licensed,
            taxonomy,
            reading: ValueReading::Whole,
        })
    }

    /// The layer `layer` as the Model's Form licenses it: the Form's type hierarchy is the tagset,
    /// and the sort the Form says the attribute `layer` holds is the sort the layer licenses.
    /// A Corpus layer made under this Form presupposes the Model; a Form written by hand with
    /// [`LayerForm::new`] is the Corpus curated before any Model exists.
    pub fn from_form(form: &MeaningSchema, layer: &str) -> Result<Self, LayerError> {
        let taxonomy = form.taxonomy().cloned().ok_or(LayerError::NoTagset)?;
        match form.entries().get(layer) {
            Some(Meaning::Sort(sort)) => LayerForm::new(layer, taxonomy, sort.clone()),
            _ => Err(LayerError::NotLicensed(layer.to_string())),
        }
    }

    /// Propose one layer for a future Corpus from a witnessed sort.
    /// The Seed selects a branch of the Model's hierarchy. Other Seed
    /// constraints stay with the judgment. No annotations are imported.
    pub fn from_seed(
        mediator: &crate::collections::dataset::feature::SeedMediator<'_>,
    ) -> Result<Self, LayerError> {
        use crate::collections::dataset::core::frame::Grounded;
        let form = mediator.judgment().scope().form();
        let taxonomy = form.taxonomy().cloned().ok_or(LayerError::NoTagset)?;
        Self::new(mediator.attribute(), taxonomy, mediator.sort())
    }

    /// The Form as it is stored, with its guideline pin.
    pub fn to_record(&self) -> Result<LayerFormRecord, LayerError> {
        Ok(LayerFormRecord {
            layer: self.layer.clone(),
            licensed: self.licensed.clone(),
            reading: self.reading,
            taxonomy: self.taxonomy.clone(),
            guideline_version: self.guideline_version()?,
        })
    }

    /// A Form from its stored record. Refused if the tagset no longer gives the guideline the
    /// record was pinned as ([`LayerError::GuidelineMismatch`]): a stored Form is checked, not trusted.
    pub fn from_record(record: LayerFormRecord) -> Result<Self, LayerError> {
        let form = LayerForm::new(record.layer, record.taxonomy, record.licensed)?
            .with_reading(record.reading);
        let recomputed = form.guideline_version()?;
        if recomputed != record.guideline_version {
            return Err(LayerError::GuidelineMismatch {
                stored: record.guideline_version,
                recomputed,
            });
        }
        Ok(form)
    }

    /// How the layer's values name their sort (default: the whole value).
    pub fn with_reading(mut self, reading: ValueReading) -> Self {
        self.reading = reading;
        self
    }

    pub(super) fn reading(&self) -> ValueReading {
        self.reading
    }

    pub fn layer(&self) -> &str {
        &self.layer
    }

    pub fn licensed(&self) -> &str {
        &self.licensed
    }

    pub fn taxonomy(&self) -> &Taxonomy {
        &self.taxonomy
    }

    pub(super) fn read_sort<'a>(&self, value: &'a str) -> &'a str {
        self.read_value(value).1
    }

    /// The layer as the Model's Form: one attribute holding a sort of the tagset.
    pub fn schema(&self) -> MeaningSchema {
        MeaningSchema::new()
            .with_taxonomy(self.taxonomy.clone())
            .sort(LAYER_VALUE, &self.licensed)
    }

    /// The content hash of the layer, the tagset and the sort it licenses: the Form's identity.
    pub fn fingerprint(&self) -> Result<String, LayerError> {
        let mut hasher = Sha256::new();
        hasher.update(self.taxonomy.fingerprint()?.as_bytes());
        hasher.update(format!("\nlayer {}\nlicenses {}", self.layer, self.licensed).as_bytes());
        Ok(hasher
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect())
    }

    /// A proposal: this Form with `edges` added to its tagset, `(sort, more general sort)`.
    /// The extended Form and what it changes ([`TaxonomyDiff`]), or why the tagset would not be
    /// a Taxonomy, with the repair where there is one. This Form is unchanged.
    pub fn extended_with(
        &self,
        edges: impl IntoIterator<Item = (String, String)>,
    ) -> Result<(LayerForm, TaxonomyDiff), LayerError> {
        let (taxonomy, diff) = self.taxonomy.extended_with(edges)?;
        Ok((
            LayerForm {
                taxonomy,
                ..self.clone()
            },
            diff,
        ))
    }

    /// How this Form relates to an `older` one of the same layer, in terms of the annotations the
    /// older one admitted: the tagset's [`Compatibility`], and the licensed sort, which may widen
    /// (this one licenses a sort above the old) but not narrow.
    pub fn compatibility_with(&self, older: &LayerForm) -> Result<Compatibility, LayerError> {
        let tagset = older.taxonomy.diff(&self.taxonomy)?.compatibility();
        let licensed = if self.licensed == older.licensed {
            Compatibility::Identical
        } else if self
            .taxonomy
            .subsumes(&self.licensed, &older.licensed)
            .unwrap_or(false)
        {
            Compatibility::Widening
        } else {
            Compatibility::Breaking
        };
        Ok(tagset.max(licensed))
    }

    /// The guideline an annotation under this Form carries: `<layer>@<first 12 of the
    /// fingerprint>`. A different tagset is a different guideline version, by construction.
    pub fn guideline_version(&self) -> Result<String, LayerError> {
        Ok(format!("{}@{}", self.layer, &self.fingerprint()?[..12]))
    }

    /// The provenance for an annotator working under this Form.
    pub fn provenance(
        &self,
        annotator: impl Into<String>,
        derivation: impl Into<String>,
    ) -> Result<Provenance, LayerError> {
        Ok(Provenance::new(
            self.layer.clone(),
            annotator,
            self.guideline_version()?,
            derivation,
        ))
    }

    /// Whether the layer accepts `sort`: the licensed sort or one below it.
    pub fn accepts(&self, sort: &str) -> bool {
        sort == self.licensed
            || self
                .taxonomy
                .subsumes(&self.licensed, sort)
                .unwrap_or(false)
    }

    /// How a value of this layer names its sort and, if it carries one, its word.
    pub fn read_value<'a>(&self, value: &'a str) -> (Option<&'a str>, &'a str) {
        match self.reading {
            ValueReading::Whole => (None, value),
            ValueReading::After(separator) => match value.rsplit_once(separator) {
                Some((word, sort)) => (Some(word), sort),
                None => (None, value),
            },
        }
    }
}

impl From<FrameError> for LayerError {
    fn from(e: FrameError) -> Self {
        Self::Frame(e.to_string())
    }
}

impl From<PolarsError> for LayerError {
    fn from(e: PolarsError) -> Self {
        Self::Frame(e.to_string())
    }
}

impl From<DagFrameError> for LayerError {
    fn from(e: DagFrameError) -> Self {
        Self::Frame(e.to_string())
    }
}
