//! Native execution of ordered bindings and a final GQL query through Polars.
//! Collected queries can retain runtime provenance. Full Operation chaining
//! and the FlowQuery facade remain pending.

pub(super) mod file_load;
mod json_load;
mod metadata;
pub mod provenance;
pub mod runner;
mod write_rows;

pub use metadata::{ColumnKind, ColumnLineage, ColumnReference, RunnerMetadata, StatementInfo};
pub use provenance::{
    CellBindingTrace, CellTrace, LineageReport, Provenance, RowProvenance, RowSegment, RowTrace,
    RuntimeBinding, SubqueryKind, SubqueryTrace, UnwindOccurrence,
};
pub use runner::{BindingOperation, CellWriteTrace, PropertyWriteTrace, Runner, WriteTrace};
pub(super) use write_rows::WriteSnapshot;
pub use write_rows::{WriteInput, WriteProvenance};

#[cfg(test)]
mod file_tests;
#[cfg(test)]
mod frame_tests;
#[cfg(test)]
mod program_tests;
#[cfg(test)]
mod provenance_tests;
