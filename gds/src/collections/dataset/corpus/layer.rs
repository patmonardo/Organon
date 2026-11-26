//! An annotation layer under a Form: the Corpus as the Valuation of a Model.
//!
//! A Corpus holds evidence: Documents, and Annotations of them by layer, annotator and
//! guideline version. A **layer** is a Model at work: its faculty is the annotator, and the
//! meanings it can disclose are its tagset. [`LayerForm`] writes that Form down as a
//! [`Taxonomy`] (the tagset's hierarchy) and the sort it licenses, and the Corpus then
//! stands to the Form as a Valuation stands to a schema:
//! [`Corpus::layer_valuation`] reads the layer's annotations as the meanings they realize.
//!
//! What the Form gives the Corpus that a table of strings does not:
//!
//! - **Admission with reasons.** An annotation whose value is not a sort of the tagset, or
//!   not below the sort the layer licenses, is *refused with its ground*, as a MetaFrame
//!   refuses a Feature; refusals are rows (document, span, value, ground), not silence.
//! - **A pinned guideline.** The Form's fingerprint is the guideline: a
//!   [`LayerForm::guideline_version`] names the exact hierarchy, so a layer annotated under
//!   another version of the tagset is *stale*, and says so ([`LayerValuation::stale_guidelines`]).
//! - **The hierarchy's statistics.** Counts roll up the Taxonomy ([`LayerValuation::rolled_up`]):
//!   how many `NN`, how many `N`, how many words, once each, through a closure table and a
//!   `group_by`. [`LayerValuation::reflection`] is the set of meanings at every level that
//!   the data supports.
//!
//! The Form is the Model's: this reuses [`MeaningSchema`] and its Valuation
//! (`realized_in`, `violations_of`, `reflect`), not a second notion of a tagset.

use std::collections::BTreeSet;
use std::fmt;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::collections::dataframe::pl::{DataFrame, NamedFrom, PolarsError, Series};
use crate::collections::dataframe::{col, lit, GDSDataFrame, JoinType};
use crate::collections::dataset::core::graph::DagFrameError;
use crate::collections::dataset::core::dag::{closure, roll_up};
use crate::collections::dataset::corpus::annotation::{
    ANNOTATION_COL_ANNOTATOR, ANNOTATION_COL_DOCUMENT, ANNOTATION_COL_GUIDELINE_VERSION,
    ANNOTATION_COL_LAYER, ANNOTATION_COL_SPAN_END, ANNOTATION_COL_SPAN_START,
    ANNOTATION_COL_SPAN_UNIT, ANNOTATION_COL_VALUE,
};
use crate::collections::dataset::corpus::component::Corpus;
use crate::collections::dataset::feature::role::Provenance;
use crate::collections::dataset::core::taxonomy::{
    Compatibility, Taxonomy, TaxonomyDiff, TaxonomyError,
};
use crate::collections::dataset::model::appropriateness::{
    Inappropriate, Meaning, MeaningSchema, RealizedMeanings,
};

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

/// How an annotation's `value` names its sort.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ValueReading {
    /// The whole value is the sort: `PER`, `NN`.
    Whole,
    /// The sort follows the last `c`: `the/DT`, which is how a tag layer is written.
    After(char),
}

impl ValueReading {
    fn sort<'a>(&self, value: &'a str) -> &'a str {
        match self {
            Self::Whole => value,
            Self::After(separator) => value
                .rsplit_once(*separator)
                .map_or(value, |(_, sort)| sort),
        }
    }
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
        self.reading.sort(value)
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

    /// The sorts the layer accepts: the licensed sort and every sort below it.
    fn accepted_sorts(&self) -> BTreeSet<String> {
        let mut sorts = self
            .taxonomy
            .descendants(&self.licensed)
            .unwrap_or_default();
        sorts.insert(self.licensed.clone());
        sorts
    }
}

/// A layer read as the Valuation of its Form.
#[derive(Debug, Clone)]
pub struct LayerValuation {
    form: LayerForm,
    /// The layer's annotations whose sort the Form accepts: `document`, `span_start`,
    /// `span_end`, `span_unit`, `annotator`, `guideline_version`, `value` (the sort).
    accepted: GDSDataFrame,
    /// The rest, with a `ground` column saying why each was refused.
    refused: GDSDataFrame,
    realized: RealizedMeanings,
    violations: Vec<Inappropriate>,
    stale: BTreeSet<String>,
}

