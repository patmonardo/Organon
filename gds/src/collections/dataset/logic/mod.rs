//! `logic` — the Logic of the LogicFrame: the system through which Language modules determine one
//! another ([`system`]), and the formulas and manifests it gathers.
//!
//! The LogicFrame itself (the Dyad and the triad `<Corpus, Language, Logic>`) lives beside the other
//! Frames in [`crate::collections::dataset::logic_frame`]; this module holds the Logic member of its
//! triad.
pub mod consequence;
mod counterfactual;
pub mod formula;
mod component;
mod frames;
mod manifest;
pub mod system;

pub use consequence::{Calculus, ConsequenceError, FirstOrder, LayerToken, ProofTrace, Replay};
pub use counterfactual::{
    CounterfactualError, CounterfactualJudgment, CounterfactualWitness, CounterfactualWorld,
};
pub use component::{Logic, StructureRefusal};
pub use formula::*;
pub use frames::LogicFrames;
pub use manifest::*;
pub use system::{LogicAdmission, ModuleRefusal, ModuleRefusalReason, PortTyping};
