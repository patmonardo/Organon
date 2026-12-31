//! A layer declares a rule for reading a mark and a boundary for what
//! follows from it. A Corpus can supply evidence on either side of that
//! boundary, or none at all.

use super::{Corpus, LayerError, LayerForm, LayerValuation};
use crate::collections::dataset::core::table::Rows;
use std::collections::{BTreeMap, BTreeSet};

/// The rules of one faculty, indexed by the sorts it can admit.
/// Rebuild the index from the Form when its hierarchy changes.
#[derive(Debug)]
pub struct LayerRuleSet<'a> {
    form: &'a LayerForm,
    cases: BTreeSet<String>,
}

impl LayerForm {
    pub fn rules(&self) -> LayerRuleSet<'_> {
        LayerRuleSet {
            form: self,
            cases: self.taxonomy().cases(self.licensed()),
        }
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum LayerRefusal<'v> {
    #[error("`{sort}` is not a sort of the tagset")]
    UnknownSort { sort: &'v str },
    #[error("`{sort}` is a sort of the tagset but not at or below `{licensed}`")]
    OutsideLicense { sort: &'v str, licensed: &'v str },
}

impl<'v> LayerRefusal<'v> {
    pub fn sort(&self) -> &'v str {
        match self {
            Self::UnknownSort { sort } | Self::OutsideLicense { sort, .. } => sort,
        }
    }
}

impl<'a> LayerRuleSet<'a> {
    pub fn form(&self) -> &'a LayerForm {
        self.form
    }

    /// The possibilities of this layer, including the licensed sort itself.
    pub fn cases(&self) -> &BTreeSet<String> {
        &self.cases
    }

    /// Each immediate implication within this layer, from specific to general.
    pub fn implications(&self) -> impl Iterator<Item = (&str, &str)> {
        let hierarchy = self.form.taxonomy().dag();
        self.cases.iter().flat_map(move |sort| {
            hierarchy
                .above(sort)
                .filter(|above| self.cases.contains(*above))
                .map(move |above| (sort.as_str(), above.as_str()))
        })
    }

    /// Read a raw annotation under this Form and judge the resulting sort.
    pub fn judge<'v>(&'v self, value: &'v str) -> Result<&'v str, LayerRefusal<'v>> {
        let sort = self.form.read_sort(value);
        if self.cases.contains(sort) {
            Ok(sort)
        } else if self.form.taxonomy().contains(sort) {
            Err(LayerRefusal::OutsideLicense {
                sort,
                licensed: self.form.licensed(),
            })
        } else {
            Err(LayerRefusal::UnknownSort { sort })
        }
    }
}

/// One rule set per declared layer. A name can have only one reading.
#[derive(Debug)]
pub struct CorpusRuleSet<'a> {
    layers: BTreeMap<&'a str, LayerRuleSet<'a>>,
}

impl<'a> CorpusRuleSet<'a> {
    pub fn new(forms: &'a [LayerForm]) -> Result<Self, LayerError> {
        let mut layers = BTreeMap::new();
        for form in forms {
            if layers.insert(form.layer(), form.rules()).is_some() {
                return Err(LayerError::DuplicateLayer(form.layer().to_owned()));
            }
        }
        Ok(Self { layers })
    }

    pub fn layers(&self) -> impl Iterator<Item = &str> {
        self.layers.keys().copied()
    }

    pub fn layer(&self, name: &str) -> Option<&LayerRuleSet<'a>> {
        self.layers.get(name)
    }

    /// Judge each declared layer even if it has no annotations. Evidence
    /// without a declaration remains visible and receives no verdict.
    pub fn ground(&self, corpus: &Corpus) -> Result<CorpusGroundSet, LayerError> {
        let mut layers = BTreeMap::new();
        for (&name, rules) in &self.layers {
            layers.insert(name.to_owned(), corpus.judge_layer(rules)?);
        }
        let undeclared = Rows::of_base("corpus", "annotations", corpus.annotations())
            .text(super::frames::ANNOTATION_COL_LAYER)?
            .into_iter()
            .filter(|name| !self.layers.contains_key(name.as_str()))
            .collect();
        Ok(CorpusGroundSet { layers, undeclared })
    }
}

/// Each valuation keeps its Form, accepted and refused spans, and stale
/// guidelines. A missing layer and a declared layer without support differ.
#[derive(Debug)]
pub struct CorpusGroundSet {
    layers: BTreeMap<String, LayerValuation>,
    undeclared: BTreeSet<String>,
}

impl CorpusGroundSet {
    pub fn layers(&self) -> impl Iterator<Item = &str> {
        self.layers.keys().map(String::as_str)
    }

    pub fn layer(&self, name: &str) -> Option<&LayerValuation> {
        self.layers.get(name)
    }

    pub fn undeclared(&self) -> &BTreeSet<String> {
        &self.undeclared
    }
}
