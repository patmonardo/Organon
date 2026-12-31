//! Which annotations does this LayerForm accept or refuse, and why?
//!
//! Only annotations in the named layer are considered. The valuation
//! keeps both outcomes and the ground for each refusal.

use super::component::Corpus;
use super::concept::{LayerError, LayerForm, LAYER_VALUE};
use super::frames::{
    ANNOTATION_COL_ANNOTATOR, ANNOTATION_COL_DERIVATION, ANNOTATION_COL_DOCUMENT,
    ANNOTATION_COL_GUIDELINE_VERSION, ANNOTATION_COL_LAYER, ANNOTATION_COL_SPAN_END,
    ANNOTATION_COL_SPAN_START, ANNOTATION_COL_SPAN_UNIT, ANNOTATION_COL_VALUE,
};
use super::LayerRuleSet;
use crate::collections::dataframe::{col, lit};
use crate::collections::dataset::base_frame::BaseFrame;
use crate::collections::dataset::core::frame::{Concept, Grounded, Judgment};
use crate::collections::dataset::core::table::{Rows, Table};
use crate::collections::dataset::core::taxonomy::Compatibility;
use crate::collections::dataset::model::{Inappropriate, RealizedMeanings};
use std::collections::BTreeSet;

impl<'s, 'p> Judgment<'s, 'p> for Corpus {
    type Subject = &'s Corpus;
    type Predicate = &'p LayerForm;
    type Standing = LayerValuation;
    type Error = LayerError;

    fn judge(
        subject: Self::Subject,
        predicate: Self::Predicate,
    ) -> Result<Self::Standing, Self::Error> {
        subject.layer_valuation(predicate)
    }
}

impl<'a> Grounded<'a> for LayerValuation {
    type Scope = &'a LayerForm;
    type Ground = LayerGround<'a>;

    fn scope(&'a self) -> Self::Scope {
        self.form()
    }

    fn ground(&'a self) -> Self::Ground {
        LayerGround {
            accepted: self.accepted(),
            refused: self.refused(),
            violations: self.violations(),
            stale: self.stale_guidelines(),
        }
    }
}

/// Preserve the distinction between a refused value and a stale guideline.
pub struct LayerGround<'a> {
    pub accepted: &'a BaseFrame,
    pub refused: &'a BaseFrame,
    pub violations: &'a [Inappropriate],
    pub stale: &'a BTreeSet<String>,
}

/// A layer read as the Valuation of its Form.
#[derive(Debug, Clone)]
pub struct LayerValuation {
    form: LayerForm,
    /// The layer's annotations whose sort the Form accepts: `document`, `span_start`,
    /// `span_end`, `span_unit`, `annotator`, `guideline_version`, `derivation`,
    /// `raw_value` (the original annotation), `value` (the sort).
    accepted: BaseFrame,
    /// The rest, with a `ground` column saying why each was refused.
    refused: BaseFrame,
    pub(super) realized: RealizedMeanings,
    violations: Vec<Inappropriate>,
    stale: BTreeSet<String>,
}

impl LayerValuation {
    pub fn form(&self) -> &LayerForm {
        &self.form
    }

    /// The annotations the Form accepts.
    pub fn accepted(&self) -> &BaseFrame {
        &self.accepted
    }

    /// The annotations it refuses, as rows with their ground.
    pub fn refused(&self) -> &BaseFrame {
        &self.refused
    }

    /// Whether every annotation of the layer is accepted and none is stale.
    pub fn is_clean(&self) -> bool {
        self.refused.row_count() == 0 && self.stale.is_empty()
    }

    /// The Form's own verdicts on the values the layer realizes
    /// ([`MeaningSchema::violations_of`](crate::collections::dataset::model::MeaningSchema::violations_of)).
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
            && self.refused.row_count() == 0
            && self.form.compatibility_with(older)? != Compatibility::Breaking)
    }
}

impl Corpus {
    /// Read an annotation layer as the Valuation of its Form: the annotations of `form`'s layer,
    /// each value read as a sort and held to the tagset. What the Form accepts and what it
    /// refuses (with the ground) are both kept; nothing is dropped.
    pub fn layer_valuation(&self, form: &LayerForm) -> Result<LayerValuation, LayerError> {
        self.judge_layer(&form.rules())
    }

    pub(super) fn judge_layer(
        &self,
        rules: &LayerRuleSet<'_>,
    ) -> Result<LayerValuation, LayerError> {
        let form = rules.form();
        let in_layer = self
            .conceive()
            .annotations
            .filter(col(ANNOTATION_COL_LAYER).eq(lit(form.layer().to_owned())))?;

        let rows = Rows::of_base("corpus", "annotations", &in_layer);
        let text = |name: &str| -> Result<Vec<String>, LayerError> {
            Ok(rows
                .opt_text(name)?
                .into_iter()
                .map(Option::unwrap_or_default)
                .collect())
        };
        let number = |name: &str| -> Result<Vec<u64>, LayerError> {
            Ok(rows
                .opt_u64(name)?
                .into_iter()
                .map(Option::unwrap_or_default)
                .collect())
        };
        let document = text(ANNOTATION_COL_DOCUMENT)?;
        let span_start = number(ANNOTATION_COL_SPAN_START)?;
        let span_end = number(ANNOTATION_COL_SPAN_END)?;
        let span_unit = text(ANNOTATION_COL_SPAN_UNIT)?;
        let annotator = text(ANNOTATION_COL_ANNOTATOR)?;
        let guideline = text(ANNOTATION_COL_GUIDELINE_VERSION)?;
        let derivation = text(ANNOTATION_COL_DERIVATION)?;
        let raw = text(ANNOTATION_COL_VALUE)?;
        let mut keep = Vec::new();
        let mut refuse = Vec::new();
        let mut grounds = Vec::new();
        let mut sorts = Vec::with_capacity(raw.len());
        for (at, value) in raw.iter().enumerate() {
            match rules.judge(value) {
                Ok(sort) => {
                    keep.push(at);
                    sorts.push(sort);
                }
                Err(reason) => {
                    refuse.push(at);
                    grounds.push(reason.to_string());
                    sorts.push(reason.sort());
                }
            }
        }

        // The Valuation, as the Model's Form reads it: the sorts the layer realizes.
        let schema = form.schema();
        let realized = schema.realized_from(|attribute| {
            (attribute == LAYER_VALUE)
                .then(|| sorts.iter().map(|sort| (*sort).to_owned()).collect())
        });
        let violations = schema.violations_of(&realized);

        let pick = |rows: &[usize]| {
            let strings = |values: &[String]| -> Vec<String> {
                rows.iter().map(|&at| values[at].clone()).collect()
            };
            Table::new("corpus")
                .text(ANNOTATION_COL_DOCUMENT, strings(&document))
                .u64(
                    ANNOTATION_COL_SPAN_START,
                    rows.iter().map(|&at| span_start[at]).collect(),
                )
                .u64(
                    ANNOTATION_COL_SPAN_END,
                    rows.iter().map(|&at| span_end[at]).collect(),
                )
                .text(ANNOTATION_COL_SPAN_UNIT, strings(&span_unit))
                .text(ANNOTATION_COL_ANNOTATOR, strings(&annotator))
                .text(ANNOTATION_COL_GUIDELINE_VERSION, strings(&guideline))
                .text(ANNOTATION_COL_DERIVATION, strings(&derivation))
                .text("raw_value", strings(&raw))
                .text(LAYER_VALUE, rows.iter().map(|&at| sorts[at]))
        };
        let accepted = pick(&keep).build_base()?;
        let refused = pick(&refuse).text("ground", grounds).build_base()?;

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
