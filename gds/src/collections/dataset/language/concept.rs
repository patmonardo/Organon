//! Language structure and the document-grounded modules it produces.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::sync::Arc;

use super::module::{CorpusSelection, FeatureJudgment};
use super::{Language, LanguageModule};
use crate::collections::dataset::core::frame::Concept;
use crate::collections::dataset::feature::featstruct::FeatStruct;
use std::collections::BTreeMap;

impl Concept for Language {
    type Driver = super::LanguageFrames;
    type Content<'a> = LanguageContent<'a>;

    fn conceive(&self) -> Self::Content<'_> {
        LanguageContent {
            structures: self.structures(),
            modules: self.modules(),
        }
    }
}

/// All Structures, including those that have yet to yield a module.
#[derive(Clone, Copy)]
pub struct LanguageContent<'a> {
    pub structures: &'a BTreeMap<String, Structure>,
    pub modules: &'a [LanguageModule],
}

/// Structural content and, when realized from a Feature, its document domain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Structure {
    featstruct: Option<FeatStruct>,
    realization: Option<Arc<(FeatureJudgment, CorpusSelection)>>,
}

impl Structure {
    pub fn new(value: FeatStruct) -> Self {
        Self {
            featstruct: Some(value),
            realization: None,
        }
    }

    pub(crate) fn from_realized_feature(
        featstruct: Option<FeatStruct>,
        judgment: FeatureJudgment,
        selection: CorpusSelection,
    ) -> Self {
        Self {
            featstruct,
            realization: Some(Arc::new((judgment, selection))),
        }
    }

    /// Identity covers the structural mark and the *entire* witnessed domain,
    /// independent of any module name or selection made later.
    pub fn id(&self) -> String {
        let bytes = serde_json::to_vec(self).expect("Structure has only string keys");
        format!("{:x}", Sha256::digest(bytes))
    }

    pub fn selection(&self) -> Option<&CorpusSelection> {
        self.realization.as_deref().map(|(_, selection)| selection)
    }

    pub fn featstruct(&self) -> Option<&FeatStruct> {
        self.featstruct.as_ref()
    }

    /// The realized Feature values, indexed by document in the Structure's domain.
    pub fn feature_judgment(&self) -> Option<&FeatureJudgment> {
        self.realization.as_deref().map(|(judgment, _)| judgment)
    }

    pub(crate) fn with_featstruct(&self, value: FeatStruct) -> Self {
        let mut result = self.clone();
        result.featstruct = Some(value);
        result
    }
}
