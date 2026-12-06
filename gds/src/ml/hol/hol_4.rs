//! H4 datatype information, computation, and proof management.

pub mod basic_provers;
pub mod boss;
pub mod compute;
pub mod drule;
pub mod feedback;
pub mod induction;
pub mod manager;
pub mod proof_manager;

pub use compute::ComputationSet;
pub use feedback::{
    ComputeEvent, ComputeScope, Feedback, FeedbackEvent, HistoryDirection, OperationScope,
    ProofEvent, ProofOperation, Reduction, SimpEvent,
};
pub use manager::Manager;
pub use proof_manager::{ProofSession, ProofStep};

pub use super::hol_0::OptionDatatype;
