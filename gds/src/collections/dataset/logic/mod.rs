//! `logic` — the Logic of the LogicFrame: the system through which Language modules determine one
//! another ([`system`]), and the formulas and manifests it gathers.
//!
//! The LogicFrame itself (`Corpus`, `LanguageModel`, and `Formula` as the
//! returned Dataset end-view) lives beside the other Frames in
//! [`crate::collections::dataset::logic_frame`]; this module holds the Logic
//! member of its triad.
//!
pub mod formula;
mod frames;
mod manifest;
pub mod system;

pub use formula::*;
pub use frames::*;
pub use manifest::*;
pub use system::{Logic, LogicAdmission, ModuleRefusal, ModuleRefusalReason, PortTyping};
