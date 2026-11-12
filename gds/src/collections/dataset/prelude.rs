//! Dataset prelude: curated, stable exports for users of the dataset DSL.
//!
//! This module intentionally keeps the public surface small and opinionated.
//! Import with:
//!
//! ```rust
//! use gds::collections::dataset::prelude::*;
//! ```

// Core SDK and Concept-return types
pub use crate::collections::dataset::concept_bus::{
    ConceptCorrelationId, ConceptEnvelope, ConceptJudgment, ConceptReceipt, ConceptRevision,
};
pub use crate::collections::dataset::core::catalog::DatasetCatalog;
pub use crate::collections::dataset::core::dataset::{Dataset, DatasetFrameArtifact, DatasetOrb};
pub use crate::collections::dataset::core::workspace::DatasetSemanticSupportFold;
pub use crate::collections::dataset::corpus::Corpus;
pub use crate::collections::dataset::logic::Formula;
pub use crate::collections::dataset::logic_frame::{LogicError, LogicFrame, SemanticFrame};
pub use crate::collections::dataset::oculus::{
    OculusDataFrameMediation, OculusEvaluation, OculusHandle,
};
pub use crate::collections::dataset::{DatasetArtifactKind, DatasetArtifactProfile};

// Language fold: LanguageModel and statistical LM helpers
pub use crate::collections::dataset::language::{
    AbsoluteDiscountingInterpolated, KneserNeyInterpolated, LanguageModel, Laplace, Lidstone,
    LmBase, LmError, NgramCounter, StupidBackoff, Vocabulary, WittenBellInterpolated, MLE,
};

// Essence middle: Model:Feature::Plan
pub use crate::collections::dataset::plan::{EvalMode, Plan, PlanEnv, PlanError, PlanSource, Step};

pub use crate::collections::dataset::feature::{
    Feature, FeatureExpr, FeatureExprNs, FeatureNamespace, FeatureSpace, FeatureView,
};

pub use crate::collections::dataset::model::exec::{
    execute_essence, execute_feature, execute_marked, ExecutedFeature, Execution, ExecutionAction,
};
pub use crate::collections::dataset::model::image::{
    realize_from_essence, realize_image, ImageOptions,
};
pub use crate::collections::dataset::model::prep::{
    prepare_model, FeatureMark, MarkRequirement, MarkedFeature, Modality, ModelEssence,
    ModelPrepExt, PreparationError, PreparationReport, PreparationStep,
};
pub use crate::collections::dataset::model::{
    Model, ModelAttributeUpdate, ModelContext, ModelDelta, ModelId, ModelKind, ModelReport,
    ModelResult, ModelScore, ModelSpec, ModelState, ModelView, NoOpLanguageModel, NoOpParser,
    NoOpTagger,
};
pub use crate::collections::dataset::{ModelNs, PlanNs};

// Metrics
pub use crate::collections::dataset::core::metrics::{BinaryMetrics, MetricError};

pub use crate::collections::dataset::dsl::functions::model::preprocessing::{
    everygrams, ngrams, pad_both_ends, pad_both_ends_default, padded_everygram_pipeline,
    padded_everygrams,
};

// Selector-driven schema views
pub use crate::collections::dataset::core::schema::FeatureSchema;

// Streaming convenience types
pub use crate::collections::dataset::data_frame::streaming::{
    StreamingBatchIter, StreamingDataset,
};

// LanguageModel SubFeatures and value forms (`language::*`).
pub use crate::collections::dataset::language::stem::{Stem, StemKind};
pub use crate::collections::dataset::language::stemmer::{
    IdentityStemmer, LowercaseStemmer, SimpleSuffixStemmer, Stemmer,
};
pub use crate::collections::dataset::language::token::{Token, TokenKind, TokenSpan};
pub use crate::collections::dataset::language::tokenizer::{
    align_token_texts, align_tokens, blankline_tokenize, line_tokenize, regexp_span_tokenize,
    regexp_tokenize, spans_to_relative, string_span_tokenize, wordpunct_tokenize,
    BlanklineTokenizer, CharTokenizer, JsonTokenizer, LineBlankMode, LineTokenizer, MWETokenizer,
    MarkupTokenizer, RegexpTokenizer, SExprTokenizer, SpaceTokenizer, StringSplitTokenizer,
    TabTokenizer, Tokenizer, WhitespaceTokenizer, WordPunctTokenizer,
};

pub use crate::collections::dataset::language::parse::{Parse, ParseForest, ParseKind};
pub use crate::collections::dataset::language::parser::{
    BracketedParser, DependencyParser, FlatParser, JsonParser, MarkupParser, Parser,
};

// Feature structure surface
pub use crate::collections::dataset::feature::featstruct::{
    format_featstruct, parse_featstruct, parse_featvalue, subsumes_featstruct, unify_featstruct,
    FeatBindings, FeatDict, FeatList, FeatPath, FeatPathSegment, FeatReentranceId, FeatStruct,
    FeatStructParseError, FeatStructSet, FeatValue,
};

// Tag surface
pub use crate::collections::dataset::language::tag::Tag;
pub use crate::collections::dataset::language::tag::{str2tuple, tuple2str, untag};

// Tagger surface
pub use crate::collections::dataset::language::tagger::{
    DefaultTagger, LookupTagger, RegexTagger, Tagger, UnigramTagger,
};

