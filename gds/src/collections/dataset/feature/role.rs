//! Descriptors shared by Corpus annotations and lab valuation.
//!
//!
//! These values describe a named Feature and its role. They do not execute
//! Features or decide MetaFrame admission.

/// A feature's name. Newtype so that name-as-data and name-as-Polars-column
/// can diverge later without a rename.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FeatureName(pub String);

impl FeatureName {
    pub fn new(s: impl Into<String>) -> Self {
        Self(s.into())
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for FeatureName {
    fn from(s: &str) -> Self {
        Self(s.to_owned())
    }
}

impl From<String> for FeatureName {
    fn from(s: String) -> Self {
        Self(s)
    }
}

/// Codomain type of a Feature. Conservative enum: explicit cases for the
/// types the doctrine names, plus a `Custom(String)` escape hatch. Mapping
/// these to concrete Polars dtypes is deferred — that is part of the
/// computation-graph terminology question still open in the doctrine.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum FeatureDType {
    String,
    Int64,
    Float64,
    Bool,
    /// Typed offset range into a `Source` (see `document::Span`).
    Span,
    /// A reference to a `Source` (carried as `ContentHash`).
    Source,
    /// A reference to a `Document` row.
    Document,
    /// A nested `Model`.
    Model,
    /// Anything else, named opaquely.
    Custom(String),
}

impl FeatureDType {
    pub fn name(&self) -> &str {
        match self {
            Self::String => "string",
            Self::Int64 => "int64",
            Self::Float64 => "float64",
            Self::Bool => "bool",
            Self::Span => "span",
            Self::Source => "source",
            Self::Document => "document",
            Self::Model => "model",
            Self::Custom(s) => s.as_str(),
        }
    }
}

/// Scope identifier for a Binder-role Feature (Ch10 discourse referent).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ScopeId(pub String);

impl ScopeId {
    pub fn new(s: impl Into<String>) -> Self {
        Self(s.into())
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Mandatory provenance tuple carried by an Annotation-role Feature.
///
/// Provenance is part of identity. Two Annotations with different
/// `annotator` or `guideline_version` are different Features even if they
/// address the same path with the same codomain.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Provenance {
    pub layer: String,
    pub annotator: String,
    pub guideline_version: String,
    pub derivation: String,
}

impl Provenance {
    pub fn new(
        layer: impl Into<String>,
        annotator: impl Into<String>,
        guideline_version: impl Into<String>,
        derivation: impl Into<String>,
    ) -> Self {
        Self {
            layer: layer.into(),
            annotator: annotator.into(),
            guideline_version: guideline_version.into(),
            derivation: derivation.into(),
        }
    }
}

/// One Feature, four roles. The roles are *projections of one definition*,
/// not four parallel types — see doctrine §"The four roles of a Feature".
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum FeatureRole {
    /// Addresses a Model; codomain is a value or another Model.
    Projection,
    /// Addresses a Model with an unbound, scope-local codomain
    /// (Ch10 discourse referent).
    Binder { scope: ScopeId },
    /// Two paths bound to the same cell (anaphora; AVM coreference).
    Reentrancy { peer: FeatureName },
    /// Addresses a Document; codomain is a value plus mandatory provenance.
    Annotation { provenance: Provenance },
}

impl FeatureRole {
    /// Stable string tag for the role kind (`"projection"`, `"binder"`,
    /// `"reentrancy"`, `"annotation"`).
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Projection => "projection",
            Self::Binder { .. } => "binder",
            Self::Reentrancy { .. } => "reentrancy",
            Self::Annotation { .. } => "annotation",
        }
    }
}

/// Row-shaped descriptor of a Feature: name + codomain + role.
///
/// This is the data form of "what is this Feature." Constructing one does
/// **not** make the Feature evaluable; that is the Plan-backed
/// [`crate::collections::dataset::feature::Feature`]'s job. A descriptor is
/// what a `Model` schema, a `LanguageModel` binding context, or a `Corpus`
/// annotation index needs to talk about Features without executing them.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FeatureDescriptor {
    pub name: FeatureName,
    pub dtype: FeatureDType,
    pub role: FeatureRole,
}

impl FeatureDescriptor {
    pub fn projection(name: impl Into<FeatureName>, dtype: FeatureDType) -> Self {
        Self {
            name: name.into(),
            dtype,
            role: FeatureRole::Projection,
        }
    }

    pub fn binder(name: impl Into<FeatureName>, dtype: FeatureDType, scope: ScopeId) -> Self {
        Self {
            name: name.into(),
            dtype,
            role: FeatureRole::Binder { scope },
        }
    }

    pub fn reentrancy(
        name: impl Into<FeatureName>,
        dtype: FeatureDType,
        peer: FeatureName,
    ) -> Self {
        Self {
            name: name.into(),
            dtype,
            role: FeatureRole::Reentrancy { peer },
        }
    }

    pub fn annotation(
        name: impl Into<FeatureName>,
        dtype: FeatureDType,
        provenance: Provenance,
    ) -> Self {
        Self {
            name: name.into(),
            dtype,
            role: FeatureRole::Annotation { provenance },
        }
    }
}
