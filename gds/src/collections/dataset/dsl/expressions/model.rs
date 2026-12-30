//! Declarative expressions for the MetaFrame Model specification.

use crate::collections::dataset::model::{ModelId, ModelKind, ModelSpec, ModelView};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelExpr {
    Id(ModelId),
    Kind(ModelKind),
    View(ModelView),
    Spec(ModelSpec),
}

impl ModelExpr {
    pub fn id(id: impl Into<String>) -> Self {
        Self::Id(ModelId(id.into()))
    }

    pub fn kind(kind: ModelKind) -> Self {
        Self::Kind(kind)
    }

    pub fn view(view: ModelView) -> Self {
        Self::View(view)
    }

    pub fn spec(spec: ModelSpec) -> Self {
        Self::Spec(spec)
    }
}
