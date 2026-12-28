//! `logic_frame`: the LogicFrame, the root of the Subject Frames. Module wiring only; the Frame is in [`logic`].

mod form;
mod logic;
mod inspection;

pub(crate) use form::form_from_module;
pub use logic::*;
