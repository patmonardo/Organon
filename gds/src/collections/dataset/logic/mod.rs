//! `logic` — the semantic forms and manifests the LogicFrame gathers.
//!
//! The LogicFrame itself (`Corpus`, `LanguageModel`, and `LogicForm` as the
//! returned Dataset end-view) lives beside the other Frames in
//! [`crate::collections::dataset::logic_frame`]; this module holds the Logic
//! member of its triad.
//!
mod frames;
pub mod logic_form;
mod manifest;

pub use frames::*;
pub use logic_form::*;
pub use manifest::*;