impl LayerValuation {
    pub fn form(&self) -> &LayerForm {
        &self.form
    }

    /// The annotations the Form accepts.
    pub fn accepted(&self) -> &GDSDataFrame {
        &self.accepted
    }

    /// The annotations it refuses, as rows with their ground.
    pub fn refused(&self) -> &GDSDataFrame {
        &self.refused
    }

    /// Whether every annotation of the layer is accepted and none is stale.
    pub fn is_clean(&self) -> bool {
        self.refused.is_empty() && self.stale.is_empty()
    }

    /// The Form's own verdicts on the values the layer realizes
    /// ([`MeaningSchema::violations_of`]).
    pub fn violations(&self) -> &[Inappropriate] {
        &self.violations
    }

    /// The guideline versions present in the layer that are not this Form's: annotations made
    /// under another tagset (or none that is pinned), which this Form cannot vouch for.
    pub fn stale_guidelines(&self) -> &BTreeSet<String> {
        &self.stale
    }

    /// Whether the annotations this Form calls stale are stale only by version. Their guideline is
    /// `older`'s, this Form is not a breaking change from it, and every one of them is accepted:
    /// they mean what they meant, under a newer tagset. (A plain stale layer cannot say that.)
    pub fn stale_but_conformant(&self, older: &LayerForm) -> Result<bool, LayerError> {
        let only_older = self
            .stale
            .iter()
            .all(|version| *version == older.guideline_version().unwrap_or_default());
        Ok(!self.stale.is_empty()
            && only_older
            && self.refused.is_empty()
            && self.form.compatibility_with(older)? != Compatibility::Breaking)
    }

    /// How many accepted annotations of each sort: `(sort, n)`.
    pub fn counts(&self) -> Result<GDSDataFrame, LayerError> {
        Ok(self
            .accepted
            .group_by_len(&[LAYER_VALUE], Some("n"))?
            .select(&[col(LAYER_VALUE).alias("sort"), col("n")])?
            .sort(
                &["sort"],
                crate::collections::dataframe::PolarsSortMultipleOptions::default(),
            )?)
    }

    /// The counts at every level of the hierarchy, up to the sort the layer licenses:
    /// `(ancestor, n)`, where `n` counts the accepted annotations of that sort or any below
    /// it. An annotation counts once at each level above it, however many routes lead up.
    pub fn rolled_up(&self) -> Result<GDSDataFrame, LayerError> {
        let edges = self.form.taxonomy.to_frame()?;
        let hierarchy = closure(&edges)?;
        let rolled = roll_up(&hierarchy, &self.counts()?, "sort", "n")?;
        let within = DataFrame::new(
            self.form.accepted_sorts().len(),
            vec![Series::new(
                "ancestor".into(),
                self.form.accepted_sorts().into_iter().collect::<Vec<_>>(),
            )
            .into()],
        )?;
        Ok(rolled.join_on(
            &GDSDataFrame::new(within),
            &["ancestor"],
            JoinType::Semi,
            None,
        )?)
    }

    /// The meanings at every level the data supports: the sorts realized and every sort above
    /// them up to the licensed one ([`MeaningSchema::reflect`]).
    pub fn reflection(&self) -> BTreeSet<String> {
        self.form
            .schema()
            .reflect(&self.realized, LAYER_VALUE)
            .unwrap_or_default()
    }
}

