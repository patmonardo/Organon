//! Preserve earlier Model labels during replay. The pairs are the spellings
//! stored in model_spec and JSON. Only LanguageModule classifies new products.

use super::ModelKind;
use serde::{Deserialize, Serialize};

const LABELS: &[(&str, &str)] = &[
    ("tagger", "Tagger"),
    ("parser", "Parser"),
    ("segmenter", "Segmenter"),
    ("language_model", "LanguageModel"),
    ("semantic", "Semantic"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct Kind(#[serde(skip)] &'static str, &'static str);

impl Kind {
    pub(crate) fn frame_name(self) -> &'static str {
        self.0
    }
}

pub(super) fn parse_kind(name: &str) -> Option<ModelKind> {
    LABELS
        .iter()
        .find(|(frame, _)| *frame == name)
        .map(|&(frame, json)| ModelKind::Legacy(Kind(frame, json)))
}

impl<'de> Deserialize<'de> for Kind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let name = String::deserialize(deserializer)?;
        LABELS
            .iter()
            .find(|(_, json)| *json == name)
            .map(|&(frame, json)| Kind(frame, json))
            .ok_or_else(|| serde::de::Error::custom("unknown stored Model kind"))
    }
}