// Dataset stdlib resources
pub use crate::collections::dataset::core::stdlib::{
    catalog_resource_tables, data_home, data_home_with, fetch_resource, list_resources,
    normalize_resource_name, normalize_resource_url, resource_dir, split_resource_url,
    BracketedCorpusReader, ConcatenatedCorpusView, CorpusFiles, CorpusReader, CorpusResource,
    DatasetResource, DatasetResourceReport, PlaintextCorpusReader, StreamBackedCorpusView,
    WordListCorpusReader, XmlCorpusReader,
};

// Tree surface (namespace + collection)
pub use crate::collections::dataset::language::tree::{
    format_bracketed, format_pretty, parse_bracketed, pretty_print, MultiParentedIndex,
    MultiParentedNode, MultiParentedTree, MultiParentedValue, ParentedIndex, ParentedNode,
    ParentedTree, ParentedValue, PrettyOptions, ProbabilisticTree, TreeCollection, TreeNamespace,
    TreeParseError, TreeSeries, TreeTraversal,
};

// Tabular DSL matrix: extension traits
pub use crate::collections::dataset::data_frame::expr::ExprDatasetExt;
pub use crate::collections::dataset::data_frame::lazy::LazyFrameDatasetExt;
pub use crate::collections::dataset::data_frame::series::SeriesDatasetExt;
pub use crate::collections::dataset::data_frame::DataFrameDatasetExt;

// Dataset expression namespace
pub use crate::collections::dataset::dsl::namespaces::dataop::DataOpNs;
pub use crate::collections::dataset::dsl::namespaces::dataset::DatasetNs;
pub use crate::collections::dataset::dsl::namespaces::feature::FeatureNs;
pub use crate::collections::dataset::dsl::namespaces::text::TextNs;
pub use crate::collections::dataset::dsl::namespaces::treens::TreeNs;
pub use crate::collections::dataset::{
    is_dataset_namespace_registered, register_corpus_namespace, register_dataset_namespace,
};

// Dataset expression surface (top-level ToolChain vocabulary)
pub use crate::collections::dataset::{
    DataFrameLoweringArtifact, DatasetAspectArtifact, DatasetDataOp, DatasetDataOpExpr,
    DatasetIoExpr, DatasetMetadataExpr, DatasetPipeline, DatasetPipelineArtifacts,
    DatasetProjectionExpr, DatasetProjectionKind, DatasetRegistryExpr, DatasetReportExpr,
    DatasetReportKind, DatasetSource, DatasetToolChain, GdslSourceLoweringError, GenusSpecies,
    LogicalEngineIntent, ModelSpecRef, MvcEngineIntent, SdslSpecification,
};

// Dataset function DSL
pub use crate::collections::dataset::dsl::functions::program::{
    program_appearance, program_concept, program_conclude, program_culminate, program_derive,
    program_emit, program_feature, program_features, program_from, program_identity,
    program_import, program_infer, program_judgment, program_key, program_logogenesis,
    program_mark, program_middle, program_observation, program_principle, program_procedure,
    program_query, program_reflection, program_require, program_retain, program_source,
    program_stage, program_subfeature, program_syllogism, program_unfold, program_unify,
};
pub use crate::collections::dataset::dsl::functions::shell::{
    ds_col, ds_expr, ds_frame, ds_lazy, ds_series,
};
pub use crate::collections::dataset::dsl::functions::{
    dataop_decode, dataop_encode, dataop_input, dataop_output, dataop_transform, io_path, io_url,
    metadata, pipeline, project_corpus, project_graph, project_text, registry, registry_versioned,
    report_profile, report_summary, scan_text_dir, text_decode, text_encode, text_input,
    text_lifecycle, text_output, text_transform,
};

// Registry types
pub use crate::collections::dataset::core::catalog::{
    DatasetArtifact, DatasetMetadata, DatasetRegistry, DatasetSplit,
};

// Expression helpers (low-volume, stable helpers under expressions)
pub use crate::collections::dataset::dsl::expressions::parse::{
    parse_end_expr, parse_field_expr, parse_kind_expr, parse_score_expr, parse_start_expr,
    parse_tree_expr,
};
pub use crate::collections::dataset::dsl::expressions::stem::{
    stem_end_expr, stem_field_expr, stem_kind_expr, stem_start_expr, stem_text_expr,
};
pub use crate::collections::dataset::dsl::expressions::tag::{
    tag_end_expr, tag_field_expr, tag_start_expr, tag_tag_expr, tag_text_expr,
};
pub use crate::collections::dataset::dsl::expressions::text::{
    lowercase_expr, token_count_expr, tokenize_expr,
};
pub use crate::collections::dataset::dsl::expressions::token::{
    token_end_expr, token_field_expr, token_kind_expr, token_start_expr, token_text_expr,
};

// Dataset compiler utility surface
pub use crate::collections::dataset::{
    ontology_image_from_program_features, render_rust_dsl_module, DatasetCompilation,
    DatasetCompilationArtifacts, DatasetCompilationIndex, DatasetNode, DatasetNodeKind,
    DslCodegenOptions, OntologyDataFrameImage, OntologyDataFrameImageTables,
    OntologyImageConstraintRow, OntologyImageFeatureRow, OntologyImageModelRow,
    OntologyImageProvenanceRow, OntologyImageQueryRow, OntologyRuntimeMode,
};