impl Corpus {
    /// Read an annotation layer as the Valuation of its Form: the annotations of `form`'s layer,
    /// each value read as a sort and held to the tagset. What the Form accepts and what it
    /// refuses (with the ground) are both kept; nothing is dropped.
    pub fn layer_valuation(&self, form: &LayerForm) -> Result<LayerValuation, LayerError> {
        let frame = self.annotations().dataframe();
        let in_layer = frame.filter(col(ANNOTATION_COL_LAYER).eq(lit(form.layer.clone())))?;

        let text = |name: &str| -> Result<Vec<String>, LayerError> {
            Ok(in_layer
                .get_column(name)?
                .str()?
                .into_iter()
                .map(|value| value.unwrap_or_default().to_string())
                .collect())
        };
        let number = |name: &str| -> Result<Vec<u64>, LayerError> {
            Ok(in_layer
                .get_column(name)?
                .u64()?
                .into_iter()
                .map(|value| value.unwrap_or_default())
                .collect())
        };
        let document = text(ANNOTATION_COL_DOCUMENT)?;
        let span_start = number(ANNOTATION_COL_SPAN_START)?;
        let span_end = number(ANNOTATION_COL_SPAN_END)?;
        let span_unit = text(ANNOTATION_COL_SPAN_UNIT)?;
        let annotator = text(ANNOTATION_COL_ANNOTATOR)?;
        let guideline = text(ANNOTATION_COL_GUIDELINE_VERSION)?;
        let raw = text(ANNOTATION_COL_VALUE)?;
        let sorts: Vec<&str> = raw.iter().map(|value| form.read_sort(value)).collect();

        // The Valuation, as the Model's Form reads it: the sorts the layer realizes.
        let schema = form.schema();
        let all = GDSDataFrame::new(DataFrame::new(
            sorts.len(),
            vec![Series::new(LAYER_VALUE.into(), sorts.clone()).into()],
        )?);
        let realized = schema.realized_in(&all);
        let violations = schema.violations_of(&realized);
        let accepted_sorts = form.accepted_sorts();

        let mut keep = Vec::new();
        let mut refuse = Vec::new();
        for (at, sort) in sorts.iter().enumerate() {
            if accepted_sorts.contains(*sort) {
                keep.push(at);
            } else {
                refuse.push(at);
            }
        }
        let pick = |rows: &[usize]| -> Result<GDSDataFrame, LayerError> {
            let strings = |values: &[String]| -> Vec<String> {
                rows.iter().map(|&at| values[at].clone()).collect()
            };
            Ok(GDSDataFrame::new(DataFrame::new(
                rows.len(),
                vec![
                    Series::new(ANNOTATION_COL_DOCUMENT.into(), strings(&document)).into(),
                    Series::new(
                        ANNOTATION_COL_SPAN_START.into(),
                        rows.iter().map(|&at| span_start[at]).collect::<Vec<_>>(),
                    )
                    .into(),
                    Series::new(
                        ANNOTATION_COL_SPAN_END.into(),
                        rows.iter().map(|&at| span_end[at]).collect::<Vec<_>>(),
                    )
                    .into(),
                    Series::new(ANNOTATION_COL_SPAN_UNIT.into(), strings(&span_unit)).into(),
                    Series::new(ANNOTATION_COL_ANNOTATOR.into(), strings(&annotator)).into(),
                    Series::new(ANNOTATION_COL_GUIDELINE_VERSION.into(), strings(&guideline))
                        .into(),
                    Series::new(
                        LAYER_VALUE.into(),
                        rows.iter()
                            .map(|&at| sorts[at].to_string())
                            .collect::<Vec<_>>(),
                    )
                    .into(),
                ],
            )?))
        };
        let accepted = pick(&keep)?;
        let mut refused = pick(&refuse)?;
        let grounds: Vec<String> = refuse
            .iter()
            .map(|&at| {
                if form.taxonomy.contains(sorts[at]) {
                    format!(
                        "`{}` is a sort of the tagset but not at or below `{}`",
                        sorts[at], form.licensed
                    )
                } else {
                    format!("`{}` is not a sort of the tagset", sorts[at])
                }
            })
            .collect();
        refused = refused.hstack(&[Series::new("ground".into(), grounds)])?;

        let pinned = form.guideline_version()?;
        let stale: BTreeSet<String> = guideline
            .into_iter()
            .filter(|version| *version != pinned)
            .collect();
        Ok(LayerValuation {
            form: form.clone(),
            accepted,
            refused,
            realized,
            violations,
            stale,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::collections::dataset::language::tagger::LookupTagger;
    use crate::collections::dataset::language::tokenizer::WhitespaceTokenizer;

    fn s(text: &str) -> String {
        text.to_string()
    }

    /// A small tagset: nouns and verbs under `word`, determiners beside them.
    fn tagset() -> Taxonomy {
        Taxonomy::from_edges(
            [
                ("N", "word"),
                ("V", "word"),
                ("DET", "word"),
                ("NN", "N"),
                ("NNS", "N"),
                ("VB", "V"),
                ("VBZ", "V"),
                ("DT", "DET"),
            ]
            .map(|(a, b)| (s(a), s(b))),
        )
        .expect("bounded complete")
    }

    fn form() -> LayerForm {
        LayerForm::new("pos", tagset(), "word")
            .expect("form")
            .with_reading(ValueReading::After('/'))
    }

    /// Two documents tagged by a lookup tagger that does not know `purrs`.
    fn tagged(form: &LayerForm) -> Corpus {
        let mut corpus = Corpus::from_texts(&["the dog barks", "a cat purrs"]).expect("corpus");
        let tagger = LookupTagger::new(HashMap::from([
            (s("the"), s("DT")),
            (s("a"), s("DT")),
            (s("dog"), s("NN")),
            (s("cat"), s("NN")),
            (s("barks"), s("VBZ")),
        ]));
        corpus
            .annotate_tags(
                &WhitespaceTokenizer,
                &tagger,
                &form.provenance("lookup", "dictionary").expect("provenance"),
            )
            .expect("annotated");
        corpus
    }

    fn column(frame: &GDSDataFrame, name: &str) -> Vec<String> {
        frame
            .get_column(name)
            .unwrap()
            .str()
            .unwrap()
            .into_iter()
            .map(|v| v.unwrap().to_string())
            .collect()
    }

    #[test]
    fn a_layer_form_taken_from_the_models_form_is_the_form_written_by_hand() {
        let by_hand = LayerForm::new("pos", tagset(), "word").unwrap();
        let model_form = MeaningSchema::new()
            .with_taxonomy(tagset())
            .sort("pos", "word");
        let from_model = LayerForm::from_form(&model_form, "pos").unwrap();
        assert_eq!(from_model, by_hand);
        assert_eq!(
            from_model.guideline_version().unwrap(),
            by_hand.guideline_version().unwrap()
        );
    }

    #[test]
    fn a_layer_the_models_form_does_not_license_gets_no_form() {
        let flat = MeaningSchema::new().sort("pos", "word");
        assert!(matches!(LayerForm::from_form(&flat, "pos"), Err(LayerError::NoTagset)));
        let unlicensed = MeaningSchema::new().with_taxonomy(tagset()).number("pos");
        assert!(matches!(
            LayerForm::from_form(&unlicensed, "pos"),
            Err(LayerError::NotLicensed(_))
        ));
        assert!(matches!(
            LayerForm::from_form(&unlicensed, "ner"),
            Err(LayerError::NotLicensed(_))
        ));
    }

    #[test]
    fn a_layer_is_read_as_the_valuation_of_its_form() {
        let form = form();
        let valuation = tagged(&form).layer_valuation(&form).expect("valuation");

        // Five tokens are in the tagset. `purrs` came back `UNK`, which the tagset does not have.
        assert_eq!(valuation.accepted().height(), 5);
        assert_eq!(valuation.refused().height(), 1);
        assert_eq!(column(valuation.refused(), "value"), ["UNK"]);
        assert_eq!(
            column(valuation.refused(), "ground"),
            ["`UNK` is not a sort of the tagset"]
        );
        assert_eq!(column(valuation.refused(), "document"), ["doc/1"]);
        // The Form's own verdict is the Model's.
        assert_eq!(
            valuation.violations(),
            [Inappropriate::OutsideMeaning {
                path: "value".into(),
                value: "UNK".into()
            }]
        );
        assert!(!valuation.is_clean());
    }

    #[test]
    fn counts_roll_up_the_hierarchy_once_each() {
        let form = form();
        let valuation = tagged(&form).layer_valuation(&form).unwrap();

        let counts = valuation.counts().unwrap();
        assert_eq!(column(&counts, "sort"), ["DT", "NN", "VBZ"]);

        let rolled = valuation.rolled_up().unwrap();
        let ancestors = column(&rolled, "ancestor");
        let totals: Vec<u32> = rolled
            .get_column("n")
            .unwrap()
            .u32()
            .unwrap()
            .into_iter()
            .map(|n| n.unwrap())
            .collect();
        let at = |sort: &str| totals[ancestors.iter().position(|a| a == sort).unwrap()];
        // 2 DT, 2 NN, 1 VBZ: and every level above, up to the licensed `word`.
        assert_eq!(
            (at("DT"), at("DET"), at("NN"), at("N"), at("VBZ"), at("V")),
            (2, 2, 2, 2, 1, 1)
        );
        assert_eq!(at("word"), 5);
        // Nothing above the licensed sort.
        assert!(!ancestors.contains(&s("bot")));
    }

    #[test]
    fn the_reflection_is_what_the_data_supports_at_every_level() {
        let form = form();
        let valuation = tagged(&form).layer_valuation(&form).unwrap();

        assert_eq!(
            valuation.reflection(),
            ["DET", "DT", "N", "NN", "V", "VBZ", "word"]
                .map(s)
                .into_iter()
                .collect()
        );
    }

    #[test]
    fn a_layer_may_license_only_part_of_the_tagset() {
        // This layer only licenses nouns: verbs and determiners are refused, as sorts the
        // tagset has but this layer does not.
        let nouns = LayerForm::new("pos", tagset(), "N")
            .unwrap()
            .with_reading(ValueReading::After('/'));
        let corpus = tagged(&form());

        let valuation = corpus.layer_valuation(&nouns).unwrap();

        assert_eq!(valuation.accepted().height(), 2);
        assert_eq!(valuation.refused().height(), 4);
        assert!(column(valuation.refused(), "ground")
            .contains(&s("`DT` is a sort of the tagset but not at or below `N`")));
        // Its rolled-up counts stop at the licensed sort.
        let ancestors = column(&valuation.rolled_up().unwrap(), "ancestor");
        assert_eq!(ancestors, ["N", "NN"]);
    }

    #[test]
    fn the_guideline_is_the_form_so_another_tagset_makes_a_layer_stale() {
        let form = form();
        let pinned = form.guideline_version().unwrap();
        assert!(pinned.starts_with("pos@"));

        // A wider tagset is a different guideline version.
        let wider = LayerForm::new(
            "pos",
            Taxonomy::from_edges(
                tagset()
                    .dag()
                    .edges()
                    .into_iter()
                    .chain([(s("JJ"), s("word"))]),
            )
            .unwrap(),
            "word",
        )
        .unwrap();
        assert_ne!(wider.guideline_version().unwrap(), pinned);

        // A layer annotated under the old tagset is stale to the wider Form, and clean to its own
        // once the unknown tag is refused: staleness is about which guideline, not which values.
        let mut corpus = tagged(&form);
        let valuation_old = corpus.layer_valuation(&form).unwrap();
        assert!(valuation_old.stale_guidelines().is_empty());
        let valuation_wide = corpus.layer_valuation(&wider).unwrap();
        assert_eq!(
            valuation_wide.stale_guidelines(),
            &BTreeSet::from([pinned.clone()])
        );

        // An annotator who never pinned a guideline is stale too.
        corpus
            .annotate_tags(
                &WhitespaceTokenizer,
                &LookupTagger::new(HashMap::new()).with_default("NN"),
                &Provenance::new("pos", "bob", "tagset-v0", "manual"),
            )
            .unwrap();
        let valuation = corpus.layer_valuation(&form).unwrap();
        assert_eq!(
            valuation.stale_guidelines(),
            &BTreeSet::from([s("tagset-v0")])
        );
    }

    #[test]
    fn a_form_may_not_license_a_sort_its_tagset_lacks() {
        assert!(matches!(
            LayerForm::new("pos", tagset(), "ADJ"),
            Err(LayerError::UnknownSort(sort)) if sort == "ADJ"
        ));
    }

    #[test]
    fn other_layers_are_not_read() {
        let form = form();
        let mut corpus = tagged(&form);
        corpus
            .annotate_tokens(
                &WhitespaceTokenizer,
                &Provenance::new("tokens", "ws", "v1", "split"),
            )
            .unwrap();

        // The token layer's values (`word:the`) are not in the tag layer's valuation.
        let valuation = corpus.layer_valuation(&form).unwrap();
        assert_eq!(
            valuation.accepted().height() + valuation.refused().height(),
            6
        );
    }

    // ---- extending a layer's Form -----------------------------------------------------

    /// Every token tagged, so nothing is refused.
    fn fully_tagged(form: &LayerForm) -> Corpus {
        let mut corpus = Corpus::from_texts(&["the dog barks", "a cat purrs"]).expect("corpus");
        let tagger = LookupTagger::new(HashMap::from([
            (s("the"), s("DT")),
            (s("a"), s("DT")),
            (s("dog"), s("NN")),
            (s("cat"), s("NN")),
            (s("barks"), s("VBZ")),
            (s("purrs"), s("VBZ")),
        ]));
        corpus
            .annotate_tags(
                &WhitespaceTokenizer,
                &tagger,
                &form.provenance("lookup", "dictionary").unwrap(),
            )
            .unwrap();
        corpus
    }

    #[test]
    fn a_conservative_extension_leaves_old_annotations_stale_but_conformant() {
        let old = form();
        let corpus = fully_tagged(&old);

        // The proposal: JJ joins the tagset beneath `word`.
        let (newer, diff) = old.extended_with([(s("JJ"), s("word"))]).expect("proposal");

        assert_eq!(diff.compatibility(), Compatibility::Conservative);
        assert_eq!(
            newer.compatibility_with(&old).unwrap(),
            Compatibility::Conservative
        );
        // A new guideline version, so the old annotations are stale to it ...
        assert_ne!(
            newer.guideline_version().unwrap(),
            old.guideline_version().unwrap()
        );
        let valuation = corpus.layer_valuation(&newer).unwrap();
        assert_eq!(valuation.stale_guidelines().len(), 1);
        // ... but nothing is refused and nothing means anything else: conformant.
        assert!(valuation.refused().is_empty());
        assert!(valuation.stale_but_conformant(&old).unwrap());
        // `old` itself is unchanged by the proposal.
        assert!(!old.taxonomy().contains("JJ"));
    }

    #[test]
    fn a_breaking_extension_is_not_conformant_even_when_nothing_is_refused() {
        let old = form();
        let corpus = fully_tagged(&old);
        // Move NN under V: it is no longer a noun. Every old annotation is still *accepted* (it
        // is still a word), but `NN` now means something else, and the Form says so.
        let moved = Taxonomy::from_edges(
            [
                ("N", "word"),
                ("V", "word"),
                ("DET", "word"),
                ("NN", "V"),
                ("NNS", "N"),
                ("VB", "V"),
                ("VBZ", "V"),
                ("DT", "DET"),
            ]
            .map(|(a, b)| (s(a), s(b))),
        )
        .unwrap();
        let newer = LayerForm::new("pos", moved, "word")
            .unwrap()
            .with_reading(ValueReading::After('/'));

        assert_eq!(
            newer.compatibility_with(&old).unwrap(),
            Compatibility::Breaking
        );
        let valuation = corpus.layer_valuation(&newer).unwrap();
        assert!(valuation.refused().is_empty());
        assert!(!valuation.stale_but_conformant(&old).unwrap());
    }

    #[test]
    fn narrowing_what_a_layer_licenses_is_breaking_and_widening_is_not() {
        let word = form();
        let nouns = LayerForm::new("pos", tagset(), "N")
            .unwrap()
            .with_reading(ValueReading::After('/'));

        assert_eq!(
            nouns.compatibility_with(&word).unwrap(),
            Compatibility::Breaking
        );
        assert_eq!(
            word.compatibility_with(&nouns).unwrap(),
            Compatibility::Widening
        );
        assert_eq!(
            word.compatibility_with(&word).unwrap(),
            Compatibility::Identical
        );
    }

    #[test]
    fn a_proposal_that_is_not_a_tagset_comes_back_with_its_repair() {
        let error = form()
            .extended_with(
                [("X", "NN"), ("X", "VB"), ("Y", "NN"), ("Y", "VB")].map(|(a, b)| (s(a), s(b))),
            )
            .expect_err("not bounded complete");

        let LayerError::Taxonomy(error) = error else {
            panic!("a taxonomy error")
        };
        assert!(error.repair_edges().is_some(), "{error}");
    }
}
