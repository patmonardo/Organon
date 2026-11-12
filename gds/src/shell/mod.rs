//! GDS Shell protocol: the internal language of the GDS kernel.
//!
//! The shell is the protocol layer over the curated DSL vocabulary and the
//! language in which the kernel coordinates pipeline execution. It keeps the
//! immediate DataFrame register and mediated Dataset register visible at the
//! same time: DataFrame supplies the Polars body, while Dataset expands the same
//! moments through framework metadata and ProgramFeatures.

pub mod components;
mod core;
mod help;
mod moments;
pub mod pipeline;
pub mod procedure;
mod program;
mod schema;
mod script;
pub mod workbench;

pub use crate::dsl::*;

pub use components::{
    builtin_component, BuiltinComponentRef, BuiltinComponentSuite, ShellBfsCallBuilder,
    ShellComponentCall, ShellComponentCallBuilder, ShellComponentCategory,
    ShellComponentDescriptor, ShellComponentExecutionKind, ShellComponentId, ShellComponentMode,
    ShellComponentPlan, ShellComponentPlanError, ShellComponentSuiteError,
    ShellDijkstraCallBuilder, ALGORITHM_BUILTINS, PIPELINE_BUILTINS, STORE_API_BUILTINS,
};
pub use core::{
    GdsShell, ShellCapabilityBand, ShellCapabilityMap, ShellCapabilityState, ShellCorpusError,
    ShellCorpusReport, ShellDataFrameKnowledge, ShellFeatureMomentKnowledge, ShellLearningReport,
    ShellMemoryEstimate, ShellModelFeaturePlanKnowledge, ShellModelGenesisKnowledge,
    ShellModelGenesisMoment, ShellModelMomentKnowledge, ShellPlanMomentKnowledge,
    ShellPlatformCapability, ShellProjectionTraceValidation, ShellSeed, ShellSemanticCapability,
    ShellSemanticPipelineKnowledge,
};
pub use help::{ShellFold, ShellHelp, ShellHelpEntry, ShellMomentKind, ShellVocabKind};
pub use moments::{ShellAddress, ShellAlgebra, ShellMoment, ShellPipeline, ShellRegister};
pub use pipeline::{
    ShellGdslReturn, ShellPipelineDescriptor, ShellPipelineFacade, ShellPipelineKind,
};
pub use procedure::{
    ShellPipelineProcedure, ShellProcedureBinding, ShellProcedureControl,
    ShellProcedureControlDependencies, ShellProcedureError, ShellProcedureEvaluator,
    ShellProcedureInvocation, ShellProcedurePlanBinding, ShellProcedurePlanResult,
    ShellProcedureResult, ShellProcedureRuntime,
};
pub use program::ShellProgram;
pub use schema::ShellSchema;
pub use script::{ShellScript, ShellScriptError, ShellScriptMode, ShellScriptResult};
pub use workbench::*;
