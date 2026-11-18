//! Corpus module wiring.
//!
//! Keep this module root thin: activate corpus subfeatures and re-export the
//! public corpus surface from `component`.

pub mod annotation;
mod component;
pub mod document;
pub mod frames;
pub mod layer;
mod manifest;
pub mod source;

pub use annotation::*;
pub use component::*;
/// Compatibility path for callers that imported `corpus::core`.
pub mod core {
    pub use super::component::*;
}
pub use document::*;
pub use frames::CorpusFrames;
pub use layer::{LayerError, LayerForm, LayerFormRecord, LayerValuation, ValueReading};
pub use manifest::*;
pub use source::*;
