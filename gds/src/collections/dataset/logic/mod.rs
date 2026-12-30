//! `logic` — the Logic of the LogicFrame: the system through which Language modules determine one
//! another ([`system`]), and the formulas and manifests it gathers.
//!
//! The LogicFrame itself (the Dyad and the triad `<Corpus, Language, Logic>`) lives beside the other
//! Frames in [`crate::collections::dataset::logic_frame`]; this module holds the Logic member of its
//! triad.

pub mod component;
pub mod concept;
pub mod judgment;
pub mod syllogism;
mod frames;

pub mod consequence;
pub mod counterfactual;
pub mod formula;
pub mod manifest;
pub mod system;

pub use component::*;
pub use consequence::*;
pub use counterfactual::*;
pub use formula::*;
pub use frames::*;
pub use manifest::*;
pub use system::*;
