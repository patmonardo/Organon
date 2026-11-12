//! `logic` — the semantic forms and manifests the LogicFrame gathers.
//!
//! The LogicFrame itself (`Corpus`, `LanguageModel`, and `Formula` as the
//! returned Dataset end-view) lives beside the other Frames in
//! [`crate::collections::dataset::logic_frame`]; this module holds the Logic
//! member of its triad.
//!
pub mod formula;
mod frames;
mod manifest;

pub use formula::*;
pub use frames::*;
pub use manifest::*;
