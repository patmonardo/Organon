//! Model specifications for Dataset authoring.

use crate::collections::dataset::model::{ModelId, ModelKind, ModelSpec, ModelView};

#[derive(Debug, Clone, Default)]
pub struct ModelNs;

impl ModelNs {
    pub fn id(id: impl Into<String>) -> ModelId {
        ModelId(id.into())
    }

    pub fn kind_custom(kind: impl Into<String>) -> ModelKind {
        ModelKind::Custom(kind.into())
    }

    pub fn view_mixed(views: impl IntoIterator<Item = ModelView>) -> ModelView {
        ModelView::Mixed(views.into_iter().collect())
    }

    pub fn spec(
        id: impl Into<String>,
        kind: ModelKind,
        input: ModelView,
        output: ModelView,
    ) -> ModelSpec {
        ModelSpec {
            id: Self::id(id),
            kind,
            input,
            output,
            description: None,
        }
    }

    pub fn described_spec(
        id: impl Into<String>,
        kind: ModelKind,
        input: ModelView,
        output: ModelView,
        description: impl Into<String>,
    ) -> ModelSpec {
        ModelSpec {
            id: Self::id(id),
            kind,
            input,
            output,
            description: Some(description.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_feature_spec_agrees_with_the_model_constructor() {
        let spec = ModelNs::spec(
            "terms",
            ModelKind::FeatureModel,
            ModelView::Features,
            ModelView::Features,
        );
        assert_eq!(spec, ModelSpec::features("terms"));
    }
}
