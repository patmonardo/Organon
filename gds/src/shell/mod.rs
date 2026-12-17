//! GDS Shell protocol: the internal language of the GDS kernel.
//!
//! The shell is the protocol layer over the curated DSL vocabulary and the
//! language in which the kernel coordinates pipeline execution. Within a
//! TaskFrame stage it runs Components through Eval and reports each call to
//! the Task ledger. It keeps the immediate DataFrame register and mediated
//! Dataset register visible at the same time: DataFrame supplies the Polars
//! body, while Dataset expands the same moments through framework metadata and
//! ProgramFeatures.

mod analytics;
mod component;
mod core;
mod evaluator;
mod graph;
mod help;
mod moments;
mod oculus;
pub mod pipeline;
mod plan;
mod program;
mod schema;
mod script;
mod sml;
pub(crate) use sml::OUTPUT as SML_OUTPUT;
pub mod workbench;

pub use crate::dsl::*;

pub use analytics::FrameAnalysis;
pub use component::{ShellComponent, ShellComponentKind};
pub use core::{
    GdsShell, ShellCapabilityBand, ShellCapabilityMap, ShellCapabilityState, ShellCorpusError,
    ShellCorpusReport, ShellDataFrameKnowledge, ShellFeatureMomentKnowledge, ShellLearningReport,
    ShellMemoryEstimate, ShellModelFeaturePlanKnowledge, ShellModelGenesisKnowledge,
    ShellModelGenesisMoment, ShellModelMomentKnowledge, ShellPlanMomentKnowledge,
    ShellPlatformCapability, ShellProjectionTraceValidation, ShellSeed, ShellSemanticCapability,
    ShellSemanticPipelineKnowledge,
};
pub use evaluator::{ShellCallOutput, ShellError, ShellEvaluator, ShellRun};
pub use graph::{
    PipelineGraph, PipelineGraphError, PipelineIntension, PipelineNode, PipelineObject,
};
pub use help::{ShellFold, ShellHelp, ShellHelpEntry, ShellMomentKind, ShellVocabKind};
pub use moments::{ShellAddress, ShellAlgebra, ShellMoment, ShellPipeline, ShellRegister};
pub use oculus::OculusPipeline;
pub use pipeline::{
    ShellGdslReturn, ShellPipelineDescriptor, ShellPipelineFacade, ShellPipelineKind,
};
pub use plan::{ShellCall, ShellCallBuilder, ShellPlan, ShellPlanError};
pub use program::ShellProgram;
pub use schema::ShellSchema;
pub use script::{ShellScript, ShellScriptError, ShellScriptMode, ShellScriptResult};
pub use workbench::*;
