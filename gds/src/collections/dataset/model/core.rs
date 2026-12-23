//! Neutral Model identity and specification used by MetaFrame.
//!
//! Language-oriented compute adapters live in `runtime.rs`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ModelId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModelKind {
    Tagger,
    Parser,
    Segmenter,
    LanguageModel,
    Semantic,
    FeatureModel,
    Composite,
    Custom(String),
}

/// Declared input or output representation of a model. This is a data contract,
/// not an MVC view or a controller reference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModelView {
    Tokens,
    Tags,
    Parses,
    Trees,
    Features,
    Graph,
    Mixed(Vec<ModelView>),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelSpec {
    pub id: ModelId,
    pub kind: ModelKind,
    pub input: ModelView,
    pub output: ModelView,
    pub description: Option<String>,
}

impl ModelSpec {
    /// A Model over record Features, with the same representation on return.
    pub fn features(id: impl Into<String>) -> Self {
        Self {
            id: ModelId(id.into()),
            kind: ModelKind::FeatureModel,
            input: ModelView::Features,
            output: ModelView::Features,
            description: None,
        }
    }
}
