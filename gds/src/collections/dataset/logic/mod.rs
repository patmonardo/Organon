//! `logic` — the Logic of the LogicFrame: the system through which Language modules determine one
//! another ([`system`]), and the formulas and manifests it gathers.
//!
//! The LogicFrame itself (the Dyad and the triad `<Corpus, Language, Logic>`) lives beside the other
//! Frames in [`crate::collections::dataset::logic_frame`]; this module holds the Logic member of its
//! triad.
pub mod consequence;
pub mod formula;
mod frames;
mod manifest;
pub mod system;

pub use consequence::{Calculus, ConsequenceError, FirstOrder, LayerToken, ProofTrace, Replay};
pub use formula::*;
pub use frames::LogicFrames;
pub use manifest::*;
pub use system::{Logic, LogicAdmission, ModuleRefusal, ModuleRefusalReason, PortTyping};
