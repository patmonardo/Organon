//! A Model's identity across judgments. See [`ModelSpec::discriminator`]
//! for the declaration that binds this identity to a Form and a Seed.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ModelId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModelKind {
    FeatureModel,
    Composite,
    Custom(String),
    /// Retain the original spelling when reading and replaying older Models.
    #[doc(hidden)]
    #[serde(untagged)]
    Legacy(super::legacy::Kind),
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

/// Stored Model header. The representation fields describe the interface.
/// The Form and Seed remain with their owners and are borrowed for judgment.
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
