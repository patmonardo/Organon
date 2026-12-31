//! The Frame folder: a Dataset persisted as a point.
//!
//! A Dataset is a folder, a "dot". Beside its visible content sits one hidden
//! `.frame/` holding the three Frames, each with its triad:
//!
//! ```text
//! .frame/
//! ├── frame.parquet           manifest: version, and the layout as (level, concept) rows
//! ├── bf/  node/ link/ path/                     <Node, Link, Path>
//! ├── mf/  model/ feature/ plan/                 <Model, Feature, Plan>
//! ├── lf/  corpus/ language/ logic/               <Corpus, Language, Logic>
//! └── history/                instances, fingerprints, and stage images
//! ```
//!
//! A stage is a Frame in the sense of a *vijnana*, the Concept united with its
//! realization, and it leaves a numbered file in each Frame it touches. Its record in
//! `history/` is written last: a stage exists when its record does. The record carries
//! the End:Beginning dyad as fingerprints. The End of a stage is the fingerprint of the
//! appearance it concluded and its Beginning is the fingerprint of the source it
//! started from, and a stage that does not begin where the last one ended is refused,
//! on write and on [`FrameFolder::verify`].
//!
//! The Persistent Model survives the process: [`FrameFolder::resume`] reads back the
//! last stage's Model (schema and evidenced essence) and appearance, and
//! [`Resumed::then`] begins the next stage from them, so an essence one process
//! established constrains the next.
//!
//! The Plan can be restored, not only read. A Feature-based Plan is only names, so its
//! steps serialize completely; the Features' expressions persist inside the lowered
//! plan, and only the Features that were *executed* are there, so a refused Feature
//! leaves no seed. [`FrameFolder::restored`] recovers a stage as something that can run
//! again, [`Resumed::restore`] runs it over new data under the Persistent Model, and
//! [`FrameFolder::replay`] runs the whole stream over a new source.
//!
//! Standalone Component objects use `base.*` files in their owning Frame.
//! [`FrameFolder::collect`] reconstructs one of them without consulting history.

use super::idea::{check_owner, FrameIdea, IMAGE, OCULUS, SEED_HISTORY};
use super::{history::SeedFrames, ImageFrames, MetaFrameMaterialization};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::collections::dataframe::pl::{Column, DataFrame, NamedFrom, PolarsError, Series};
use crate::collections::dataframe::{GDSDataFrame, GDSFrameError, GDSLazyFrame, GDSPlan};
use crate::collections::dataset::base_frame::{gql_ir::AstNode, source_provider::SourceArguments, BaseFrame};
use crate::collections::dataset::corpus::DOCUMENT_COL_FILEID;
use crate::collections::dataset::link::component::Link;
use crate::collections::dataset::node::component::Node;
use crate::collections::dataset::path::component::Path as BasePath;
use crate::collections::dataset::core::frame::{
    strings, u64s, ConceptDriver, ConceptFrames, ConceptPrint, FrameError, Instance,
};
use crate::collections::dataset::core::graph::Graph;
use crate::collections::dataset::corpus::{Corpus, CorpusFrames, LayerForm};
use crate::collections::dataset::feature::featstruct::{
    format_featstruct, FeatStruct,
};
use crate::collections::dataset::feature::{Feature, FeatureFrames, RationalMediatingFrame};
use crate::collections::dataset::lab::compile::OntologyDataFrameImage;
use crate::collections::dataset::language::module::LanguageModule;
use crate::collections::dataset::language::LanguageFrames;
use crate::collections::dataset::logic::{Formula, Logic, LogicFrames, ModuleRefusal, ProofTrace, Replay};
use crate::collections::dataset::logic_frame::{
    lf_fingerprint, replay_proof, LogicFrame, LogicFrameError,
};
use crate::collections::dataset::meta_frame::{MetaFrame, MetaFrameError};
use crate::collections::dataset::plan::prep::{JudgmentInput, FeatStructRequirement, Subject};
use crate::collections::dataset::model::seed::SeedForce;
use crate::collections::dataset::model::seed::{check_seed, one_test, Evidence, SeedCheck, SeedReadError};
use crate::collections::dataset::model::{MeaningSchema, Model, ModelFrames, ModelSpec};
use crate::collections::dataset::plan::{
    Admission, EvalMode, JudgmentReport, Plan, PlanEnv, PlanFrames, PlanSource, PlanSpec,
};
use crate::collections::dataset::Dataset;
use crate::collections::io::parquet;

/// The hidden folder inside a dot.
pub const FRAME_DIR: &str = ".frame";

const VERSION: u32 = 3;

/// Version 3 stores the Component name in the manifest column `concept`.
fn layout_rows() -> Vec<(String, String)> {
    OCULUS.members().into_iter().flat_map(|idea| {
        idea.concept.members().into_iter().map(move |driver| {
            (idea.level.to_owned(), driver.component.to_owned())
        })
    }).collect()
}

#[derive(Debug)]
pub enum FrameFolderError {
    Io(std::io::Error),
    Json(serde_json::Error),
    /// A Polars or frame-level failure, rendered.
    Frame(String),
    /// The manifest is from a layout this code does not know.
    Version {
        found: u32,
    },
    /// A file a stage should have is not there.
    Missing {
        path: PathBuf,
    },
    /// A stage does not begin where the previous one ended.
    Chain {
        stage: usize,
        expected: String,
        found: String,
    },
    /// A stage's appearance no longer matches the fingerprint it was recorded with.
    Tampered {
        stage: usize,
        expected: String,
        found: String,
    },
    /// A Component's frames no longer give the fingerprint they had when the stage was written (they were altered after, even if
    /// they still read as the Component).
    ConceptTampered {
        stage: usize,
        level: String,
        concept: String,
        expected: String,
        found: String,
    },
    /// The source given is not the input a stage's standing of the seed was made over: its fingerprint (or its row count) differs.
    SourceDiffers {
        stage: usize,
        expected: String,
        found: String,
    },
    /// The standing of the seed recomputed over the source is not the standing that was stored.
    StandingDiffers {
        stage: usize,
        reason: String,
    },
    /// There is nothing to resume from.
    NoStages,
    /// A stage's Plan carried raw Polars expressions, which are not persisted as
    /// steps: only a Feature-based Plan can be restored.
    PlanNotRestorable {
        stage: usize,
        steps: Vec<String>,
    },
    /// A stage was run in Preview mode, so replaying it in Fit would differ.
    PreviewStage {
        stage: usize,
    },
    /// A stored proof no longer replays over the stored Corpus: its premises are not what the layer
    /// and tagset now give, or the prover now says otherwise.
    ProofNotHolding {
        stage: usize,
        goal: String,
        reason: String,
    },
    /// A Component's frames could not be made or read back: its own refusal, with its ground.
    Concept(FrameError),
    MetaFrame(MetaFrameError),
    Malformed {
        path: PathBuf,
        reason: String,
    },
}

/// A stored standing of the seed must have been made over the input its stage began from (the Beginning's fingerprint), and in
/// the mode the stage ran in. A standing from some other input would not be this Model's record.
#[cfg(test)]
pub(crate) fn standing_matches_stage(check: &SeedCheck, beginning: &str, mode: Option<&str>) -> Result<(), String> {
    let evidence = check
        .evidence
        .as_ref()
        .ok_or_else(|| "the stored standing of the seed has no evidence".to_string())?;
    evidence_matches_stage(evidence, beginning, mode)
}

fn evidence_matches_stage(evidence: &Evidence, beginning: &str, mode: Option<&str>) -> Result<(), String> {
    if evidence.fingerprint != beginning {
        return Err(format!("the standing of the seed was made over input {}, but the stage began from {beginning}", evidence.fingerprint));
    }
    if evidence.preview != (mode == Some("Preview")) {
        return Err(format!("the standing of the seed says {}, but the stage ran in {}",
            if evidence.preview { "preview" } else { "full" }, mode.unwrap_or("an unrecorded mode")));
    }
    Ok(())
}

impl std::fmt::Display for FrameFolderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(f, "io error: {error}"),
            Self::Json(error) => write!(f, "json error: {error}"),
            Self::Frame(error) => write!(f, "frame error: {error}"),
            Self::Version { found } => {
                write!(f, "unknown .frame version {found} (expected {VERSION})")
            }
            Self::Missing { path } => write!(f, "missing {}", path.display()),
            Self::Chain {
                stage,
                expected,
                found,
            } => write!(
                f,
                "stage {stage} does not begin where the last one ended (its End is {expected}, this Beginning is {found})"
            ),
            Self::Tampered {
                stage,
                expected,
                found,
            } => write!(
                f,
                "stage {stage}'s appearance changed on disk (recorded {expected}, found {found})"
            ),
            Self::SourceDiffers {
                stage,
                expected,
                found,
            } => write!(
                f,
                "stage {stage}: the source is not the input the seed's standing was made over (it saw {expected}, this is {found})"
            ),
            Self::StandingDiffers { stage, reason } => {
                write!(f, "stage {stage}: the seed's standing over this source is not the one stored: {reason}")
            }
            Self::NoStages => write!(f, "the .frame has no stage to resume from"),
            Self::PlanNotRestorable { stage, steps } => write!(
                f,
                "stage {stage}'s Plan has raw-expression steps ({}) and cannot be restored: name a Feature instead",
                steps.join(", ")
            ),
            Self::ConceptTampered {
                stage,
                level,
                concept,
                expected,
                found,
            } => write!(
                f,
                "stage {stage}: the frames of `{level}/{concept}` were written as {expected} but now give {found}"
            ),
            Self::PreviewStage { stage } => {
                write!(f, "stage {stage} ran in Preview mode and cannot be replayed")
            }
            Self::ProofNotHolding {
                stage,
                goal,
                reason,
            } => write!(f, "stage {stage}: the proof of `{goal}` does not replay: {reason}"),
            Self::Concept(error) => write!(f, "{error}"),
            Self::MetaFrame(error) => write!(f, "{error}"),
            Self::Malformed { path, reason } => write!(f, "{}: {reason}", path.display()),
        }
    }
}

impl std::error::Error for FrameFolderError {}

impl From<std::io::Error> for FrameFolderError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<serde_json::Error> for FrameFolderError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

impl From<PolarsError> for FrameFolderError {
    fn from(error: PolarsError) -> Self {
        Self::Frame(error.to_string())
    }
}

impl From<MetaFrameError> for FrameFolderError {
    fn from(error: MetaFrameError) -> Self {
        Self::MetaFrame(error)
    }
}

impl From<FrameError> for FrameFolderError {
    fn from(error: FrameError) -> Self {
        Self::Concept(error)
    }
}

impl From<GDSFrameError> for FrameFolderError {
    fn from(error: GDSFrameError) -> Self {
        Self::Frame(error.to_string())
    }
}

/// One refused Feature, as recorded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefusedEntry {
    pub feature: String,
    pub reason: String,
    pub ground: String,
}

/// A stage's record in `history/`: the vijnana, with the End:Beginning dyad.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageEntry {
    pub stage: usize,
    pub model: String,
    pub plan: Option<String>,
    /// The fingerprint of the source this stage started from.
    pub beginning: String,
    /// The fingerprint of the appearance this stage concluded.
    pub end: String,
    pub rows: usize,
    pub columns: Vec<String>,
    pub admitted: Vec<String>,
    pub refused: Vec<RefusedEntry>,
    /// The essence this stage's doing evidenced, as text.
    pub essence: Option<String>,
    /// `Fit` or `Preview`.
    pub mode: String,
}

/// The `.frame/` folder of a dot.
#[derive(Debug, Clone)]
pub struct FrameFolder {
    frame: PathBuf,
}

/// A saved table with zero rows is still a Page with its column types.
pub enum ComponentTable {
    AbsentComponent,
    OmittedOptionalTable,
    Page { total: usize, base: Box<BaseFrame> },
}

/// A checked, read-only view of a persisted dot. Build it with
/// [`FrameFolder::inspect`], then print it or examine its stages directly.
#[derive(Debug, Clone)]
pub struct FrameInspection {
    pub path: PathBuf,
    pub stages: Vec<InspectedStage>,
}

/// What one saved stage says at its Base, Meta, and optional Logic levels.
#[derive(Debug, Clone)]
pub struct InspectedStage {
    pub record: StageEntry,
    pub instances: Vec<Instance>,
    pub features: FeatureFrames,
    pub logic: Option<StoredLf>,
}

impl std::fmt::Display for FrameInspection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "{} ({} stage(s))", self.path.display(), self.stages.len())?;
        for stage in &self.stages {
            let record = &stage.record;
            writeln!(f, "stage {:04} {} model={} rows={}",
                record.stage, record.mode, record.model, record.rows)?;
            for instance in &stage.instances {
                writeln!(f, "  {} {} -> {}", instance.level, instance.beginning, instance.end)?;
            }
            writeln!(f, "  columns: {}", record.columns.join(", "))?;
            if let Some(essence) = &record.essence {
                writeln!(f, "  essence: {essence}")?;
            }
            for feature in &stage.features.features {
                write!(f, "  feature {} [{}; {}] {}", feature.name,
                    feature.subject, feature.modality, feature.status)?;
                if let Some(mark) = &feature.featstruct {
                    write!(f, " {}", format_featstruct(mark))?;
                }
                writeln!(f)?;
                if let Some(ground) = &feature.ground {
                    writeln!(f, "    ground: {ground}")?;
                }
            }
            for (feature, provider) in stage.features.dependencies.edges() {
                writeln!(f, "  feature edge: {feature} <- {provider}")?;
            }
            if let Some(logic) = &stage.logic {
                writeln!(f, "  corpus: {} document(s), {} layer(s)",
                    logic.corpus.document_count(), logic.layers.len())?;
                for module in logic.logic.modules() {
                    writeln!(f, "  language {} [{}] {}", module.id(),
                        module.kind().as_str(), module.provenance().step)?;
                    writeln!(f, "    derivation: {}", module.provenance().derivation)?;
                    if let Some(judgment) = module.feature_judgment() {
                        let true_rows = judgment.values.values()
                            .filter(|value| value.as_deref() == Some("true")).count();
                        let undetermined = judgment.values.values()
                            .filter(|value| value.is_none()).count();
                        writeln!(f, "    judgment {}: {} true, {} undetermined, {} document(s)",
                            judgment.feature, true_rows, undetermined, judgment.values.len())?;
                        if let Some(rule) = &judgment.inference {
                            writeln!(f, "    inference {}: premise {} on {}={} below {}",
                                judgment.feature, rule.premise_id, rule.attribute,
                                rule.specific, rule.general)?;
                        }
                    }
                }
                for (module, provider) in logic.logic.dag().edges() {
                    writeln!(f, "  logic edge: {module} <- {provider}")?;
                }
                for refusal in &logic.refused {
                    writeln!(f, "  refused module {} [{}]: {}", refusal.module,
                        refusal.reason.as_str(), refusal.ground)?;
                }
                writeln!(f, "  formulas: {}; proof attempts: {}",
                    logic.formulas.len(), logic.proofs.len())?;
            }
        }
        Ok(())
    }
}

impl FrameFolder {
    /// Open the `.frame/` folder of `dot`, laying it out if it is not there yet.
    pub fn open(dot: impl AsRef<Path>) -> Result<Self, FrameFolderError> {
        Self::open_folder(dot.as_ref(), true)
    }

    /// Open a saved Dataset without creating or repairing any part of its layout.
    pub fn open_existing(dot: impl AsRef<Path>) -> Result<Self, FrameFolderError> {
        Self::open_folder(dot.as_ref(), false)
    }

    fn open_folder(dot: &Path, create: bool) -> Result<Self, FrameFolderError> {
        let frame = dot.join(FRAME_DIR);
        let manifest = frame.join("frame.parquet");
        if manifest.exists() {
            let found = parquet::read_table(&manifest)?;
            let versions = u64s(&found, "version")?;
            match versions.first().copied().flatten() {
                Some(value) if value == VERSION as u64 => {},
                Some(value) => return Err(FrameFolderError::Version { found: value as u32 }),
                None => return Err(FrameFolderError::Malformed {
                    path: manifest,
                    reason: "the manifest has no layout version".into(),
                }),
            }
            let (levels, concepts) = (strings(&found, "level")?, strings(&found, "concept")?);
            let stored: Vec<(String, String)> = levels
                .into_iter()
                .zip(concepts)
                .map(|(level, concept)| (level.unwrap_or_default(), concept.unwrap_or_default()))
                .collect();
            if stored != layout_rows() || versions.iter().any(|v| *v != Some(VERSION as u64)) {
                return Err(FrameFolderError::Malformed {
                    path: manifest,
                    reason: "the stored layout does not match its version".into(),
                });
            }
        } else if !create {
            return Err(FrameFolderError::Missing { path: manifest });
        } else {
            let rows = layout_rows();
            for (level, component) in &rows {
                fs::create_dir_all(frame.join(level).join(component))?;
            }
            fs::create_dir_all(frame.join("history").join(IMAGE.component))?;

            let table = DataFrame::new(
                rows.len(),
                vec![
                    Series::new("version".into(), vec![VERSION as u64; rows.len()]).into(),
                    Series::new("level".into(), rows.iter().map(|r| r.0.clone()).collect::<Vec<_>>()).into(),
                    Series::new("concept".into(), rows.iter().map(|r| r.1.clone()).collect::<Vec<_>>()).into(),
                ],
            )?;
            parquet::write_table(&manifest, &GDSDataFrame::new(table))?;
        }
        Ok(Self { frame })
    }

    /// The `.frame/` directory.
    pub fn path(&self) -> &Path {
        &self.frame
    }

    // Standalone Components and numbered history share the Component codecs.
    // Their filenames are disjoint, including indexed Path object tables.
    fn prefix(stage: Option<usize>) -> String {
        match stage {
            Some(index) => format!("{index:04}."),
            None => "base.".into(),
        }
    }

    fn file(&self, frame: &str, folder: &str, stage: impl Into<Option<usize>>, extension: &str) -> PathBuf {
        let stage = stage.into();
        self.frame.join(frame).join(folder).join(format!("{}{extension}", Self::prefix(stage)))
    }

    fn concept_frame_files<D: ConceptDriver>(&self, level: &str, stage: impl Into<Option<usize>>) -> Result<Vec<PathBuf>, FrameFolderError> {
        let stage = stage.into();
        let directory = self.frame.join(level).join(D::COMPONENT);
        if !directory.try_exists()? { return Ok(Vec::new()); }
        let prefix = Self::prefix(stage);
        let mut files = Vec::new();
        for entry in fs::read_dir(directory)? {
            let entry = entry?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.starts_with(&prefix) && name.ends_with(".parquet") { files.push(entry.path()); }
        }
        Ok(files)
    }

    /// A stage's instance record: the Idea's rigid record, written last, so a stage exists when it does.
    fn instance_path(&self, stage: usize) -> PathBuf {
        self.frame.join("history").join(format!("{stage:04}.instance.parquet"))
    }

    /// The fingerprints the stage's Components had when it was written.
    fn concepts_path(&self, stage: usize) -> PathBuf {
        self.frame.join("history").join(format!("{stage:04}.concepts.parquet"))
    }

    /// How many stages have been written.
    pub fn stage_count(&self) -> Result<usize, FrameFolderError> {
        let mut count = 0;
        while self.instance_path(count).exists() {
            count += 1;
        }
        Ok(count)
    }

    /// Write one stage across the Frames. Refused when it does not begin where the
    /// previous stage ended. Its instance record is written last.
    pub fn write_stage(
        &self,
        materialization: &MetaFrameMaterialization,
    ) -> Result<usize, FrameFolderError> {
        self.write_stage_with(materialization, None)
    }

    /// A stage of the Dyad and, when there is one, of the LogicFrame around it, written as one instance: each Driver's Object Frames first
    /// (noting the fingerprint of each), then the fingerprints, then the instance record, last.
    fn write_stage_with(
        &self,
        materialization: &MetaFrameMaterialization,
        logic: Option<&LogicFrame>,
    ) -> Result<usize, FrameFolderError> {
        let stage = self.stage_count()?;
        let mut prints: Vec<ConceptPrint> = Vec::new();
        let record = materialization
            .history()
            .last()
            .expect("a materialization records its own stage");
        if stage > 0 {
            let previous = self.instance_of(stage - 1, "bf")?;
            if previous.end != record.beginning {
                return Err(FrameFolderError::Chain {
                    stage,
                    expected: previous.end,
                    found: record.beginning.clone(),
                });
            }
        }

        // bf: the Base, one Concept with three Components: what appeared, the Features' deferred
        // computation of the source, and the lowered plan that realized it.
        let base = materialization.base();
        prints.push(self.write_concept_files("bf", stage, base.node())?);
        prints.push(self.write_concept_files("bf", stage, base.link())?);
        prints.push(self.write_concept_files("bf", stage, base.path())?);

        // mf: the Concept, Model, Feature and Plan, and the account of the doing.
        prints.push(self.write_concept_files(
            "mf",
            stage,
            &ModelFrames::from_materialization(materialization),
        )?);
        // The Component adapter owns its Object Frames and stage interpretation.
        prints.push(self.write_concept_files(
            "mf", stage, &FeatureFrames::from_materialization(materialization),
        )?);
        prints.push(self.write_concept_files("mf", stage, &PlanFrames::of(materialization.meta_frame().plan()))?);
        fs::create_dir_all(self.frame.join("history").join(SEED_HISTORY.component))?;
        prints.push(self.write_concept_files("history", stage, &SeedFrames::of(materialization))?);
        prints.push(self.write_concept_files("history", stage, &ImageFrames(materialization.image().clone()))?);

        // lf: the Corpus, the Language modules and the Logic, when this stage is a LogicFrame's.
        let mut instances = vec![
            Instance {
                level: "bf".to_string(),
                beginning: record.beginning.clone(),
                end: record.end.clone(),
                mode: Some(format!("{:?}", materialization.mode())),
            },
            Instance {
                level: "mf".to_string(),
                beginning: record.beginning.clone(),
                end: record.end.clone(),
                mode: Some(format!("{:?}", materialization.mode())),
            },
        ];
        if let Some(frame) = logic {
            let lf = |error: LogicFrameError| FrameFolderError::Frame(error.to_string());
            prints.push(self.write_concept_files(
                "lf",
                stage,
                &CorpusFrames::new(frame.corpus().clone(), frame.layers().to_vec()),
            )?);
            prints.push(self.write_concept_files(
                "lf",
                stage,
                frame.language(),
            )?);
            prints.push(self.write_concept_files(
                "lf",
                stage,
                &LogicFrames::of(
                    frame.logic(),
                    frame.refused_modules(),
                    frame.formulas().to_vec(),
                    frame.proofs().to_vec(),
                ),
            )?);
            instances.push(Instance {
                level: "lf".to_string(),
                beginning: frame.lf_beginning().to_string(),
                end: frame.lf_end().map_err(lf)?,
                mode: None,
            });
        }

        // The instance, last: a stage exists when its record does.
        parquet::write_table(&self.concepts_path(stage), &ConceptPrint::to_frame(&prints)?)?;
        parquet::write_table(&self.instance_path(stage), &Instance::to_frame(&instances)?)?;
        Ok(stage)
    }

    fn plan_spec(&self, stage: usize, expected: Option<&str>) -> Result<PlanSpec, FrameFolderError> {
        let plan = self.read_concept::<PlanFrames>("mf", stage)?.into_single()?;
        if expected.is_some_and(|id| id != plan.id) {
            return Err(FrameFolderError::Malformed {
                path: self.file("mf", "model", stage, "model_spec.parquet"),
                reason: format!("Model does not reference the saved PlanSpec `{}`", plan.id),
            });
        }
        Ok(plan)
    }

    /// A stage as a record of what it was: assembled from its instance and its Components' checked Object Frames.
    fn record(&self, stage: usize) -> Result<StageEntry, FrameFolderError> {
        let base = self.instance_of(stage, "bf")?;
        let model = self.read_concept::<ModelFrames>("mf", stage)?.into_single()?;
        let features: FeatureFrames = self.read_concept("mf", stage)?;
        let plan = self.plan_spec(stage, model.plan_id.as_deref())?;
        let appearance = self.read_appearance(stage)?;
        let history: SeedFrames = self.read_concept("history", stage)?;
        let (seed, _) = history.resolve(&model, &features)?;
        Ok(StageEntry {
            stage,
            model: model.spec.id.0.clone(),
            plan: plan.name.clone(),
            beginning: base.beginning,
            end: base.end,
            rows: appearance.row_count(),
            columns: appearance.column_names(),
            admitted: features
                .features
                .iter()
                .filter(|entry| entry.status == "admitted")
                .map(|entry| entry.name.clone())
                .collect(),
            refused: features
                .refusals()
                .into_iter()
                .map(|(feature, reason, ground)| RefusedEntry {
                    feature: feature.to_string(),
                    reason: reason.to_string(),
                    ground: ground.to_string(),
                })
                .collect(),
            essence: history.result.as_ref().or(seed.as_ref()).map(format_featstruct),
            mode: base.mode.unwrap_or_default(),
        })
    }

    /// Every stage's record, oldest first.
    pub fn records(&self) -> Result<Vec<StageEntry>, FrameFolderError> {
        (0..self.stage_count()?).map(|s| self.record(s)).collect()
    }

    /// Verify the saved dot, then read its stage chain for human inspection.
    /// A malformed or altered Frame is returned as an error, not displayed as
    /// though its contents were trusted.
    pub fn inspect(&self) -> Result<FrameInspection, FrameFolderError> {
        self.verify()?;
        let stages = (0..self.stage_count()?)
            .map(|stage| {
                let instances = self.read_instances(stage)?;
                let logic = if instances.iter().any(|instance| instance.level == "lf") {
                    Some(self.read_lf(stage)?)
                } else {
                    None
                };
                Ok(InspectedStage {
                    record: self.record(stage)?,
                    instances,
                    features: self.read_concept("mf", stage)?,
                    logic,
                })
            })
            .collect::<Result<Vec<_>, FrameFolderError>>()?;
        Ok(FrameInspection { path: self.frame.clone(), stages })
    }

    pub fn read_appearance(&self, stage: usize) -> Result<GDSDataFrame, FrameFolderError> {
        Ok(self.read_concept::<Node>("bf", stage)?.into_dataframe())
    }

    /// The refusals of a stage as a DataFrame with `feature`, `reason`, `ground`: the Features that did not appear, from the Feature
    /// Component's frames.
    pub fn read_refusals(&self, stage: usize) -> Result<GDSDataFrame, FrameFolderError> {
        let features: FeatureFrames = self.read_concept("mf", stage)?;
        let refusals = features.refusals();
        let column = |name: &str, values: Vec<String>| Column::new(name.into(), values);
        let frame = DataFrame::new_infer_height(vec![
            column("feature", refusals.iter().map(|r| r.0.to_string()).collect()),
            column("reason", refusals.iter().map(|r| r.1.to_string()).collect()),
            column("ground", refusals.iter().map(|r| r.2.to_string()).collect()),
        ])?;
        Ok(GDSDataFrame::new(frame))
    }

    /// A Component's frames, written for a stage under `<level>/<component>/`, one Parquet file per frame. The stage must already be
    /// written: a Component is persisted *with* a stage. The frames are checked against the Component's schemas as they are made.
    pub fn write_concept<D: ConceptDriver>(
        &self,
        level: &str,
        stage: usize,
        concept: &D,
    ) -> Result<(), FrameFolderError> {
        if stage >= self.stage_count()? {
            return Err(FrameFolderError::Missing {
                path: self.instance_path(stage),
            });
        }
        self.write_concept_files(level, stage, concept).map(|_| ())
    }

    /// The frames of a Component, written under `<level>/<component>/`, with no check that the stage has a record yet: a stage's
    /// own Components are written *before* its record (the record is last, so a stage exists when its record does). Returns the
    /// fingerprint of the frames as written.
    fn write_concept_files<D: ConceptDriver>(
        &self,
        level: &str,
        stage: impl Into<Option<usize>>,
        concept: &D,
    ) -> Result<ConceptPrint, FrameFolderError> {
        let stage = stage.into();
        // Only frames that read back are written: a Component never leaves on disk what it could not read.
        check_owner::<D>(level)?;
        let frames = concept.frames()?;
        for (name, frame) in frames.bases() {
            parquet::write_table(
                &self.file(level, D::COMPONENT, stage, &format!("{name}.parquet")),
                frame.dataframe(),
            )?;
        }
        for schema in D::optional_schemas() {
            let name = schema.name();
            if frames.base(name).is_none() {
                let path = self.file(level, D::COMPONENT, stage, &format!("{name}.parquet"));
                match fs::remove_file(path) {
                    Ok(()) => {}
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                    Err(error) => return Err(error.into()),
                }
            }
        }
        if D::object_frame_index().is_some() {
            let current: Vec<_> = frames.names().map(|name| self.file(level, D::COMPONENT, stage, &format!("{name}.parquet"))).collect();
            for old in self.concept_frame_files::<D>(level, stage)? {
                if !current.contains(&old) { fs::remove_file(old)?; }
            }
        }
        Ok(ConceptPrint {
            level: level.to_string(),
            concept: D::COMPONENT.to_string(),
            fingerprint: frames.fingerprint(),
        })
    }

    /// Reconstruct one Component. For the whole triad use [`super::idea::FrameIdea::read`].
    pub fn read_concept<D: ConceptDriver>(
        &self,
        level: &str,
        stage: usize,
    ) -> Result<D, FrameFolderError> {
        Ok(D::from_frames(&self.concept_frames::<D>(level, stage)?)?)
    }

    /// Run GQL against a saved Component's named graph view.
    pub fn query_concept<D: ConceptDriver>(
        &self,
        level: &str,
        stage: usize,
        view: &str,
        query: AstNode,
        args: Option<&SourceArguments>,
    ) -> Result<BaseFrame, FrameFolderError> {
        Ok(self.concept_frames::<D>(level, stage)?.query::<D>(view, query, args)?)
    }

    /// The frames of a Component as stored: fixed tables and any indexed Object Frames.
    pub fn concept_frames<D: ConceptDriver>(
        &self,
        level: &str,
        stage: usize,
    ) -> Result<ConceptFrames, FrameFolderError> {
        self.component_tables::<D>(level, Some(stage))
    }

    fn component_tables<D: ConceptDriver>(
        &self,
        level: &str,
        stage: Option<usize>,
    ) -> Result<ConceptFrames, FrameFolderError> {
        check_owner::<D>(level)?;
        let mut frames = ConceptFrames::new();
        for schema in D::schemas() {
            let name = schema.name();
            let path = self.file(level, D::COMPONENT, stage, &format!("{name}.parquet"));
            if path.exists() {
                frames = frames.with_base(name, BaseFrame::of(parquet::read_table(&path)?));
                continue;
            }
            return Err(FrameFolderError::Missing { path });
        }
        for schema in D::optional_schemas() {
            let name = schema.name();
            let path = self.file(level, D::COMPONENT, stage, &format!("{name}.parquet"));
            if path.exists() {
                frames = frames.with_base(name, BaseFrame::of(parquet::read_table(&path)?));
            }
        }
        if let Some(index) = D::object_frame_index() {
            let path = self.file(level, D::COMPONENT, stage, &format!("{index}.parquet"));
            if path.exists() {
                frames = frames.with_base(index, BaseFrame::of(parquet::read_table(&path)?));
                for name in D::object_frame_names(&frames)? {
                    let path = self.file(level, D::COMPONENT, stage, &format!("{name}.parquet"));
                    if !path.exists() { return Err(FrameFolderError::Missing { path }); }
                    frames = frames.with_base(name, BaseFrame::of(parquet::read_table(&path)?));
                }
            }
            let current: Vec<_> = frames.names().map(|name| self.file(level, D::COMPONENT, stage, &format!("{name}.parquet"))).collect();
            if self.concept_frame_files::<D>(level, stage)?.iter().any(|stored| !current.contains(stored)) {
                if !path.exists() { return Err(FrameFolderError::Missing { path }); }
                return Err(FrameError::refused(D::COMPONENT, "stored Object Frame is absent from its index").into());
            }
        }
        Ok(frames)
    }

    /// A stage's instances, a row per Frame: where each began and what it concluded as.
    pub fn read_instances(&self, stage: usize) -> Result<Vec<Instance>, FrameFolderError> {
        let path = self.instance_path(stage);
        if !path.exists() {
            return Err(FrameFolderError::Missing { path });
        }
        Ok(Instance::from_frame(&parquet::read_table(&path)?)?)
    }

    fn read_prints(&self, stage: usize) -> Result<Vec<ConceptPrint>, FrameFolderError> {
        let path = self.concepts_path(stage);
        if !path.exists() {
            return Err(FrameFolderError::Missing { path });
        }
        Ok(ConceptPrint::from_frame(&parquet::read_table(&path)?)?)
    }

    /// One Frame's instance at a stage.
    pub(super) fn instance_of(&self, stage: usize, level: &str) -> Result<Instance, FrameFolderError> {
        self.read_instances(stage)?
            .into_iter()
            .find(|instance| instance.level == level)
            .ok_or_else(|| FrameFolderError::Missing {
                path: self.instance_path(stage),
            })
    }

    /// The Corpus a stage worked over, with the Forms of its annotation layers, into `lf/corpus`, as the
    /// frames of [`CorpusFrames`]. The stage must already be written.
    pub fn write_corpus(
        &self,
        stage: usize,
        corpus: &Corpus,
        layers: &[LayerForm],
    ) -> Result<(), FrameFolderError> {
        self.write_concept("lf", stage, &CorpusFrames::new(corpus.clone(), layers.to_vec()))
    }

    /// The Corpus written with a stage.
    pub fn read_corpus(&self, stage: usize) -> Result<Corpus, FrameFolderError> {
        Ok(self.read_concept::<CorpusFrames>("lf", stage)?.corpus)
    }

    /// The Forms of the annotation layers written with a stage, each re-pinned to the guideline it was
    /// stored under: a tagset that no longer gives it is refused.
    pub fn read_layer_forms(&self, stage: usize) -> Result<Vec<LayerForm>, FrameFolderError> {
        Ok(self.read_concept::<CorpusFrames>("lf", stage)?.layers)
    }

    /// A LogicFrame's stage, whole: the stage of its Dyad (as [`FrameFolder::write_stage`]), the Corpus
    /// and the layer Forms in `lf/corpus`, Structures and modules in `lf/language`, and the Logic with
    /// its refusals and the formulas in `lf/logic`, with the `lf` Beginning and End.
    pub fn write_logic_frame(&self, frame: &LogicFrame) -> Result<usize, FrameFolderError> {
        let realized = frame.realized().ok_or_else(|| FrameFolderError::Malformed {
            path: self.frame.clone(),
            reason: "this LogicFrame has no realized stage to write (it was not made by build, open or then)"
                .to_string(),
        })?;
        self.write_stage_with(realized, Some(frame))
    }

    /// What the Logic kept at a stage: its outcome (admitted, edges, refused), the formulas and the proofs, from the Logic Component's
    /// frames. (The stage's `lf` Beginning and End are its instance: [`FrameFolder::read_instances`].)
    pub fn read_logic_record(&self, stage: usize) -> Result<LogicFrames, FrameFolderError> {
        self.read_concept("lf", stage)
    }

    /// The Language modules written with a stage. Each is checked: a module whose content, ports or
    /// provenance no longer give its stored fingerprint is refused.
    pub fn read_modules(&self, stage: usize) -> Result<Vec<LanguageModule>, FrameFolderError> {
        Ok(self.read_concept::<LanguageFrames>("lf", stage)?.into_modules())
    }

    /// Everything a stage kept at the `lf` level, read back and checked: the modules against their
    /// fingerprints, the Logic re-admitted from them against the stored Corpus (its fingerprint must
    /// be the stored one), derived judgments replayed against their originating MetaFrame rows and Form,
    /// and the `lf` End recomputed from the Corpus base, the Logic and the formulas.
    pub fn read_lf(&self, stage: usize) -> Result<StoredLf, FrameFolderError> {
        let record = self.read_logic_record(stage)?;
        let instance = self.instance_of(stage, "lf")?;
        let CorpusFrames { corpus, layers } = self.read_concept("lf", stage)?;
        let language = self.read_concept::<LanguageFrames>("lf", stage)?;
        let path = self.file("lf", "logic", stage, "logic_spec.parquet");
        let malformed = |reason: String| FrameFolderError::Malformed {
            path: path.clone(),
            reason,
        };
        let admission = Logic::evaluate(&corpus, &language)
            .map_err(|error| malformed(error.to_string()))?;
        if admission.logic.spec() != &record.spec {
            return Err(malformed("LogicSpec does not match the stage Corpus".into()));
        }
        self.replay_subsort_judgments(stage, &admission.logic).map_err(malformed)?;
        if admission.logic.fingerprint() != record.logic {
            return Err(malformed(format!(
                "the Logic re-admitted from the stored modules gives {} but {} was stored",
                admission.logic.fingerprint(),
                record.logic
            )));
        }
        // The stored outcome is what admitting the modules gives, not only the same fingerprint.
        let admitted: Vec<String> = admission
            .logic
            .modules()
            .iter()
            .map(|m| m.id().to_string())
            .collect();
        if admitted != record.admitted || admission.logic.dag().edges() != record.edges {
            return Err(malformed(
                "the admitted modules or their edges are not what admitting the stored modules gives".to_string(),
            ));
        }
        let refused: Vec<(String, String, String)> = admission
            .refused
            .iter()
            .map(|r| (r.module.clone(), r.reason.as_str().to_string(), r.ground.clone()))
            .collect();
        if refused != record.refused {
            return Err(malformed(
                "the refused modules are not what admitting the stored modules gives".to_string(),
            ));
        }
        let (formulas, proofs) = (record.formulas.clone(), record.proofs.clone());
        let end = lf_fingerprint(&corpus, &layers, &language, &admission.logic, &formulas, &proofs)
            .map_err(|error| malformed(error.to_string()))?;
        if end != instance.end {
            return Err(FrameFolderError::Tampered {
                stage,
                expected: instance.end,
                found: end,
            });
        }
        Ok(StoredLf {
            beginning: instance.beginning,
            end: instance.end,
            record,
            corpus,
            layers,
            language,
            logic: admission.logic,
            refused: admission.refused,
            formulas,
            proofs,
        })
    }

    /// Recompute each admitted conclusion from its saved premise, the origin
    /// stage's row mark and Form, and that stage's realized rows.
    fn replay_subsort_judgments(&self, stage: usize, logic: &Logic) -> Result<(), String> {
        for module in logic.modules() {
            let Some(judgment) = module.feature_judgment() else { continue };
            let Some(rule) = &judgment.inference else {
                if module.provenance().step.starts_with("infer_subsort:") {
                    return Err(format!("inference `{}` has no typed rule to replay", module.id()));
                }
                continue;
            };
            let fail = |reason: String| format!("inference `{}`: {reason}", module.id());
            let premise = logic.module(&rule.premise_id)
                .ok_or_else(|| fail(format!("premise `{}` is not admitted", rule.premise_id)))?;
            if premise.fingerprint() != rule.premise_fingerprint {
                return Err(fail("premise fingerprint differs".into()));
            }
            let premise_judgment = premise.feature_judgment()
                .ok_or_else(|| fail("premise is not a Feature judgment".into()))?;
            if premise_judgment.model != judgment.model || premise_judgment.stage_end != judgment.stage_end {
                return Err(fail("conclusion names a different Model or origin stage".into()));
            }
            let mut origin = None;
            for index in 0..=stage {
                if self.instance_of(index, "mf").map_err(|e| fail(e.to_string()))?.end == judgment.stage_end {
                    origin = Some(index);
                    break;
                }
            }
            let origin = origin.ok_or_else(|| fail(format!(
                "originating MetaFrame End {} is absent from the saved history", judgment.stage_end)))?;
            let model = self.read_concept::<ModelFrames>("mf", origin).map_err(|e| fail(e.to_string()))?
                .into_single().map_err(|e| fail(e.to_string()))?;
            if model.spec.id.0 != judgment.model {
                return Err(fail("originating Model differs".into()));
            }
            let features: FeatureFrames = self.read_concept("mf", origin).map_err(|e| fail(e.to_string()))?;
            let marked = features.features.iter().find(|entry| entry.name == premise_judgment.feature
                && entry.subject == "row" && entry.status == "admitted")
                .ok_or_else(|| fail("premise has no admitted row mark at its origin".into()))?;
            if marked.featstruct.as_ref().and_then(one_test).as_ref()
                != Some(&(rule.attribute.clone(), rule.specific.clone())) {
                return Err(fail("originating row mark differs from the recorded rule".into()));
            }
            let taxonomy = model.schema.as_ref().and_then(MeaningSchema::taxonomy)
                .ok_or_else(|| fail("originating Model Form has no taxonomy".into()))?;
            if taxonomy.fingerprint().map_err(|e| fail(e.to_string()))? != rule.taxonomy_fingerprint {
                return Err(fail("originating taxonomy fingerprint differs".into()));
            }
            let appearance: Node = self.read_concept("bf", origin).map_err(|e| fail(e.to_string()))?;
            let premise_values = appearance
                .keyed_column(DOCUMENT_COL_FILEID, &premise_judgment.feature)
                .map_err(fail)?;
            if premise_values.values != premise_judgment.values {
                return Err(fail("saved premise differs from the originating Feature column".into()));
            }
            let witnesses = appearance.keyed_column(DOCUMENT_COL_FILEID, &rule.attribute).map_err(fail)?;
            let recomputed = logic.infer_subsort(
                &rule.premise_id, module.id(), &judgment.feature, &rule.attribute,
                &rule.specific, &rule.general, taxonomy, &witnesses.values,
            ).map_err(fail)?;
            if recomputed.fingerprint() != module.fingerprint() {
                return Err(fail("saved conclusion differs from rule replay over the originating rows".into()));
            }
        }
        Ok(())
    }

    /// Resume a LogicFrame from the last stage: the Persistent Model and appearance (as
    /// [`FrameFolder::resume`]) and the `lf` level, read back and checked.
    pub fn resume_logic(&self) -> Result<ResumedLogic, FrameFolderError> {
        let resumed = self.resume()?;
        let lf = self.read_lf(resumed.stage)?;
        Ok(ResumedLogic { resumed, lf })
    }

    /// The dependencies among a stage's Features, as the DAG they were written as.
    pub fn read_dependencies(&self, stage: usize) -> Result<Graph<String>, FrameFolderError> {
        Ok(self.read_concept::<FeatureFrames>("mf", stage)?.dependencies)
    }

    /// The Features' deferred computation of a stage's source, before the Plan.
    pub fn read_lazyframe(&self, stage: usize) -> Result<GDSLazyFrame, FrameFolderError> {
        Ok(self.read_concept::<Link>("bf", stage)?.into_lazyframe())
    }

    fn component_level<D: ConceptDriver>() -> Result<&'static str, FrameError> {
        FrameIdea::of::<D>().map(|idea| idea.level)
            .ok_or_else(|| FrameError::refused(D::COMPONENT, "expected an Oculus Component"))
    }

    /// Save one standalone Component using its own driver. No stage is created.
    pub fn store_component<D: ConceptDriver>(&self, component: &D) -> Result<(), FrameFolderError> {
        self.write_concept_files(Self::component_level::<D>()?, None, component)?;
        Ok(())
    }

    /// Read only this Component's standalone tables and reconstruct its typed object.
    /// Missing tables are errors even if a numbered stage exists.
    pub fn collect<D: ConceptDriver>(&self) -> Result<D, FrameFolderError> {
        let frames = self.component_tables::<D>(Self::component_level::<D>()?, None)?;
        Ok(D::from_frames(&frames)?)
    }

    /// Distinguish an absent standalone Component from a partial or invalid one.
    pub fn collect_optional<D: ConceptDriver>(&self) -> Result<Option<D>, FrameFolderError> {
        if self.concept_frame_files::<D>(Self::component_level::<D>()?, None)?.is_empty() {
            return Ok(None);
        }
        self.collect::<D>().map(Some)
    }

    /// Read one declared standalone table without loading the Component's
    /// other tables or interpreting its stored computation. Use collect::<D>()
    /// for the full object and its cross-table checks.
    pub fn table_page<D: ConceptDriver>(
        &self,
        name: &str,
        offset: usize,
        limit: usize,
    ) -> Result<ComponentTable, FrameFolderError> {
        let level = Self::component_level::<D>()?;
        let (schema, optional) = D::schemas().into_iter().map(|s| (s, false))
            .chain(D::optional_schemas().into_iter().map(|s| (s, true)))
            .find(|(s, _)| s.name() == name)
            .ok_or_else(|| FrameError::refused(D::COMPONENT, format!("unknown table {name}")))?;
        let path = self.file(level, D::COMPONENT, None, &format!("{}.parquet", schema.name()));
        if !path.try_exists()? {
            if self.concept_frame_files::<D>(level, None)?.is_empty() {
                return Ok(ComponentTable::AbsentComponent);
            }
            if optional {
                return Ok(ComponentTable::OmittedOptionalTable);
            }
            return Err(FrameFolderError::Missing { path });
        }
        let (rows, total) = parquet::read_page(&path, offset, limit)?;
        schema.check(&rows).map_err(|ground| FrameError::Schema {
            concept: D::COMPONENT.to_owned(), frame: name.to_owned(), ground,
        })?;
        Ok(ComponentTable::Page { total, base: Box::new(BaseFrame::of(rows)) })
    }

    /// Store a standalone BaseFrame without a Plan round or stage record.
    pub fn store_base(&self, base: &BaseFrame) -> Result<(), FrameFolderError> {
        self.store_component(base.node())?;
        self.store_component(base.link())?;
        self.store_component(base.path())
    }

    /// Reopen the Dataset's standalone BaseFrame without consulting history.
    pub fn load_base(&self) -> Result<BaseFrame, FrameFolderError> {
        Ok(BaseFrame::from_components(
            self.collect::<Node>()?,
            self.collect::<Link>()?,
            self.collect::<BasePath>()?,
        ))
    }

    /// Reconstruct the Base's Node, Link, and Path for a saved stage.
    pub fn read_base(&self, stage: usize) -> Result<BaseFrame, FrameFolderError> {
        Ok(BaseFrame::from_components(
            self.read_concept("bf", stage)?,
            self.read_concept("bf", stage)?,
            self.read_concept("bf", stage)?,
        ))
    }

    /// The lowered Polars plan of a stage, as it was run.
    pub fn read_plan(&self, stage: usize) -> Result<GDSPlan, FrameFolderError> {
        Ok(self.read_concept::<BasePath>("bf", stage)?.into_plan())
    }

    pub fn read_image(&self, stage: usize) -> Result<OntologyDataFrameImage, FrameFolderError> {
        Ok(self.read_concept::<ImageFrames>("history", stage)?.0)
    }

    /// The Persistent Model a stage left: its Model, Form and evidenced essence.
    pub fn read_model(&self, stage: usize) -> Result<Model, FrameFolderError> {
        let model = self.read_concept::<ModelFrames>("mf", stage)?.into_single()?;
        let features: FeatureFrames = self.read_concept("mf", stage)?;
        let history: SeedFrames = self.read_concept("history", stage)?;
        let (seed, seed_force) = history.resolve(&model, &features)?;
        Ok(Model {
            spec: model.spec,
            schema: model.schema,
            essence: history.result.or(seed),
            seed_force,
        })
    }

    /// Recover the same Model–Feature–Plan relations as a live stage. Read
    /// the full proposal set because replay omits refused Features.
    pub fn read_mediation(&self, stage: usize) -> Result<RationalMediatingFrame, FrameFolderError> {
        let model = self.read_concept::<ModelFrames>("mf", stage)?.into_single()?;
        let features: FeatureFrames = self.read_concept("mf", stage)?;
        let plan = self.plan_spec(stage, model.plan_id.as_deref())?;
        model.resolve_seed(&features)?;
        let admission = Admission::from_saved(&features)?;
        let owners: std::collections::BTreeSet<_> = model.features.iter()
            .map(|link| link.feature_id.as_str()).collect();
        let proposals = features.features.into_iter()
            .filter(|entry| owners.contains(entry.feature_id.as_str()))
            .map(|entry| entry.name);
        Ok(RationalMediatingFrame::from_admission(
            &model.spec.id.0, plan.name.as_deref(), proposals, &admission,
        ))
    }

    /// Re-evaluate the saved row judgments, including refusals, without
    /// executing a Feature or restoring a Plan. Use the initial Seed here.
    /// The evidenced result belongs to the next stage.
    pub fn read_judgments(&self, stage: usize) -> Result<JudgmentReport, FrameFolderError> {
        let model = self.read_concept::<ModelFrames>("mf", stage)?.into_single()?;
        let features: FeatureFrames = self.read_concept("mf", stage)?;
        let history: SeedFrames = self.read_concept("history", stage)?;
        let (seed, force) = history.resolve(&model, &features)?;
        let admission = Admission::from_saved(&features)?;
        let appearance = self.read_appearance(stage)?;
        let rows = features.features.iter()
            .filter(|entry| entry.subject == "row")
            .map(|entry| (entry.name.as_str(), entry.featstruct.as_ref()));
        Ok(JudgmentReport::from_evidence(
            seed.as_ref(), force, model.schema.as_ref(), appearance.dataframe(),
            history.seed_input.as_ref(), &admission, rows,
        ))
    }

    /// The standing of the Model's seed against the Model's input, as the stage stored it (`None` if none was recorded; `Err` is the
    /// ground on which the seed could not be read). It carries the evidence it was made over: full or preview, and the fingerprint.
    pub fn read_seed_input(&self, stage: usize) -> Result<Option<Result<SeedCheck, SeedReadError>>, FrameFolderError> {
        Ok(self.read_concept::<SeedFrames>("history", stage)?.seed_input)
    }

    /// Verify a stage's stored standing of the seed against the source it claims to have been made over. The folder keeps only the
    /// fingerprint of the input, not the data, so the caller supplies the source: it must have the row count and (for a preview, its
    /// first rows must have) the fingerprint the standing recorded, and the standing recomputed over it must be the one stored.
    pub fn verify_input_standing(&self, stage: usize, source: &Dataset) -> Result<(), FrameFolderError> {
        let model = self.read_concept::<ModelFrames>("mf", stage)?.into_single()?;
        let missing = |reason: &str| FrameFolderError::Malformed {
            path: self.instance_path(stage),
            reason: reason.to_string(),
        };
        let features = self.read_concept("mf", stage)?;
        let history: SeedFrames = self.read_concept("history", stage)?;
        let (seed, _) = history.resolve(&model, &features)?;
        let (seed, stored) = match (&seed, &history.seed_input) {
            (Some(seed), Some(stored)) => (seed, stored),
            (None, _) => return Err(missing("the Model has no seed, so there is no standing to verify")),
            (_, None) => return Err(missing("no standing of the seed was recorded for this stage")),
        };
        let evidence = match stored {
            Ok(check) => check.evidence.clone().ok_or_else(|| missing("the stored standing has no evidence"))?,
            Err(error) => error.evidence.clone(),
        };
        if source.row_count() != evidence.source_rows {
            return Err(FrameFolderError::SourceDiffers {
                stage,
                expected: format!("a source of {} rows", evidence.source_rows),
                found: format!("a source of {} rows", source.row_count()),
            });
        }
        let seen = if evidence.preview { source.head(evidence.rows_checked) } else { source.clone() };
        let found = seen.table().fingerprint();
        if found != evidence.fingerprint {
            return Err(FrameFolderError::SourceDiffers {
                stage,
                expected: format!("rows fingerprinted {}", evidence.fingerprint),
                found: format!("rows fingerprinted {found}"),
            });
        }
        match stored {
            Err(error) => {
                let again = check_seed(seed, model.schema.as_ref(), seen.table().dataframe(), "input", Some(evidence));
                if again.as_ref().err() != Some(&error.ground) {
                    return Err(FrameFolderError::StandingDiffers {
                        stage,
                        reason: "the seed could not be read when it was stored, and the error now differs".to_string(),
                    });
                }
                Ok(())
            }
            Ok(check) => {
                let again = check_seed(seed, model.schema.as_ref(), seen.table().dataframe(), "input", Some(evidence));
                if again.as_ref() != Ok(check) {
                    return Err(FrameFolderError::StandingDiffers {
                        stage,
                        reason: format!("recomputed {again:?}"),
                    });
                }
                Ok(())
            }
        }
    }

    /// Check the whole folder: every stage has its instance, each Component's frames still give the fingerprint they had when it was
    /// written (and still read as the Component), each appearance still has the fingerprint it was recorded with, every proof still
    /// replays, and every Frame began where its last instance ended.
    pub fn verify(&self) -> Result<(), FrameFolderError> {
        let count = self.stage_count()?;
        let mut previous: Option<Vec<Instance>> = None;
        for index in 0..count {
            let instances = self.read_instances(index)?;
            let find = |level: &str| instances.iter().find(|i| i.level == level);
            let (base, meta) = (find("bf").expect("read_instances has bf"), find("mf").expect("read_instances has mf"));
            if (&meta.beginning, &meta.end) != (&base.beginning, &base.end) {
                return Err(FrameFolderError::Malformed {
                    path: self.instance_path(index),
                    reason: "the MetaFrame's instance is not the Base's: they share one appearance".to_string(),
                });
            }
            // What appeared is still what the stage concluded as.
            let found = self.read_appearance(index)?.fingerprint();
            if found != base.end {
                return Err(FrameFolderError::Tampered {
                    stage: index,
                    expected: base.end.clone(),
                    found,
                });
            }

            // Verify the declared triad of each present Frame, plus its stage image.
            let prints = self.read_prints(index)?;
            let expected: Vec<_> = OCULUS.members().into_iter()
                .filter(|idea| find(idea.level).is_some())
                .flat_map(|idea| idea.concept.members().into_iter().map(move |d| (idea.level, d)))
                .chain([("history", &IMAGE), ("history", &SEED_HISTORY)])
                .collect();
            if prints.len() != expected.len() {
                return Err(FrameFolderError::Malformed {
                    path: self.concepts_path(index),
                    reason: format!("expected {} stage fingerprints, found {}", expected.len(), prints.len()),
                });
            }
            for &(level, driver) in &expected {
                let concept = driver.component;
                let recorded = prints
                    .iter()
                    .find(|p| p.level == level && p.concept == concept)
                    .ok_or_else(|| FrameFolderError::Malformed {
                        path: self.concepts_path(index),
                        reason: format!("no fingerprint was recorded for `{level}/{concept}`"),
                    })?;
                let found = (driver.read)(self, level, index)?.fingerprint();
                if found != recorded.fingerprint {
                    return Err(FrameFolderError::ConceptTampered {
                        stage: index,
                        level: level.to_string(),
                        concept: concept.to_string(),
                        expected: recorded.fingerprint.clone(),
                        found,
                    });
                }
            }
            // The stored standing of the seed was made over the input this stage began from, in the mode it ran in.
            let model = self.read_concept::<ModelFrames>("mf", index)?.into_single()?;
            let features = self.read_concept("mf", index)?;
            let history: SeedFrames = self.read_concept("history", index)?;
            history.resolve(&model, &features)?;
            if let Some(stored) = &history.seed_input {
                let evidence = match stored {
                    Ok(check) => check.evidence.as_ref().ok_or_else(|| FrameFolderError::Malformed {
                        path: self.instance_path(index), reason: "the stored standing of the seed has no evidence".to_string(),
                    })?,
                    Err(error) => &error.evidence,
                };
                evidence_matches_stage(evidence, &meta.beginning, meta.mode.as_deref()).map_err(|reason| FrameFolderError::Malformed {
                    path: self.instance_path(index),
                    reason,
                })?;
            }
            // A Corpus written beside a stage that is not a LogicFrame's is checked too.
            if find("lf").is_none() && self.file("lf", "corpus", index, "layer_forms.parquet").exists() {
                self.read_concept::<CorpusFrames>("lf", index)?;
            }
            // The `lf` level, where the stage has one: everything re-checked, every proof replayed.
            if let Some(lf_instance) = find("lf") {
                let lf = self.read_lf(index)?;
                for proof in &lf.proofs {
                    let not_holding = |reason: String| FrameFolderError::ProofNotHolding {
                        stage: index,
                        goal: proof.goal.clone(),
                        reason,
                    };
                    match replay_proof(&lf.corpus, &lf.layers, proof)
                        .map_err(|error| not_holding(error.to_string()))?
                    {
                        Replay::Holds => {}
                        Replay::Stale { found } => {
                            return Err(not_holding(format!(
                                "it rests on premises {}, not {found}",
                                proof.premises
                            )))
                        }
                        Replay::Differs { proved } => {
                            return Err(not_holding(format!(
                                "it was {}, and is now {}",
                                if proof.proved { "proved" } else { "not proved" },
                                if proved { "proved" } else { "not proved" },
                            )))
                        }
                    }
                }
                // The lf chain: this Beginning is the End the last lf instance concluded.
                if let Some(before) = previous.as_ref().and_then(|p| p.iter().find(|i| i.level == "lf")) {
                    if lf_instance.beginning != before.end {
                        return Err(FrameFolderError::Chain {
                            stage: index,
                            expected: before.end.clone(),
                            found: lf_instance.beginning.clone(),
                        });
                    }
                }
            }
            // The Frame chain: each stage began where the last concluded.
            if let Some(before) = previous.as_ref().and_then(|p| p.iter().find(|i| i.level == "bf")) {
                if base.beginning != before.end {
                    return Err(FrameFolderError::Chain {
                        stage: index,
                        expected: before.end.clone(),
                        found: base.beginning.clone(),
                    });
                }
            }
            previous = Some(instances);
        }
        Ok(())
    }

    /// Resume from the last stage: its Persistent Model and its appearance, the
    /// End that the next stage begins from. Refused if the appearance no longer
    /// matches its recorded fingerprint.
    pub fn resume(&self) -> Result<Resumed, FrameFolderError> {
        let count = self.stage_count()?;
        let Some(last) = count.checked_sub(1) else {
            return Err(FrameFolderError::NoStages);
        };
        let base = self.instance_of(last, "bf")?;
        let appearance = self.read_appearance(last)?;
        let found = appearance.fingerprint();
        if found != base.end {
            return Err(FrameFolderError::Tampered {
                stage: last,
                expected: base.end,
                found,
            });
        }
        Ok(Resumed {
            fit: base.mode.as_deref() == Some("Fit"),
            stage: last,
            model: self.read_model(last)?,
            appearance: Dataset::new(appearance),
            restored: self.restored(last)?,
        })
    }
}

/// The last stage read back from disk: the Persistent Model and the appearance that
/// the next stage begins from, and the stage itself restored so it can run again.
#[derive(Debug, Clone)]
pub struct Resumed {
    fit: bool,
    pub stage: usize,
    pub model: Model,
    pub appearance: Dataset,
    restored: Restored,
}

impl Resumed {
    /// The next MetaFrame, begun from what the folder remembers: its source is the
    /// last appearance, its Model begins from the persisted essence, and it carries
    /// the persisted Form. This is [`MetaFrameMaterialization::then`] across a
    /// process boundary.
    pub fn then(
        &self,
        spec: ModelSpec,
        marks: Vec<JudgmentInput>,
        plan: impl FnOnce(Plan) -> Plan,
    ) -> Result<MetaFrame, MetaFrameError> {
        let source = Plan::from_dataset(self.appearance.clone());
        let next = MetaFrame::build(spec, self.model.essence.clone(), marks, plan(source))?
            .with_seed_force(self.model.seed_force);
        Ok(match &self.model.schema {
            Some(schema) => next.with_schema(schema.clone()),
            None => next,
        })
    }
}

/// What a stage kept at the `lf` level, read back and checked.
#[derive(Debug, Clone)]
pub struct StoredLf {
    /// The `lf` Beginning of the stage, from its instance.
    pub beginning: String,
    /// The `lf` End of the stage, from its instance.
    pub end: String,
    pub record: LogicFrames,
    pub corpus: Corpus,
    pub layers: Vec<LayerForm>,
    /// Structures and all submitted modules, including those refused.
    pub language: LanguageFrames,
    /// What the Logic admitted of them, re-admitted on reading.
    pub logic: Logic,
    pub refused: Vec<ModuleRefusal>,
    pub formulas: Vec<Formula>,
    /// The proofs, each of which can be replayed against the stored Corpus.
    pub proofs: Vec<ProofTrace>,
}

/// A LogicFrame resumed from disk: the Persistent Model and appearance of the last stage, and its
/// `lf` level.
#[derive(Debug, Clone)]
pub struct ResumedLogic {
    pub resumed: Resumed,
    pub lf: StoredLf,
}

impl ResumedLogic {
    /// The same checked return as LogicFrame::form_from_module after reopening a Dataset.
    pub fn form_from_module(&self, id: &str) -> Result<MeaningSchema, LogicFrameError> {
        if !self.resumed.fit {
            return Err(LogicFrameError::FeatureBridge("a complete Fit stage is required".into()));
        }
        let restored = &self.resumed.restored;
        crate::collections::dataset::logic_frame::form_from_module(
            id, &self.lf.logic, &self.lf.corpus, &Node::new(self.resumed.appearance.table().clone()),
            &restored.spec.id.0, restored.schema.as_ref(),
            |name| restored.marks.iter()
                .find(|mark| mark.subject == Subject::Row && mark.feature.name() == Some(name))
                .and_then(|mark| mark.featstruct.as_ref()),
        )
    }

    /// Resume with the Form supplied by a saved, admitted Module.
    pub fn then_from_module(
        &self,
        id: &str,
        spec: ModelSpec,
        marks: Vec<JudgmentInput>,
        plan: impl FnOnce(Plan) -> Plan,
        env: &PlanEnv,
        mode: EvalMode,
    ) -> Result<LogicFrame, LogicFrameError> {
        let form = self.form_from_module(id)?;
        self.advance(self.resumed.then(spec, marks, plan)?.with_schema(form), env, mode)
    }

    /// The next stage, across a process boundary: as [`Resumed::then`] for the Dyad, with the Corpus,
    /// the layer Forms, the modules and the formulas carried and the `lf` Beginning the stored `lf` End.
    pub fn then(
        &self,
        spec: ModelSpec,
        marks: Vec<JudgmentInput>,
        plan: impl FnOnce(Plan) -> Plan,
        env: &PlanEnv,
        mode: EvalMode,
    ) -> Result<LogicFrame, LogicFrameError> {
        self.advance(self.resumed.then(spec, marks, plan)?, env, mode)
    }

    fn advance(&self, next: MetaFrame, env: &PlanEnv, mode: EvalMode) -> Result<LogicFrame, LogicFrameError> {
        Ok(LogicFrame::realize(
            self.lf.corpus.clone(),
            self.lf.layers.clone(),
            self.lf.language.clone(),
            self.lf.formulas.clone(),
            self.lf.end.clone(),
            next,
            env,
            mode,
        )?
        .with_proofs(self.lf.proofs.clone()))
    }
}

/// A stage restored from disk as something that can run again: its Model (spec, Form,
/// seed), the Features that were executed, each with the mark it carried (the seeds),
/// and the steps of its Plan. A refused Feature is not here: it left no seed.
#[derive(Debug, Clone)]
pub struct Restored {
    pub stage: usize,
    pub spec: ModelSpec,
    /// The essence the stage began with.
    pub seed: Option<FeatStruct>,
    pub seed_feature: Option<String>,
    /// What the seed asserts of the rows ([`SeedForce`]).
    pub seed_force: SeedForce,
    pub schema: Option<MeaningSchema>,
    /// The executed Features with their marks, in the order they ran.
    pub marks: Vec<JudgmentInput>,
    pub plan_spec: PlanSpec,
}

impl Restored {
    pub fn features(&self) -> impl Iterator<Item = &Feature> {
        self.marks.iter().map(|mark| &mark.feature)
    }

    /// The kinds of the raw-expression steps the Plan had. They are not persisted as
    /// steps, so the Plan cannot be restored while there are any.
    pub fn unrestorable_steps(&self) -> Vec<String> {
        self.plan_spec.unrestorable()
    }

    fn plan_over(&self, source: Dataset) -> Result<Plan, FrameFolderError> {
        self.plan_spec.bind(PlanSource::value(source)).map_err(|steps| {
            FrameFolderError::PlanNotRestorable { stage: self.stage, steps }
        })
    }

    fn assemble(
        &self,
        seed: Option<FeatStruct>,
        plan: Plan,
    ) -> Result<MetaFrame, FrameFolderError> {
        let meta_frame = MetaFrame::build(self.spec.clone(), seed, self.marks.clone(), plan)?
            .with_seed_force(self.seed_force);
        Ok(match &self.schema {
            Some(schema) => meta_frame.with_schema(schema.clone()),
            None => meta_frame,
        })
    }

    /// The stage as it was: its Model begun from its own seed, its Features, and its
    /// Plan, over `source`. Refused when the Plan had raw-expression steps.
    pub fn build(&self, source: Dataset) -> Result<MetaFrame, FrameFolderError> {
        if let Some(name) = &self.seed_feature {
            let frame = MetaFrame::build_seeded(
                self.spec.clone(), name, self.seed_force, self.marks.clone(), self.plan_over(source)?,
            )?;
            return Ok(match &self.schema {
                Some(form) => frame.with_schema(form.clone()),
                None => frame,
            });
        }
        self.assemble(self.seed.clone(), self.plan_over(source)?)
    }

    /// The Restored Plan over `source`, with the Model begun from `seed` instead: the
    /// Persistent Model carries what the doing evidenced into new data.
    pub fn build_continuing(
        &self,
        source: Dataset,
        seed: Option<FeatStruct>,
    ) -> Result<MetaFrame, FrameFolderError> {
        self.assemble(seed, self.plan_over(source)?)
    }

    /// The restored Model and Features with a Plan of the caller's own, for a stage
    /// whose Plan cannot be restored.
    pub fn build_with(
        &self,
        source: Dataset,
        seed: Option<FeatStruct>,
        plan: impl FnOnce(Plan) -> Plan,
    ) -> Result<MetaFrame, FrameFolderError> {
        self.assemble(seed, plan(Plan::from_dataset(source)))
    }
}

impl FrameFolder {
    /// A stage restored so it can run again. The Features come back from the
    /// persisted lowered plan: each executed Feature's expression is recovered by its
    /// name, so only what was executed returns.
    pub fn restored(&self, stage: usize) -> Result<Restored, FrameFolderError> {
        let model = self.read_concept::<ModelFrames>("mf", stage)?.into_single()?;
        let features: FeatureFrames = self.read_concept("mf", stage)?;
        let plan = self.plan_spec(stage, model.plan_id.as_deref())?;

        let history: SeedFrames = self.read_concept("history", stage)?;
        let (seed, seed_force) = history.resolve(&model, &features)?;
        let seed_feature = model.seed_feature().map(|(name, _)| name.to_owned());
        let added = self.read_plan(stage)?.added_columns();
        let mut marks = Vec::new();
        for record in features.features.into_iter().filter(|r| r.status == "admitted") {
            let expression = added
                .iter()
                .find(|(name, _)| *name == record.name)
                .map(|(_, expr)| expr.clone())
                .ok_or_else(|| FrameFolderError::Malformed {
                    path: self.file("bf", "path", stage, "plan.parquet"),
                    reason: format!(
                        "the lowered plan holds no expression for the executed Feature `{}`",
                        record.name
                    ),
                })?;
            marks.push(JudgmentInput {
                featstruct: record.featstruct,
                requirement: match record.requirement.as_str() {
                    "required" => FeatStructRequirement::Required,
                    _ => FeatStructRequirement::Optional,
                },
                subject: match record.subject.as_str() {
                    "row" => Subject::Row,
                    _ => Subject::Model,
                },
                feature: Feature::additive(record.name, expression).with_id(record.feature_id),
                provenance: None,
            });
        }
        Ok(Restored {
            stage,
            spec: model.spec,
            seed,
            seed_feature,
            seed_force,
            schema: model.schema,
            marks,
            plan_spec: plan,
        })
    }

    /// Run the whole stream again over `source`: each stage restored as it was and run
    /// over the previous stage's new appearance. Replayed over the original source it
    /// reproduces every appearance (the same fingerprints); over a new source it is the
    /// Restored Plan applied to new data. It reproduces what was evidenced, not what was
    /// refused: a refused Feature left no seed, so it does not run.
    pub fn replay(
        &self,
        source: Dataset,
    ) -> Result<Vec<MetaFrameMaterialization>, FrameFolderError> {
        let mut replayed: Vec<MetaFrameMaterialization> = Vec::new();
        for record in self.records()? {
            if record.mode != "Fit" {
                return Err(FrameFolderError::PreviewStage {
                    stage: record.stage,
                });
            }
            let from = match replayed.last() {
                Some(previous) => previous.appearance().clone(),
                None => source.clone(),
            };
            let stage = self
                .restored(record.stage)?
                .build(from)?
                .materialize(&PlanEnv::new(), EvalMode::Fit)?;
            replayed.push(stage);
        }
        Ok(replayed)
    }
}

impl Resumed {
    /// The last stage restored, as it was.
    pub fn restored(&self) -> &Restored {
        &self.restored
    }

    /// The executed Features of the last stage with their marks: the seeds the folder
    /// holds.
    pub fn marks(&self) -> &[JudgmentInput] {
        &self.restored.marks
    }

    /// The Restored Plan over new data, under the Persistent Model: the last stage's
    /// Features and Plan, begun from the essence its doing evidenced and carrying its
    /// Form. Refused when the stage's Plan had raw-expression steps.
    pub fn restore(&self, source: Dataset) -> Result<MetaFrame, FrameFolderError> {
        self.restored
            .build_continuing(source, self.model.essence.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataset::feature::featstruct::parse_featstruct;
    use crate::collections::dataframe::{col, lit};
    use crate::collections::dataset::feature::Feature;
    use crate::collections::dataset::model::builder::FormBuilder;
    use crate::collections::dataset::plan::RefusalReason;
    use crate::collections::dataset::model::{ModelId, ModelKind, ModelView};
    use crate::collections::dataset::plan::{EvalMode, PlanEnv};
    use crate::tbl_def;

    /// A temporary dot, removed when dropped.
    /// Rewrite one stored frame: read it, apply `edit`, write it back. Returns the original, to restore.
    fn edit_frame(
        path: &Path,
        edit: impl FnOnce(&GDSDataFrame) -> GDSDataFrame,
    ) -> GDSDataFrame {
        let original = parquet::read_table(path).expect("the stored frame");
        parquet::write_table(path, &edit(&original)).expect("the edited frame");
        original
    }

    struct Dot(PathBuf);

    impl Dot {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!("gds-frame-{}", uuid::Uuid::new_v4()));
            fs::create_dir_all(&path).expect("dot");
            Self(path)
        }
    }

    impl Drop for Dot {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn spec(id: &str) -> ModelSpec {
        ModelSpec {
            id: ModelId(id.to_string()),
            kind: ModelKind::FeatureModel,
            input: ModelView::Features,
            output: ModelView::Features,
            description: None,
        }
    }

    fn numbers(values: [i64; 3]) -> Dataset {
        Dataset::new(tbl_def!((value: i64 => [values[0], values[1], values[2]])).expect("table"))
    }

    fn parsed(text: &str) -> FeatStruct {
        parse_featstruct(text).expect("featstruct")
    }

    fn additive(name: &str, expr: crate::collections::dataframe::GDSExpr) -> Feature {
        Feature::additive(name, expr)
    }

    fn contingent(name: &str, offset: i64) -> JudgmentInput {
        JudgmentInput::contingent(additive(name, col("value") + lit(offset)))
    }

    fn required(name: &str, offset: i64, mark: &str) -> JudgmentInput {
        JudgmentInput::required(additive(name, col("value") + lit(offset)), parsed(mark))
    }

    fn run(meta_frame: MetaFrame) -> MetaFrameMaterialization {
        meta_frame
            .materialize(&PlanEnv::new(), EvalMode::Fit)
            .expect("materialized")
    }

    fn form() -> MeaningSchema {
        MeaningSchema::new().atoms("num", ["sg", "pl"])
    }

    #[test]
    fn a_named_seed_reopens_and_replays_from_its_own_feature() {
        let dot = Dot::new();
        let input = numbers([1, 2, 3]);
        let mark = parsed("[num='sg']");
        let mut second = required("second", 2, "[num='sg']");
        second.feature = second.feature.with_id("number:second");
        let frames = MetaFrame::build_seeded(
            spec("numbers"), "number:second", SeedForce::Focus,
            vec![required("first", 1, "[num='sg']"), second],
            Plan::from_dataset(input.clone()),
        ).unwrap().with_schema(form());
        let stage = run(frames);
        FrameFolder::open(&dot.0).unwrap().write_stage(&stage).unwrap();
        let folder = FrameFolder::open_existing(&dot.0).unwrap();
        folder.verify().unwrap();
        let model = folder.read_concept::<ModelFrames>("mf", 0).unwrap().into_single().unwrap();
        let mut features = folder.read_concept::<FeatureFrames>("mf", 0).unwrap();
        assert_eq!(model.seed_feature(), Some(("number:second", SeedForce::Focus)));
        assert!(std::ptr::eq(model.resolve_seed(&features).unwrap().unwrap(),
            features.features[1].featstruct.as_ref().unwrap()));
        use crate::collections::dataset::{
            base_frame::statement::Statement,
            dsl::functions::graph::{matching, node, outgoing},
        };
        let query = crate::gql_return!(matching(node("m").with_label("Model"), [
            outgoing("r", node("f").with_label("Feature")).with_type("SEED"),
        ]); f.name as feature, r.force as force);
        let found = Statement::new(query, stage.typed_stage_sources().unwrap())
            .run_base(None, None).unwrap();
        let rows = crate::collections::dataset::core::table::Rows::of_base("model", "seed", &found);
        assert_eq!(rows.text("feature").unwrap(), ["second"]);
        assert_eq!(rows.text("force").unwrap(), ["focus"]);

        let history: SeedFrames = folder.read_concept("history", 0).unwrap();
        assert!(history.carried.is_none() && history.result.is_none());
        assert_eq!(folder.read_model(0).unwrap().essence, Some(mark.clone()));
        let replay = folder.restored(0).unwrap().build(input).unwrap();
        assert_eq!(replay.essence().seed_feature.as_deref(), Some("number:second"));
        assert_eq!(run(replay).base().fingerprint(), stage.base().fingerprint());

        features.features[1].featstruct = Some(parsed("[num='invalid']"));
        assert!(model.resolve_seed(&features).is_err());
        features.features[1].featstruct = None;
        assert!(model.resolve_seed(&features).is_err());
        features.features.pop();
        assert!(model.resolve_seed(&features).is_err());
    }

    #[test]
    fn a_seed_must_name_a_feature_with_a_licensed_mark() {
        let build = |name: &str| MetaFrame::build_seeded(
            spec("numbers"), name, SeedForce::Focus,
            vec![contingent("unmarked", 1), required("marked", 2, "[num='invalid']")],
            Plan::from_dataset(numbers([1, 2, 3])),
        );
        for name in ["missing", "unmarked"] {
            assert!(matches!(build(name), Err(MetaFrameError::InvalidSeed { .. })));
        }
        let frame = build("marked").unwrap().with_schema(form());
        assert!(matches!(frame.materialize(&PlanEnv::new(), EvalMode::Fit),
            Err(MetaFrameError::InvalidSeed { .. })));
    }

    #[test]
    fn saved_subsort_inference_replays_and_refuses_a_false_conclusion() {
        let corpus = Corpus::from_texts(&["dog", "cat", "dog"]).unwrap();
        let mut builder = FormBuilder::new();
        builder.root_sort("animal").unwrap();
        builder.sort_under("mammal", "animal").unwrap();
        builder.sort_under("dog", "mammal").unwrap();
        builder.sort_under("cat", "mammal").unwrap();
        builder.license_sort("text", "animal").unwrap();
        let form = builder.build().unwrap();
        let taxonomy_fingerprint = form.taxonomy().unwrap().fingerprint().unwrap();
        let mark = JudgmentInput::optional(additive("is_dog", col("text").eq(lit("dog"))), parsed("[text='dog']"))
            .of_each_row();
        let meta = MetaFrame::build(spec("model:animals"), None, vec![mark],
            Plan::from_dataset(corpus.dataset().clone())).unwrap().with_schema(form);
        let mut frame = LogicFrame::open(corpus, meta, &PlanEnv::new(), EvalMode::Fit).unwrap();
        let premise = frame.structure_from_feature("is_dog").map(|structure| structure.module("dogs").expect("realized Structure produces a module")).unwrap();
        frame.admit_modules(vec![premise.clone()]).unwrap();
        let derived = frame.infer_feature_subsort("dogs", "mammal", "mammals", "is_mammal").unwrap();
        frame.admit_modules(vec![premise.clone(), derived.clone()]).unwrap();

        let valid_dot = Dot::new();
        let valid = FrameFolder::open(&valid_dot.0).unwrap();
        valid.write_logic_frame(&frame).unwrap();
        valid.verify().expect("saved rule and row evidence replay");
        assert_eq!(valid.read_lf(0).unwrap().logic.module("mammals").unwrap().fingerprint(), derived.fingerprint());
        assert!(valid.inspect().unwrap().to_string().contains(
            "inference is_mammal: premise dogs on text=dog below mammal"));
        let carried = valid.resume_logic().unwrap().then(
            spec("model:next"),
            vec![JudgmentInput::contingent(additive("again", col("text").eq(lit("dog"))))],
            |plan| plan, &PlanEnv::new(), EvalMode::Fit,
        ).unwrap();
        valid.write_logic_frame(&carried).unwrap();
        valid.verify().expect("the carried rule replays from its originating stage");

        // Internal fingerprints and ports are consistent; only replay finds the false row.
        let mut false_judgment = derived.feature_judgment().unwrap().clone();
        false_judgment.values.insert("doc/1".into(), Some("true".into()));
        let forged = LanguageModule::from_inferred_judgment("mammals", false_judgment, &premise,
            "text", "dog", "mammal", &taxonomy_fingerprint);
        frame.admit_modules(vec![premise.clone(), forged]).unwrap();
        let false_dot = Dot::new();
        let false_folder = FrameFolder::open(&false_dot.0).unwrap();
        false_folder.write_logic_frame(&frame).unwrap();
        match false_folder.verify() {
            Err(FrameFolderError::Malformed { reason, .. }) =>
                assert!(reason.contains("saved conclusion differs from rule replay"), "{reason}"),
            other => panic!("expected inference replay refusal, got {other:?}"),
        }

        let mut false_premise_judgment = premise.feature_judgment().unwrap().clone();
        false_premise_judgment.values.insert("doc/1".into(), Some("true".into()));
        let forged_premise = LanguageModule::from_feature_judgment("dogs", false_premise_judgment,
            premise.provenance().selection.clone());
        let forged_derived = LanguageModule::from_inferred_judgment("mammals",
            derived.feature_judgment().unwrap().clone(), &forged_premise,
            "text", "dog", "mammal", &taxonomy_fingerprint);
        frame.admit_modules(vec![forged_premise, forged_derived]).unwrap();
        let premise_dot = Dot::new();
        let premise_folder = FrameFolder::open(&premise_dot.0).unwrap();
        premise_folder.write_logic_frame(&frame).unwrap();
        match premise_folder.verify() {
            Err(FrameFolderError::Malformed { reason, .. }) =>
                assert!(reason.contains("saved premise differs from the originating Feature column"), "{reason}"),
            other => panic!("expected premise replay refusal, got {other:?}"),
        }
    }

    #[test]
    fn one_meta_concept_reconstructs_all_three_contributions() {
        use crate::collections::dataset::core::idea::FrameIdea;
        let dot = Dot::new();
        let folder = FrameFolder::open(&dot.0).unwrap();
        let stage = stage_zero(|plan| plan, [1, 2, 3]);
        folder.write_stage(&stage).unwrap();
        let reopened = FrameFolder::open(&dot.0).unwrap();
        let idea = FrameIdea::of::<FeatureFrames>().unwrap();
        let saved = idea.read(&reopened, 0).unwrap();
        assert_eq!(saved.a.fingerprint(), ModelFrames::from_materialization(&stage).fingerprint().unwrap());
        assert_eq!(saved.u.fingerprint(), FeatureFrames::from_materialization(&stage).fingerprint().unwrap());
        assert_eq!(saved.m.fingerprint(), PlanFrames::of(stage.meta_frame().plan()).fingerprint().unwrap());
        assert!(OCULUS.m.read(&reopened, 0).is_err());
        assert!(matches!(
            reopened.read_concept::<ModelFrames>("bf", 0),
            Err(FrameFolderError::Concept(FrameError::Refused { .. }))
        ));
        let plan = PlanFrames::of(stage.meta_frame().plan());
        assert!(matches!(
            reopened.write_concept("lf", 0, &plan),
            Err(FrameFolderError::Concept(FrameError::Refused { .. }))
        ));
        assert!(!reopened.path().join("lf/plan").exists());
        reopened.verify().unwrap();
        fs::remove_file(reopened.file("mf", "plan", 0, "steps.parquet")).unwrap();
        assert!(matches!(idea.read(&reopened, 0), Err(FrameFolderError::Missing { .. })));
    }

    #[test]
    fn open_lays_out_the_cube_and_is_idempotent() {
        let dot = Dot::new();

        let folder = FrameFolder::open(&dot.0).expect("opened");
        FrameFolder::open(&dot.0).expect("reopened");

        for (level, expected) in [
            ("bf", ["link", "node", "path"]),
            ("mf", ["feature", "model", "plan"]),
            ("lf", ["corpus", "language", "logic"]),
        ] {
            let mut components: Vec<_> = fs::read_dir(folder.path().join(level))
                .unwrap()
                .map(|entry| {
                    let entry = entry.unwrap();
                    assert!(entry.path().is_dir());
                    entry.file_name().into_string().unwrap()
                })
                .collect();
            components.sort();
            assert_eq!(components, expected);
        }
        assert!(folder.path().join("history/image").is_dir());
        assert_eq!(folder.stage_count().expect("count"), 0);

        // Freeze the order and wire names independently of the current declaration.
        assert_eq!(layout_rows(), [
            ("bf", "node"), ("bf", "link"), ("bf", "path"),
            ("mf", "model"), ("mf", "feature"), ("mf", "plan"),
            ("lf", "corpus"), ("lf", "language"), ("lf", "logic"),
        ].map(|(level, component)| (level.to_owned(), component.to_owned())));
        let mut directories: Vec<_> = fs::read_dir(folder.path()).unwrap()
            .map(Result::unwrap)
            .filter(|entry| entry.file_type().unwrap().is_dir())
            .map(|entry| entry.file_name().into_string().unwrap())
            .collect();
        directories.sort();
        assert_eq!(directories, ["bf", "history", "lf", "mf"]);

        // A layout from the future is refused, not silently reused.
        let manifest = folder.path().join("frame.parquet");
        let stored = parquet::read_table(&manifest).expect("manifest");
        let future = stored
            .with_columns(&[crate::collections::dataframe::lit(9).cast(crate::collections::dataframe::pl::DataType::UInt64).alias("version")])
            .expect("edited");
        parquet::write_table(&manifest, &future).expect("manifest");
        assert!(matches!(
            FrameFolder::open(&dot.0),
            Err(FrameFolderError::Version { found: 9 })
        ));
        // And a layout that is not this one is refused too.
        let other = stored.head(1);
        parquet::write_table(&manifest, &other).expect("manifest");
        assert!(matches!(
            FrameFolder::open(&dot.0),
            Err(FrameFolderError::Malformed { .. })
        ));
    }

    #[test]
    fn gql_fed_dyad_replays_from_disk_and_continues_from_its_saved_appearance() {
        use crate::collections::dataset::base_frame::{kg::KnowledgeGraph, statement::Statement};
        use crate::collections::dataset::dsl::functions::graph::{matching, node};
        let dot = Dot::new();
        let expected = {
            let nodes = tbl_def!((id: ["a", "b", "c"]),
                (label: ["Document", "Document", "Document"]),
                (text: ["concept", "judgment", "draft"]),
                (status: ["published", "published", "draft"]))
            .unwrap();
            let graph =
                KnowledgeGraph::new(nodes, KnowledgeGraph::empty().unwrap().links().clone())
                    .unwrap();
            let query = crate::gql_return!(matching(node("d").with_label("Document")
                .with_property("status", lit("published")), []);
                d.id as fileid, d.text as text);
            let input = Statement::new(query, graph.sources())
                .run_base(None, None)
                .unwrap();
            let stage = run(MetaFrame::build(
                spec("saved-gql"),
                None,
                vec![
                    JudgmentInput::contingent(Feature::additive(
                        "chars",
                        col("text").str().len_chars(),
                    )),
                    JudgmentInput::contingent(Feature::additive(
                        "long",
                        col("chars").gt(lit(7u32)),
                    )),
                ],
                Plan::from_base(input)
                    .select_where("long")
                    .project(["fileid", "text", "chars"]),
            )
            .unwrap()
            .with_schema(MeaningSchema::new().atoms("domain", ["text"])));
            let folder = FrameFolder::open(&dot.0).unwrap();
            folder.write_stage(&stage).unwrap();
            folder.verify().unwrap();
            stage.appearance().table().fingerprint()
        };
        let folder = FrameFolder::open(&dot.0).unwrap();
        let base = folder.read_base(0).unwrap();
        assert_eq!(base.fingerprint(), expected);
        assert_eq!(base.path().collect().unwrap().fingerprint(), expected);
        let resumed = folder.resume().unwrap();
        assert!(resumed.model.schema.is_some());
        let next = run(resumed
            .then(
                spec("scored-gql"),
                vec![JudgmentInput::contingent(Feature::additive(
                    "score",
                    col("chars") * lit(2u32) + lit(1u32),
                ))],
                |plan| plan.project(["fileid", "text", "score"]),
            )
            .unwrap());
        assert_eq!(
            next.appearance()
                .table()
                .get_column("score")
                .unwrap()
                .u32()
                .unwrap()
                .get(0),
            Some(17)
        );
        assert_eq!(next.history().last().unwrap().beginning, expected);
        assert_eq!(folder.write_stage(&next).unwrap(), 1);
        assert_eq!(folder.stage_count().unwrap(), 2);
        folder.verify().unwrap();
    }

    #[test]
    fn a_stage_is_written_across_the_frames_and_read_back() {
        let dot = Dot::new();
        let folder = FrameFolder::open(&dot.0).expect("opened");
        let stage = run(MetaFrame::build(
            spec("model:numeric"),
            Some(parsed("[num='sg']")),
            vec![contingent("double", 1), {
                // Reads a column the frame does not have: refused as unrealizable.
                JudgmentInput::contingent(additive("ghost", col("nope") * lit(2_i64)))
            }],
            Plan::from_dataset(numbers([1, 2, 3])),
        )
        .expect("MetaFrame")
        .with_schema(form()));

        let index = folder.write_stage(&stage).expect("written");

        assert_eq!(index, 0);
        use crate::collections::dataset::dsl::functions::graph::{matching, node};
        let query = crate::gql_return!(
            matching(node("m").with_label("Model"), []); m.name as name
        );
        let live = ModelFrames::from_materialization(&stage)
            .frames().unwrap().query::<ModelFrames>("form", query.clone(), None).unwrap();
        let reopened = FrameFolder::open(&dot.0).expect("reopened");
        let saved = reopened.query_concept::<ModelFrames>("mf", index, "form", query, None).unwrap();
        assert_eq!(live.fingerprint(), saved.fingerprint());
        assert_eq!(saved.row_count(), 1);

        // bf: the Base, its three members, written and read back whole.
        let base = folder.read_base(0).expect("base");
        assert_eq!(base.fingerprint(), stage.base().fingerprint());
        assert_eq!(base.plan().kinds(), stage.lowered().kinds());
        assert_eq!(
            base.lazyframe().plan().kinds(),
            stage.base().lazyframe().plan().kinds()
        );
        assert!(
            base.plan().kinds().len() >= base.lazyframe().plan().kinds().len(),
            "the Plan is lowered on top of the Features' computation"
        );
        let appearance = folder.read_appearance(0).expect("appearance");
        assert_eq!(
            appearance.fingerprint(),
            stage.appearance().table().fingerprint()
        );
        assert_eq!(
            folder.read_plan(0).expect("plan").kinds(),
            stage.lowered().kinds()
        );
        // The plan is stored as a frame, and what the stage ran is derived from it when wanted.
        let explain = folder.read_plan(0).expect("plan").explain(false).expect("explain");
        assert_eq!(explain, stage.lowered().explain(false).expect("explain"));
        // mf: the account of the doing.
        let refusals = folder.read_refusals(0).expect("refusals");
        assert_eq!(refusals.shape(), (1, 3));
        assert_eq!(&folder.read_image(0).expect("image"), stage.image());
        let model = folder.read_model(0).expect("model");
        assert_eq!(model.spec.id.0, "model:numeric");
        assert_eq!(model.schema, Some(form()));
        assert_eq!(model.essence, Some(parsed("[num='sg']")));
        // history: the vijnana, with the dyad.
        let record = &folder.records().expect("records")[0];
        assert_eq!(record.admitted, ["double"]);
        assert_eq!(record.refused[0].feature, "ghost");
        assert_eq!(record.refused[0].reason, "unrealizable");
        assert_ne!(record.beginning, record.end, "Features expanded the frame");
        assert_eq!(record.end, appearance.fingerprint());
        folder.verify().expect("verified");
    }

    /// A tagged Corpus and the Form of its tag layer.
    fn tagged_corpus() -> (Corpus, LayerForm) {
        use crate::collections::dataset::corpus::ValueReading;
        use crate::collections::dataset::language::tagger::LookupTagger;
        use crate::collections::dataset::core::taxonomy::Taxonomy;
        use crate::collections::dataset::language::tokenizer::WhitespaceTokenizer;
        let tagset = Taxonomy::from_edges(
            [
                ("N", "word"),
                ("V", "word"),
                ("NN", "N"),
                ("VBZ", "V"),
                ("DT", "word"),
            ]
            .map(|(a, b)| (a.to_string(), b.to_string())),
        )
        .expect("tagset");
        let form = LayerForm::new("pos", tagset, "word")
            .expect("form")
            .with_reading(ValueReading::After('/'));
        let mut corpus = Corpus::from_texts(&["the dog barks", "a cat purrs"]).expect("corpus");
        let tagger = LookupTagger::new(std::collections::HashMap::from([
            ("the".to_string(), "DT".to_string()),
            ("a".to_string(), "DT".to_string()),
            ("dog".to_string(), "NN".to_string()),
            ("cat".to_string(), "NN".to_string()),
            ("barks".to_string(), "VBZ".to_string()),
        ]));
        corpus
            .annotate_tags(
                &WhitespaceTokenizer,
                &tagger,
                &form.provenance("lookup", "dictionary").expect("provenance"),
            )
            .expect("annotated");
        (corpus, form)
    }

    #[test]
    fn model_refusal_precedes_lowering_and_rule_expansion_keeps_the_principle() {
        use crate::collections::dataset::{
            core::taxonomy::Taxonomy,
            feature::SeedMediator,
            model::{ModelTable, Row, SeedViability},
        };

        let mut model = spec("files");
        model.description = Some("File inquiry".into());
        model.input = ModelView::Mixed(vec![ModelView::Tags, ModelView::Features]);
        let seed = parsed("[kind=File]");
        let schema = MeaningSchema::new()
            .with_taxonomy(Taxonomy::from_edges([
                ("File".into(), "Entry".into()), ("Directory".into(), "Entry".into()),
            ]).unwrap())
            .sort("kind", "Entry")
            .atoms("name", ["one", "two"]);
        let mut table = ModelTable::define(schema.clone(), Some("name")).unwrap();
        for (name, kind) in [("one", "File"), ("two", "Directory")] {
            table.insert(Row::from([("name".into(), name.into()), ("kind".into(), kind.into())])).unwrap();
        }
        let frame = MetaFrame::build(
            model.clone(), Some(seed.clone()),
            vec![JudgmentInput::contingent(additive("chars", col("name").str().len_chars()))],
            Plan::from_base(table.appearance().unwrap()),
        ).unwrap().with_schema(schema);
        let axiom = frame.discriminator().unwrap();
        let rejected = axiom.viability(&table).unwrap();
        assert_eq!(rejected.accepted_principle(), Err(SeedViability::Refused));
        assert!(SeedMediator::new(&rejected, "kind").is_err());

        let frame = frame.with_seed_force(SeedForce::Focus);
        let focus = frame.discriminator().unwrap();
        let accepted = focus.viability(&table).unwrap();
        let mediator = SeedMediator::new(&accepted, "kind").unwrap();
        let mut initial = CorpusFrames::from_seed(&mediator, "name").unwrap();
        let original = initial.corpus.spec().clone();
        let before = initial.layers[0].guideline_version().unwrap();
        initial.expand_rules("kind", [("Source".into(), "File".into())]).unwrap();
        assert_ne!(initial.layers[0].guideline_version().unwrap(), before);
        let expanded = initial.layers.clone();
        assert!(initial.expand_rules("kind", [("File".into(), "Source".into())]).is_err());
        assert_eq!(initial.layers, expanded);
        assert_eq!(initial.corpus.spec(), &original);

        let dot = Dot::new();
        FrameFolder::open(&dot.0).unwrap().store_component(&initial).unwrap();
        let folder = FrameFolder::open_existing(&dot.0).unwrap();
        let restored = folder.collect::<CorpusFrames>().unwrap();
        let principle = restored.corpus.spec().principle().unwrap();
        assert_eq!(principle.spec, model);
        assert_eq!(principle.seed, seed);
        assert_eq!(principle.force, SeedForce::Focus);
        assert_eq!(restored.corpus.spec(), &original);
        assert_eq!(restored.rules().unwrap().layer("kind").unwrap().judge("Source"), Ok("Source"));
        assert_eq!(restored.corpus.document_count(), 1);
        assert_eq!(restored.corpus.annotation_count(), 0);

        // An independently curated Corpus must never inherit the previous Model.
        let bare = CorpusFrames::new(Corpus::from_texts(&["one"]).unwrap(), vec![]);
        folder.store_component(&bare).unwrap();
        assert!(folder.collect::<CorpusFrames>().unwrap().corpus.spec().principle().is_none());
    }

    #[test]
    fn a_corpus_and_its_layer_forms_are_written_with_a_stage_and_read_back() {
        let dot = Dot::new();
        let folder = FrameFolder::open(&dot.0).expect("opened");
        let (corpus, form) = tagged_corpus();
        let stage = run(MetaFrame::build(
            spec("model:curation"),
            None,
            vec![JudgmentInput::contingent(additive(
                "chars",
                col("text").str().len_chars(),
            ))],
            Plan::from_dataset(corpus.dataset().clone()),
        )
        .expect("MetaFrame"));
        folder.write_stage(&stage).expect("stage");

        folder
            .write_corpus(0, &corpus, &[form.clone()])
            .expect("corpus written");

        use crate::collections::dataset::dsl::functions::graph::{matching, node, outgoing};
        let query = crate::gql_return!(matching(node("a").with_label("Annotation"), [
            outgoing("r", node("s").with_label("Sort")).with_type("READS_AS"),
        ]); a.document as document, a.value as value, s.name as sort);
        let live = CorpusFrames::new(corpus.clone(), vec![form.clone()])
            .frames().unwrap().query::<CorpusFrames>("layer_form", query.clone(), None).unwrap();
        let reopened = FrameFolder::open(&dot.0).expect("reopened");
        let saved = reopened.query_concept::<CorpusFrames>("lf", 0, "layer_form", query, None).unwrap();
        assert_eq!(saved.row_count(), 5); // The unknown tag has no READS_AS edge.
        assert_eq!(saved.fingerprint(), live.fingerprint());

        let back = folder.read_corpus(0).expect("corpus");
        assert_eq!(back.document_count(), 2);
        assert_eq!(back.annotation_count(), corpus.annotation_count());
        assert_eq!(
            back.annotations().dataframe().fingerprint(),
            corpus.annotations().dataframe().fingerprint()
        );
        assert_eq!(
            back.dataset().table().fingerprint(),
            corpus.dataset().table().fingerprint()
        );
        // The layer Form comes back as it was, and reads the layer the same way.
        let forms = folder.read_layer_forms(0).expect("forms");
        assert_eq!(forms, [form.clone()]);
        let before = corpus.layer_valuation(&form).unwrap();
        let after = back.layer_valuation(&forms[0]).unwrap();
        assert_eq!(after.refused().row_count(), before.refused().row_count());
        assert!(after.stale_guidelines().is_empty());
        folder.verify().expect("verified");
    }

    #[test]
    fn a_stored_layer_form_that_no_longer_gives_its_guideline_is_refused() {
        let dot = Dot::new();
        let folder = FrameFolder::open(&dot.0).expect("opened");
        let (corpus, form) = tagged_corpus();
        let stage = run(MetaFrame::build(
            spec("model:curation"),
            None,
            vec![contingent("plus", 1)],
            Plan::from_dataset(corpus.dataset().clone()),
        )
        .expect("MetaFrame"));
        folder.write_stage(&stage).expect("stage");
        folder
            .write_corpus(0, &corpus, &[form])
            .expect("corpus written");

        // Someone edits the tagset in the stored frame but not its pin: VBZ moves from below V to below word.
        let path = dot.0.join(".frame/lf/corpus/0000.layer_tagsets.parquet");
        let tagsets = parquet::read_table(&path).expect("tagsets");
        let edited = tagsets
            .with_columns(&[crate::collections::dataframe::when(
                crate::collections::dataframe::col("node").eq(crate::collections::dataframe::lit("VBZ")),
            )
            .then(crate::collections::dataframe::lit("word"))
            .otherwise(crate::collections::dataframe::col("above"))
            .alias("above")])
            .expect("edited");
        parquet::write_table(&path, &edited).expect("written");

        match folder.read_layer_forms(0) {
            Err(FrameFolderError::Concept(FrameError::Refused { ground, .. })) => {
                assert!(ground.contains("pinned as"), "{ground}")
            }
            other => panic!("expected the Concept's refusal, got {other:?}"),
        }
        assert!(folder.verify().is_err());
    }

    #[test]
    fn a_stored_corpus_frame_of_the_wrong_shape_or_missing_is_refused_with_its_ground() {
        let dot = Dot::new();
        let folder = FrameFolder::open(&dot.0).expect("opened");
        let (corpus, form) = tagged_corpus();
        let stage = run(MetaFrame::build(
            spec("model:curation"),
            None,
            vec![contingent("plus", 1)],
            Plan::from_dataset(corpus.dataset().clone()),
        )
        .expect("MetaFrame"));
        folder.write_stage(&stage).expect("stage");
        folder.write_corpus(0, &corpus, &[form]).expect("written");
        folder.verify().expect("verified");

        // A column dropped from the annotations: the schema refuses it, naming the frame and the column.
        let path = dot.0.join(".frame/lf/corpus/0000.annotations.parquet");
        let annotations = parquet::read_table(&path).expect("annotations");
        let without = annotations
            .select(&[crate::collections::dataframe::col("document")])
            .expect("selected");
        parquet::write_table(&path, &without).expect("written");
        match folder.read_corpus(0) {
            Err(FrameFolderError::Concept(FrameError::Schema { frame, ground, .. })) => {
                assert_eq!(frame, "annotations");
                assert!(ground.contains("is missing"), "{ground}");
            }
            other => panic!("expected a schema refusal, got {other:?}"),
        }
        // A frame file removed: Missing, with its path.
        fs::remove_file(dot.0.join(".frame/lf/corpus/0000.layer_forms.parquet")).expect("removed");
        assert!(matches!(
            folder.read_layer_forms(0),
            Err(FrameFolderError::Missing { .. })
        ));
    }

    /// A LogicFrame over the tagged Corpus, with a tagger module admitted and a formula read.
    fn logic_frame() -> LogicFrame {
        use crate::collections::dataset::language::module::CorpusSelection;
        use crate::collections::dataset::language::module::LanguageModule;
        use crate::form::program::{ProgramFeature, ProgramFeatureKind};
        let (corpus, form) = tagged_corpus();
        let mut frame = LogicFrame::build(
            corpus,
            spec("model:curation"),
            None,
            vec![JudgmentInput::contingent(additive(
                "chars",
                col("text").str().len_chars(),
            ))],
            |plan| plan,
            &PlanEnv::new(),
            EvalMode::Fit,
        )
        .expect("a LogicFrame")
        .with_layer_form(form.clone());
        let tagger = LanguageModule::tagger_from_layer(
            "tagger",
            frame.corpus(),
            &form,
            CorpusSelection::of(frame.corpus()).expect("selection"),
            "fit-unigram",
            "pos",
        )
        .expect("module");
        assert!(frame
            .admit_modules(vec![tagger])
            .expect("admitted")
            .is_empty());
        frame.ingest_formulas(vec![ProgramFeature::new(
            ProgramFeatureKind::Judgment,
            "all x. (dog(x) -> animal(x))".to_string(),
            "test".to_string(),
        )]);
        frame.parse_formulas();
        frame
    }

    #[test]
    fn a_reopened_stage_has_only_its_own_moments_and_admitted_projections() {
        use crate::collections::dataset::{DialecticalBindingRelation, Rows};
        use crate::collections::graphframe::GraphFrame;
        use crate::types::graph_store::GraphSnapshotIdentity;
        let axis_counts = |graph: &crate::collections::dataset::base_frame::kg::KnowledgeGraph| {
            let kinds = Rows::of("test", "links", graph.links()).text("kind").unwrap();
            ["FRAME_AXIS", "COMPONENT_AXIS", "MOMENT_AXIS"]
                .map(|axis| kinds.iter().filter(|kind| *kind == axis).count())
        };
        let dot = Dot::new();
        let good = JudgmentInput::contingent(additive("plus", col("value") + lit(1i64)).with_id("f1"));
        let bad = JudgmentInput::contingent(additive("absent", col("missing")).with_id("f2"));
        let stage = run(MetaFrame::build(
            spec("counts"), None, vec![good, bad], Plan::from_dataset(numbers([1, 2, 3])),
        ).unwrap());
        FrameFolder::open(&dot.0).unwrap().write_stage(&stage).unwrap();
        let folder = FrameFolder::open_existing(&dot.0).unwrap();
        let graph = folder.concept_graph(0).unwrap();
        let nodes = Rows::of("test", "nodes", graph.nodes());
        assert_eq!(nodes.text("label").unwrap().iter().filter(|s| *s == "Moment").count(), 18);
        assert_eq!(axis_counts(&graph), [9, 12, 12]);
        assert!(graph.node("lf").unwrap().is_none());
        assert!(graph.node("bf/link/properties").unwrap().is_none());
        assert!(graph.node("mf/feature/moment/Judgment").unwrap().is_some());
        let report = folder.read_mediation(0).unwrap();
        assert_eq!(report, stage.mediation());
        use DialecticalBindingRelation::{Conditions, Projects};
        let bindings = report.bindings();
        assert_eq!(bindings.iter().map(|b| b.relation).collect::<Vec<_>>(), [Conditions, Projects, Conditions]);
        assert_eq!(bindings[1].from.value(), "plus");
        assert_eq!(bindings[2].to.value(), "absent");

        let dot = Dot::new();
        FrameFolder::open(&dot.0).unwrap().write_logic_frame(&logic_frame()).unwrap();
        let folder = FrameFolder::open_existing(&dot.0).unwrap();
        let graph = folder.concept_graph(0).unwrap();
        let labels = Rows::of("test", "nodes", graph.nodes()).text("label").unwrap();
        assert_eq!(labels.iter().filter(|s| *s == "Moment").count(), 27);
        assert_eq!(axis_counts(&graph), [18, 18, 18]);
        let projected = GraphFrame::from_dataset_stage(
            &folder, 0, GraphSnapshotIdentity::new("oculus", "stage", 1),
        ).unwrap();
        assert_eq!(projected.node_count().unwrap(), graph.nodes().row_count());
        assert_eq!(projected.relationship_count().unwrap(), graph.links().row_count());
    }

    #[test]
    fn inspection_displays_saved_levels_and_logic_without_inventing_missing_levels() {
        let dot = Dot::new();
        let folder = FrameFolder::open(&dot.0).unwrap();
        let stage = run(MetaFrame::build(
            spec("model:base"), None, vec![contingent("plus", 1)],
            Plan::from_dataset(numbers([1, 2, 3])),
        ).unwrap());
        folder.write_stage(&stage).unwrap();
        let first = folder.inspect().unwrap();
        assert!(first.stages[0].logic.is_none());
        let shown = first.to_string();
        assert!(shown.contains("stage 0000 Fit model=model:base"), "{shown}");
        assert!(shown.contains("feature plus"), "{shown}");
        assert!(!shown.contains("  corpus:"), "{shown}");

        let logic_dot = Dot::new();
        let logic_folder = FrameFolder::open(&logic_dot.0).unwrap();
        logic_folder.write_logic_frame(&logic_frame()).unwrap();
        let shown = logic_folder.inspect().unwrap().to_string();
        assert!(shown.contains("  lf "), "{shown}");
        assert!(shown.contains("  corpus: 2 document(s)"), "{shown}");
        assert!(shown.contains("  language tagger [tagger]"), "{shown}");
        assert!(shown.contains("  formulas: 1; proof attempts: 0"), "{shown}");
    }

    #[test]
    fn a_logic_frame_is_written_resumed_and_advanced_across_the_process() {
        let dot = Dot::new();
        let end_of_one;
        {
            let folder = FrameFolder::open(&dot.0).expect("opened");
            let one = logic_frame();
            end_of_one = one.lf_end().expect("lf end");
            assert_eq!(folder.write_logic_frame(&one).expect("written"), 0);
            folder.verify().expect("verified");
        }
        // A new process: only the folder remains.
        let folder = FrameFolder::open(&dot.0).expect("reopened");
        let resumed = folder.resume_logic().expect("resumed");

        assert_eq!(resumed.resumed.stage, 0);
        assert_eq!(resumed.lf.end, end_of_one);
        assert_eq!(resumed.lf.logic.modules().len(), 1);
        assert_eq!(resumed.lf.language.modules()[0].id(), "tagger");
        assert_eq!(resumed.lf.formulas.len(), 1);
        assert_eq!(resumed.lf.record.admitted, ["tagger"]);

        // The next stage: carried modules, the lf Beginning is the stored End.
        let two = resumed
            .then(
                spec("model:second"),
                vec![JudgmentInput::contingent(additive(
                    "long",
                    col("chars").gt(lit(12_u32)),
                ))],
                |plan| plan,
                &PlanEnv::new(),
                EvalMode::Fit,
            )
            .expect("next stage");
        assert_eq!(two.lf_beginning(), end_of_one);
        assert_eq!(two.logic().modules().len(), 1);
        assert_eq!(folder.write_logic_frame(&two).expect("stage 1"), 1);
        folder.verify().expect("the chain verifies at both levels");
        let instance = folder.read_instances(1).expect("instances");
        let lf = instance.iter().find(|i| i.level == "lf").expect("an lf instance");
        assert_eq!(lf.beginning, end_of_one);
    }

    #[test]
    fn proofs_are_written_replayed_carried_and_checked_by_verify() {
        use crate::collections::dataset::logic::Calculus;
        use crate::form::program::{ProgramFeature, ProgramFeatureKind};
        let dot = Dot::new();
        let folder = FrameFolder::open(&dot.0).expect("opened");
        let mut one = logic_frame();
        one.ingest_formulas(vec![ProgramFeature::new(
            ProgramFeatureKind::Judgment,
            "all x.(NN(x) -> word(x))".to_string(),
            "test".to_string(),
        )]);
        one.parse_formulas();
        // The earlier formula is about `dog`, which is no sort of the layer: not provable from it.
        let made = one
            .prove_formulas("pos", Calculus::Resolution, false)
            .expect("proofs")
            .to_vec();
        assert_eq!(
            made.iter().map(|p| p.proved).collect::<Vec<_>>(),
            [false, true]
        );
        folder.write_logic_frame(&one).expect("written");
        folder.verify().expect("verified, and every proof replays");

        // Across the process: the proofs come back as they were, and the next stage carries them.
        let folder = FrameFolder::open(&dot.0).expect("reopened");
        let resumed = folder.resume_logic().expect("resumed");
        assert_eq!(resumed.lf.proofs, made);
        let two = resumed
            .then(
                spec("model:second"),
                vec![JudgmentInput::contingent(additive(
                    "long",
                    col("chars").gt(lit(12_u32)),
                ))],
                |plan| plan,
                &PlanEnv::new(),
                EvalMode::Fit,
            )
            .expect("next stage");
        assert_eq!(two.proofs(), &made[..]);
        folder.write_logic_frame(&two).expect("stage 1");
        folder.verify().expect("verified");

        // A stored proof whose verdict was edited: the lf End no longer follows.
        let proofs = dot.0.join(".frame/lf/logic/0000.proofs.parquet");
        let original = edit_frame(&proofs, |frame| {
            frame
                .with_columns(&[crate::collections::dataframe::lit(true).alias("proved")])
                .expect("edited")
        });
        assert!(matches!(
            folder.read_lf(0),
            Err(FrameFolderError::Tampered { .. })
        ));
        parquet::write_table(&proofs, &original).expect("restored");
        folder.verify().expect("verified again");
    }

    #[test]
    fn verify_catches_an_altered_module_a_broken_lf_chain_and_a_changed_formula() {
        let dot = Dot::new();
        let folder = FrameFolder::open(&dot.0).expect("opened");
        let one = logic_frame();
        folder.write_logic_frame(&one).expect("stage 0");
        let two = one
            .then(
                spec("model:second"),
                vec![JudgmentInput::contingent(additive(
                    "long",
                    col("chars").gt(lit(12_u32)),
                ))],
                |plan| plan,
                &PlanEnv::new(),
                EvalMode::Fit,
            )
            .expect("next");
        folder.write_logic_frame(&two).expect("stage 1");
        folder.verify().expect("verified");

        // A stored module whose content was edited no longer gives its fingerprint.
        let lexicon = dot.0.join(".frame/lf/language/0000.lexicon.parquet");
        let original = edit_frame(&lexicon, |frame| {
            frame
                .with_columns(&[crate::collections::dataframe::when(
                    crate::collections::dataframe::col("tag").eq(crate::collections::dataframe::lit("DT")),
                )
                .then(crate::collections::dataframe::lit("NN"))
                .otherwise(crate::collections::dataframe::col("tag"))
                .alias("tag")])
                .expect("edited")
        });
        assert!(matches!(
            folder.read_modules(0),
            Err(FrameFolderError::Concept(FrameError::Refused { .. }))
        ));
        assert!(folder.verify().is_err());
        parquet::write_table(&lexicon, &original).expect("restored");
        folder.verify().expect("verified again");

        // A formula changed in its frame: the lf End no longer follows.
        let formulas = dot.0.join(".frame/lf/logic/0000.formulas.parquet");
        let original = edit_frame(&formulas, |frame| {
            frame
                .with_columns(&[crate::collections::dataframe::lit("all x. (dog(x) -> plant(x))").alias("text")])
                .expect("edited")
        });
        assert!(matches!(
            folder.read_lf(0),
            Err(FrameFolderError::Tampered { .. })
        ));
        parquet::write_table(&formulas, &original).expect("restored");

        // A stage that does not begin where the last lf ended: its instance says otherwise.
        let second = dot.0.join(".frame/history/0001.instance.parquet");
        edit_frame(&second, |frame| {
            frame
                .with_columns(&[crate::collections::dataframe::when(
                    crate::collections::dataframe::col("level").eq(crate::collections::dataframe::lit("lf")),
                )
                .then(crate::collections::dataframe::lit("not-the-previous-end"))
                .otherwise(crate::collections::dataframe::col("beginning"))
                .alias("beginning")])
                .expect("edited")
        });
        assert!(matches!(
            folder.verify(),
            Err(FrameFolderError::Chain { .. })
        ));
    }

    #[test]
    fn verify_finds_a_frame_altered_after_it_was_written_even_if_it_still_reads() {
        let dot = Dot::new();
        let folder = FrameFolder::open(&dot.0).expect("opened");
        let one = logic_frame();
        folder.write_logic_frame(&one).expect("written");
        folder.verify().expect("verified");

        // The Model's description is changed in its frame: still a well-formed Model, but not the one that was written.
        let model = dot.0.join(".frame/mf/model/0000.model_spec.parquet");
        let original = edit_frame(&model, |frame| {
            frame
                .with_columns(&[crate::collections::dataframe::lit("edited").alias("description")])
                .expect("edited")
        });
        match folder.verify() {
            Err(FrameFolderError::ConceptTampered { level, concept, .. }) => {
                assert_eq!((level.as_str(), concept.as_str()), ("mf", "model"))
            }
            other => panic!("expected the Concept to be found tampered, got {other:?}"),
        }
        parquet::write_table(&model, &original).expect("restored");
        folder.verify().expect("verified again");
    }

    #[test]
    fn a_corpus_is_written_only_for_a_stage_that_exists() {
        let dot = Dot::new();
        let folder = FrameFolder::open(&dot.0).expect("opened");
        let (corpus, form) = tagged_corpus();

        assert!(matches!(
            folder.write_corpus(0, &corpus, &[form]),
            Err(FrameFolderError::Missing { .. })
        ));
    }

    #[test]
    fn the_feature_dependencies_are_written_as_a_dag_table() {
        let dot = Dot::new();
        let folder = FrameFolder::open(&dot.0).expect("opened");
        // Written backwards: `quad` reads `double`.
        let stage = run(MetaFrame::build(
            spec("model:chain"),
            None,
            vec![
                JudgmentInput::contingent(additive("quad", col("double") * lit(2_i64))),
                JudgmentInput::contingent(additive("double", col("value") * lit(2_i64))),
                contingent("free", 9),
            ],
            Plan::from_dataset(numbers([1, 2, 3])),
        )
        .expect("MetaFrame"));

        folder.write_stage(&stage).expect("written");

        let dag = folder.read_dependencies(0).expect("dependencies");
        assert_eq!(&dag, stage.meta_frame().dependencies().dag());
        assert_eq!(dag.edges(), [("quad".to_string(), "double".to_string())]);
        assert_eq!(dag.roots(), ["double", "free"]);
        // The columns are where the stage was run: providers first.
        let appearance = folder.read_appearance(0).expect("appearance");
        assert_eq!(
            appearance.column_names(),
            ["value", "double", "quad", "free"]
        );
        folder.verify().expect("verified");
    }

    #[test]
    fn the_hierarchy_and_the_refined_essence_survive_the_process() {
        use crate::collections::dataset::core::taxonomy::Taxonomy;
        let hierarchical = || {
            MeaningSchema::new()
                .with_taxonomy(
                    Taxonomy::from_edges(
                        [
                            ("N", "word"),
                            ("V", "word"),
                            ("NNS", "N"),
                            ("NNP", "N"),
                            ("NNPS", "NNP"),
                            ("NNPS", "NNS"),
                        ]
                        .map(|(a, b)| (a.to_string(), b.to_string())),
                    )
                    .expect("taxonomy"),
                )
                .sort("pos", "word")
        };
        let dot = Dot::new();
        {
            let folder = FrameFolder::open(&dot.0).expect("opened");
            let one = run(MetaFrame::build(
                spec("model:tagger"),
                Some(parsed("[pos='N']")),
                vec![required("proper", 1, "[pos='NNP']")],
                Plan::from_dataset(numbers([1, 2, 3])),
            )
            .expect("MetaFrame")
            .with_schema(hierarchical()));
            folder.write_stage(&one).expect("stage 0");
        }
        // A new process: the Form carries its hierarchy and the essence is NNP, not N.
        let folder = FrameFolder::open(&dot.0).expect("reopened");
        let resumed = folder.resume().expect("resumed");
        assert_eq!(resumed.model.schema, Some(hierarchical()));
        assert_eq!(resumed.model.essence, Some(parsed("[pos='NNP']")));

        // One level across the hierarchy meets it at NNPS; a verb clashes with the essence.
        let two = run(resumed
            .then(
                spec("model:second"),
                vec![
                    required("plural", 2, "[pos='NNS']"),
                    required("verb", 3, "[pos='V']"),
                ],
                |plan| plan,
            )
            .expect("next"));
        assert_eq!(two.admission().admitted(), ["plural"]);
        assert_eq!(two.admission().refused()[0].feature, "verb");
        assert_eq!(two.persistent_model().essence, Some(parsed("[pos='NNPS']")));
        folder.write_stage(&two).expect("stage 1");
        folder.verify().expect("verified");
    }

    #[test]
    fn the_persistent_model_survives_the_process() {
        let dot = Dot::new();
        {
            let folder = FrameFolder::open(&dot.0).expect("opened");
            let one = run(MetaFrame::build(
                spec("model:numeric"),
                None,
                vec![required("double", 1, "[num='sg']")],
                Plan::from_dataset(numbers([1, 2, 3])),
            )
            .expect("MetaFrame")
            .with_schema(form()));
            folder.write_stage(&one).expect("stage 0");

            let two = run(one
                .then(
                    spec("model:second"),
                    vec![contingent("triple", 2)],
                    |plan| plan,
                )
                .expect("next"));
            assert!(two.history_is_continuous());
            folder.write_stage(&two).expect("stage 1");
        }
        // Everything in memory is gone. A new process opens the folder.
        let folder = FrameFolder::open(&dot.0).expect("reopened");
        let resumed = folder.resume().expect("resumed");

        assert_eq!(resumed.stage, 1);
        assert_eq!(resumed.model.essence, Some(parsed("[num='sg']")));
        assert_eq!(resumed.model.schema, Some(form()));
        assert!(resumed
            .appearance
            .column_names()
            .contains(&"triple".to_string()));

        // The essence and the Form one process established constrain the next.
        let three = run(resumed
            .then(
                spec("model:third"),
                vec![
                    required("plural", 3, "[num='pl']"),
                    required("dual", 4, "[num='dual']"),
                    contingent("fine", 5),
                ],
                |plan| plan,
            )
            .expect("next"));
        let reasons: Vec<(&str, RefusalReason)> = three
            .admission()
            .refused()
            .iter()
            .map(|r| (r.feature.as_str(), r.reason))
            .collect();
        assert_eq!(
            reasons,
            [
                ("plural", RefusalReason::ContradictsEssence),
                ("dual", RefusalReason::Inappropriate)
            ]
        );
        assert_eq!(three.admission().admitted(), ["fine"]);

        // The chain holds across the boundary: stage 2 began where stage 1 ended.
        folder.write_stage(&three).expect("stage 2");
        let records = folder.records().expect("records");
        assert_eq!(records.len(), 3);
        assert_eq!(records[2].beginning, records[1].end);
        folder.verify().expect("verified");
    }

    #[test]
    fn a_stage_that_does_not_begin_where_the_last_ended_is_refused() {
        let dot = Dot::new();
        let folder = FrameFolder::open(&dot.0).expect("opened");
        let build = |values: [i64; 3]| {
            run(MetaFrame::build(
                spec("model:numeric"),
                None,
                vec![contingent("double", 1)],
                Plan::from_dataset(numbers(values)),
            )
            .expect("MetaFrame"))
        };
        folder.write_stage(&build([1, 2, 3])).expect("stage 0");

        // A stage over an unrelated source breaks the stream.
        let error = folder
            .write_stage(&build([7, 8, 9]))
            .expect_err("not continuous");

        assert!(
            matches!(error, FrameFolderError::Chain { stage: 1, .. }),
            "{error}"
        );
        assert_eq!(folder.stage_count().expect("count"), 1, "no partial record");
    }

    #[test]
    fn verify_detects_a_tampered_appearance_and_a_missing_file() {
        let dot = Dot::new();
        let folder = FrameFolder::open(&dot.0).expect("opened");
        let stage = run(MetaFrame::build(
            spec("model:numeric"),
            None,
            vec![contingent("double", 1)],
            Plan::from_dataset(numbers([1, 2, 3])),
        )
        .expect("MetaFrame"));
        folder.write_stage(&stage).expect("written");
        folder.verify().expect("intact");

        // Another frame in place of the appearance.
        let other = tbl_def!((value: i64 => [9, 9, 9]), (double: i64 => [9, 9, 9])).expect("frame");
        parquet::write_table(&folder.file("bf", "node", 0, "properties.parquet"), &other)
            .expect("tamper");
        assert!(matches!(
            folder.verify(),
            Err(FrameFolderError::Tampered { stage: 0, .. })
        ));
        assert!(matches!(
            folder.resume(),
            Err(FrameFolderError::Tampered { stage: 0, .. })
        ));

        // A stage with a file missing.
        parquet::write_table(
            &folder.file("bf", "node", 0, "properties.parquet"),
            stage.appearance().table(),
        )
        .expect("restore");
        folder.verify().expect("restored");

        fs::remove_file(folder.file("history", "image", 0, "provenance.parquet")).expect("remove");
        assert!(matches!(
            folder.verify(),
            Err(FrameFolderError::Missing { .. })
        ));
    }

    #[test]
    fn an_empty_folder_has_nothing_to_resume() {
        let dot = Dot::new();

        let folder = FrameFolder::open(&dot.0).expect("opened");

        assert!(matches!(folder.resume(), Err(FrameFolderError::NoStages)));
        folder.verify().expect("an empty folder is consistent");
    }

    /// double = value + 1; big = double > 3: a Feature that reads another Feature.
    fn double_and_big() -> Vec<JudgmentInput> {
        vec![
            required("double", 1, "[num='sg']"),
            JudgmentInput::contingent(additive("big", col("double").gt(lit(3_i64)))),
        ]
    }

    fn stage_zero(
        plan: impl FnOnce(Plan) -> Plan,
        numbers_in: [i64; 3],
    ) -> MetaFrameMaterialization {
        run(MetaFrame::build(
            spec("model:numeric"),
            None,
            double_and_big(),
            plan(Plan::from_dataset(numbers(numbers_in))),
        )
        .expect("MetaFrame")
        .with_schema(form()))
    }

    #[test]
    fn replaying_the_stream_over_its_original_source_reproduces_every_stage() {
        let dot = Dot::new();
        let folder = FrameFolder::open(&dot.0).expect("opened");
        let one = stage_zero(
            |plan| plan.select_where("big").project(["value", "double"]),
            [1, 2, 3],
        );
        folder.write_stage(&one).expect("stage 0");
        let two = run(one
            .then(
                spec("model:second"),
                vec![contingent("triple", 2)],
                |plan| plan.project(["value", "double", "triple"]),
            )
            .expect("next"));
        folder.write_stage(&two).expect("stage 1");

        let replayed = folder.replay(numbers([1, 2, 3])).expect("replayed");

        let records = folder.records().expect("records");
        assert_eq!(replayed.len(), 2);
        for (stage, record) in replayed.iter().zip(&records) {
            let replay_record = stage.history().last().expect("record");
            // The same fingerprints: the dyad is reproduced, not merely similar.
            assert_eq!(replay_record.beginning, record.beginning);
            assert_eq!(replay_record.end, record.end);
            assert_eq!(stage.admission().admitted(), record.admitted);
        }
    }

    #[test]
    fn a_restored_plan_runs_over_new_data_under_the_persistent_model() {
        let dot = Dot::new();
        let folder = FrameFolder::open(&dot.0).expect("opened");
        let one = stage_zero(
            |plan| plan.select_where("big").project(["value", "double"]),
            [1, 2, 3],
        );
        folder.write_stage(&one).expect("stage 0");
        assert_eq!(one.appearance().row_count(), 1, "only big rows were kept");

        // A new process: the seeds are what the folder holds.
        let resumed = FrameFolder::open(&dot.0)
            .expect("reopened")
            .resume()
            .expect("resumed");
        let seeds: Vec<(&str, FeatStructRequirement)> = resumed
            .marks()
            .iter()
            .map(|m| (m.feature.name().unwrap_or(""), m.requirement))
            .collect();
        assert_eq!(
            seeds,
            [
                ("double", FeatStructRequirement::Required),
                ("big", FeatStructRequirement::Optional)
            ]
        );
        assert_eq!(resumed.marks()[0].featstruct, Some(parsed("[num='sg']")));

        // The Restored Plan over data it has never seen.
        let restored = resumed.restore(numbers([10, 20, 30])).expect("restored");
        assert_eq!(restored.schema(), Some(&form()));
        let ran = run(restored);

        assert_eq!(ran.admission().admitted(), ["double", "big"]);
        assert_eq!(ran.appearance().row_count(), 3);
        assert_eq!(ran.appearance().column_names(), ["value", "double"]);
    }

    #[test]
    fn a_row_judgment_and_the_force_of_the_seed_survive_a_save_and_a_restore() {
        let dot = Dot::new();
        let folder = FrameFolder::open(&dot.0).expect("opened");
        // a judgment of each row, under a seed that only names the Model's focus (not the default force)
        let judged = JudgmentInput::optional(additive("small", col("value").lt(lit(3_i64))), parsed("[num='sg']")).of_each_row();
        let stage = run(MetaFrame::build(
            spec("model:judged"),
            Some(parsed("[num='sg']")),
            vec![contingent("double", 0), judged],
            Plan::from_dataset(numbers([1, 2, 3])),
        )
        .expect("meta frame")
        .with_seed_force(SeedForce::Focus)
        .with_schema(form()));
        assert_eq!(stage.admission().admitted(), ["double", "small"]);
        folder.write_stage(&stage).expect("stage 0");

        // A new process: what the folder holds must mean what it meant.
        let resumed = FrameFolder::open(&dot.0).expect("reopened").resume().expect("resumed");
        let subjects: Vec<(&str, Subject)> = resumed
            .marks()
            .iter()
            .map(|m| (m.feature.name().unwrap_or(""), m.subject))
            .collect();
        assert_eq!(subjects, [("double", Subject::Model), ("small", Subject::Row)]);
        assert_eq!(resumed.restored().seed_force, SeedForce::Focus);

        // the restored MetaFrame, and the next stage begun from the Persistent Model, keep both
        let restored = resumed.restore(numbers([10, 20, 30])).expect("restored");
        assert_eq!(restored.seed_force(), SeedForce::Focus);
        let ran = run(restored);
        assert!(ran
            .meta_frame()
            .essence()
            .features
            .iter()
            .any(|marked| marked.subject == Subject::Row && marked.modality != crate::collections::dataset::plan::prep::Modality::Necessary));
        let next = resumed
            .then(spec("model:next"), vec![contingent("triple", 0)], |plan| plan)
            .expect("next stage");
        assert_eq!(next.seed_force(), SeedForce::Focus);
        folder.verify().expect("the stage verifies");
    }

    fn kinds() -> Dataset {
        Dataset::new(tbl_def!((kind: ["dog", "tree"]), (value: i64 => [1, 2])).expect("table"))
    }

    fn animal_form() -> MeaningSchema {
        let edges = [("animal", "thing"), ("dog", "animal"), ("tree", "thing")].map(|(a, b)| (a.to_string(), b.to_string()));
        MeaningSchema::new()
            .with_taxonomy(crate::collections::dataset::core::taxonomy::Taxonomy::from_edges(edges).expect("hierarchy"))
            .sort("kind", "thing")
    }

    fn animal_axiom(data: Dataset) -> MetaFrame {
        MetaFrame::build(
            spec("model:kinds"),
            Some(parsed("[kind='animal']")),
            vec![contingent("double", 0)],
            Plan::from_dataset(data),
        )
        .expect("meta frame")
        .with_schema(animal_form())
    }

    #[test]
    fn saved_marks_and_appearance_reproduce_a_challenged_derivation() {
        let dot = Dot::new();
        let dog = Model::of_sort("is_dog", animal_form(), "kind", "dog").unwrap();
        let claim = dog.derive("is_tree", |dog| dog).unwrap()
            .with_row_mark(parsed("[kind='tree']"));
        let frame = claim.as_model("kinds", Plan::from_dataset(kinds())).unwrap();
        let stage = run(frame);
        let live = stage.judgments();
        assert_eq!(live.conflicts.len(), 1);
        assert_eq!(live.judgments[1].evaluation.as_ref().unwrap().disagreements.len(), 2);
        FrameFolder::open(&dot.0).unwrap().write_stage(&stage).unwrap();
        drop(stage);

        let folder = FrameFolder::open_existing(&dot.0).unwrap();
        folder.verify().unwrap();
        assert_eq!(folder.read_judgments(0).unwrap(), live);
        let restored = folder.restored(0).unwrap().build(kinds()).unwrap();
        assert_eq!(restored.review().links.len(), 1);
        assert_eq!(run(restored).judgments(), live);
    }

    #[test]
    fn replay_keeps_the_order_of_a_set_difference() {
        use crate::collections::dataset::{Rows, SetOperation};
        let dot = Dot::new();
        let all = Model::of_sort("things", animal_form(), "kind", "thing").unwrap();
        let dog = Model::of_sort("dogs", animal_form(), "kind", "dog").unwrap();
        let difference = all.combine(SetOperation::Difference, &dog, "others").unwrap();
        let stage = run(difference.as_model("kinds", Plan::from_dataset(kinds())).unwrap());
        FrameFolder::open(&dot.0).unwrap().write_stage(&stage).unwrap();
        let folder = FrameFolder::open_existing(&dot.0).unwrap();
        let replay = run(folder.restored(0).unwrap().build(kinds()).unwrap());
        assert_eq!(replay.meta_frame().review().links.len(), 2);
        assert_eq!(replay.base().fingerprint(), stage.base().fingerprint());
        let rows = replay.base();
        assert_eq!(Rows::of_base("test", "cases", &rows).bool("others").unwrap(), [false, true]);
    }

    #[test]
    fn saved_judgments_include_refused_rows_even_when_the_plan_cannot_replay() {
        let dot = Dot::new();
        let dog = Model::of_sort("is_dog", animal_form(), "kind", "dog").unwrap();
        let tree = Model::of_sort("is_tree", animal_form(), "kind", "tree").unwrap();
        let frame = MetaFrame::build(
            spec("animal"), Some(parsed("[kind='animal']")),
            vec![dog.as_feature("is_dog").unwrap(), tree.as_feature("is_tree").unwrap()],
            Plan::from_dataset(kinds()).filter(col("is_dog")),
        ).unwrap().with_schema(animal_form());
        let stage = run(frame);
        assert_eq!(stage.admission().refused()[0].reason, RefusalReason::ContradictsEssence);
        FrameFolder::open(&dot.0).unwrap().write_stage(&stage).unwrap();
        let folder = FrameFolder::open_existing(&dot.0).unwrap();
        let saved = folder.read_judgments(0).unwrap();
        assert_eq!(saved, stage.judgments());
        assert_eq!(saved.tension.unwrap().counterexamples, 1);
        assert_eq!(saved.judgments.len(), 2);
        let replay = folder.restored(0).unwrap();
        assert_eq!(replay.marks.len(), 1);
        assert!(!replay.unrestorable_steps().is_empty());
    }

    #[test]
    fn the_standing_of_the_seed_is_stored_with_the_stage_and_verified_against_its_source() {
        let dot = Dot::new();
        let folder = FrameFolder::open(&dot.0).expect("opened");
        let stage = run(animal_axiom(kinds()));
        folder.write_stage(&stage).expect("stage 0");

        // what is stored is what the stage recorded: the counterexample (the tree), with the evidence it was made over
        let stored = folder.read_seed_input(0).expect("read").expect("a standing was recorded");
        assert_eq!(Some(stored.clone()), stage.history().last().unwrap().seed_input);
        let check = stored.expect("readable");
        assert_eq!((check.holds, check.outside.len(), check.unknown.len()), (1, 1, 0));
        assert_eq!(check.outside[0].value, "tree");
        let evidence = check.evidence.clone().expect("evidence");
        assert!(!evidence.preview);
        assert_eq!((evidence.rows_checked, evidence.source_rows), (2, 2));
        assert_eq!(evidence.fingerprint, stage.history().last().unwrap().beginning, "the fingerprint of the input the stage began from");
        folder.verify().expect("the folder verifies, standing included");

        // against its source: the source it was made over verifies; another source does not
        folder.verify_input_standing(0, &kinds()).expect("the same input");
        let other = Dataset::new(tbl_def!((kind: ["dog", "cat"]), (value: i64 => [1, 2])).expect("table"));
        assert!(matches!(folder.verify_input_standing(0, &other), Err(FrameFolderError::SourceDiffers { .. })));
        let longer = Dataset::new(tbl_def!((kind: ["dog", "tree", "tree"]), (value: i64 => [1, 2, 3])).expect("table"));
        assert!(matches!(folder.verify_input_standing(0, &longer), Err(FrameFolderError::SourceDiffers { .. })));

        // a counterexample erased from the stored record is found at once: the counts no longer add up, so it does not read
        let outside = dot.0.join(".frame/history/seed/0000.seed_outside.parquet");
        let original = edit_frame(&outside, |frame| frame.head(0));
        match folder.verify() {
            Err(FrameFolderError::Concept(error)) => assert!(error.ground().contains("the counts do not add up"), "{}", error.ground()),
            other => panic!("{other:?}"),
        }
        parquet::write_table(&outside, &original).expect("restored");
        folder.verify().expect("verified again");

        // one altered so that it still reads (the counts still add up) is found by the fingerprint the frames were written with
        let original = edit_frame(&outside, |frame| {
            frame
                .with_columns(&[lit("dog").alias("value")])
                .expect("edited")
        });
        assert!(matches!(folder.verify(), Err(FrameFolderError::ConceptTampered { .. })), "{:?}", folder.verify());
        parquet::write_table(&outside, &original).expect("restored");
        folder.verify().expect("verified a third time");
    }

    #[test]
    fn a_preview_standing_is_stored_as_a_preview_and_verifies_against_the_full_source() {
        let dot = Dot::new();
        let folder = FrameFolder::open(&dot.0).expect("opened");
        // the Model is given only the first row (the dog); the tree is outside what was previewed
        let preview = animal_axiom(kinds())
            .materialize(&PlanEnv::new().with_preview_rows(1), EvalMode::Preview)
            .expect("materialized");
        folder.write_stage(&preview).expect("stage 0");

        let check = folder.read_seed_input(0).unwrap().unwrap().expect("readable");
        let evidence = check.evidence.clone().unwrap();
        assert!(evidence.preview && evidence.is_partial());
        assert_eq!((evidence.rows_checked, evidence.source_rows), (1, 2));
        assert!(check.outside.is_empty(), "the counterexample was not in the preview");
        folder.verify().expect("verified");

        // the full source is supplied; its first row is what the preview saw
        folder.verify_input_standing(0, &kinds()).expect("the preview verifies against the full source");
        let changed_first = Dataset::new(tbl_def!((kind: ["cat", "tree"]), (value: i64 => [1, 2])).expect("table"));
        assert!(matches!(folder.verify_input_standing(0, &changed_first), Err(FrameFolderError::SourceDiffers { .. })));
    }

    #[test]
    fn an_unreadable_seed_still_verifies_the_input_it_was_read_against() {
        for mode in [EvalMode::Fit, EvalMode::Preview] {
            let dot = Dot::new();
            let folder = FrameFolder::open(&dot.0).expect("opened");
            let source = kinds();
            let stage = MetaFrame::build(
                spec("model:unreadable"),
                Some(parsed("[kind='animal']")),
                vec![contingent("double", 0)],
                Plan::from_dataset(source.clone()),
            )
            .expect("meta frame")
            .materialize(&PlanEnv::new().with_preview_rows(1), mode)
            .expect("materialized");
            if mode == EvalMode::Preview {
                let verdict = stage.judgments().seed.expect("seed").verdict;
                assert!(verdict.contains("preview input (1 of 2 source rows)"), "{verdict}");
            }
            folder.write_stage(&stage).expect("written");
            folder.verify().expect("unreadable standing still belongs to this stage");
            let error = folder.read_seed_input(0).unwrap().unwrap().unwrap_err();
            assert!(error.ground.contains("no hierarchy"));
            assert_eq!(error.evidence.preview, mode == EvalMode::Preview);
            folder.verify_input_standing(0, &source).expect("same source");
            let other = Dataset::new(tbl_def!((kind: ["cat", "tree"]), (value: i64 => [1, 2])).expect("table"));
            assert!(matches!(folder.verify_input_standing(0, &other), Err(FrameFolderError::SourceDiffers { .. })));
        }
    }

    #[test]
    fn a_standing_must_have_been_made_over_the_input_and_in_the_mode_its_stage_recorded() {
        use crate::collections::dataset::model::seed::{Evidence, SeedCheck};
        let check = |preview: bool, fingerprint: &str| SeedCheck {
            rows: 2,
            holds: 2,
            outside: Vec::new(),
            unknown: Vec::new(),
            column_missing: None,
            evidence: Some(Evidence { preview, rows_checked: 2, source_rows: 2, fingerprint: fingerprint.to_string() }),
        };
        assert!(standing_matches_stage(&check(false, "abc"), "abc", Some("Fit")).is_ok());
        assert!(standing_matches_stage(&check(false, "abc"), "xyz", Some("Fit")).unwrap_err().contains("but the stage began from xyz"));
        assert!(standing_matches_stage(&check(true, "abc"), "abc", Some("Fit")).unwrap_err().contains("says preview, but the stage ran in Fit"));
        assert!(standing_matches_stage(&check(false, "abc"), "abc", Some("Preview")).unwrap_err().contains("says full"));
        let mut bare = check(false, "abc");
        bare.evidence = None;
        assert!(standing_matches_stage(&bare, "abc", Some("Fit")).unwrap_err().contains("no evidence"));
    }

    #[test]
    fn a_plan_with_raw_expressions_cannot_be_restored_but_its_features_can() {
        let dot = Dot::new();
        let folder = FrameFolder::open(&dot.0).expect("opened");
        let one = stage_zero(|plan| plan.filter(col("double").gt(lit(2_i64))), [1, 2, 3]);
        folder.write_stage(&one).expect("stage 0");
        let resumed = folder.resume().expect("resumed");

        // Strict, not silent: a raw filter is not persisted as a step.
        assert!(matches!(
            resumed.restore(numbers([4, 5, 6])),
            Err(FrameFolderError::PlanNotRestorable { stage: 0, ref steps }) if steps == &["filter".to_string()]
        ));
        assert!(matches!(
            folder.replay(numbers([1, 2, 3])),
            Err(FrameFolderError::PlanNotRestorable { .. })
        ));
        // The Features and Model are still there, with a Plan of the caller's own.
        let ran = run(resumed
            .restored()
            .build_with(numbers([4, 5, 6]), None, |plan| plan)
            .expect("features only"));
        assert_eq!(ran.admission().admitted(), ["double", "big"]);
    }

    #[test]
    fn a_refused_feature_leaves_no_seed() {
        let dot = Dot::new();
        let folder = FrameFolder::open(&dot.0).expect("opened");
        let ghost = JudgmentInput::contingent(additive("ghost", col("nope") * lit(2_i64)));
        let nonsense = JudgmentInput::optional(
            additive("nonsense", col("value") + lit(9_i64)),
            parsed("[tense='past']"),
        );
        let stage = run(MetaFrame::build(
            spec("model:numeric"),
            None,
            vec![contingent("double", 1), ghost, nonsense],
            Plan::from_dataset(numbers([1, 2, 3])),
        )
        .expect("MetaFrame")
        .with_schema(form()));
        assert_eq!(stage.admission().refused().len(), 2);
        folder.write_stage(&stage).expect("written");

        let resumed = folder.resume().expect("resumed");

        // Only what the doing executed returns: unrealizable and inappropriate are gone.
        let names: Vec<&str> = resumed
            .marks()
            .iter()
            .map(|m| m.feature.name().unwrap_or(""))
            .collect();
        assert_eq!(names, ["double"]);
    }

    #[test]
    fn a_preview_stage_cannot_be_replayed() {
        let dot = Dot::new();
        let folder = FrameFolder::open(&dot.0).expect("opened");
        let stage = MetaFrame::build(
            spec("model:numeric"),
            None,
            vec![contingent("double", 1)],
            Plan::from_dataset(numbers([1, 2, 3])),
        )
        .expect("MetaFrame")
        .materialize(&PlanEnv::new(), EvalMode::Preview)
        .expect("preview");
        folder.write_stage(&stage).expect("written");

        assert!(matches!(
            folder.replay(numbers([1, 2, 3])),
            Err(FrameFolderError::PreviewStage { stage: 0 })
        ));
    }
    #[test]
    fn parquet_link_store_properties_are_aligned_for_weighted_procedures() {
        use crate::algo::articulation_points::ARTICULATION_POINTSAlgorithmSpec;
        use crate::algo::approx_max_kcut::APPROX_MAX_KCUTAlgorithmSpec;
        use crate::algo::astar::{AStarConfig, ASTARAlgorithmSpec};
        use crate::algo::betweenness::BETWEENNESSAlgorithmSpec;
        use crate::algo::bridges::BRIDGESAlgorithmSpec;
        use crate::algo::celf::CELFAlgorithmSpec;
        use crate::algo::conductance::CONDUCTANCEAlgorithmSpec;
        use crate::algo::closeness::CLOSENESSAlgorithmSpec;
        use crate::algo::harmonic::HARMONICAlgorithmSpec;
        use crate::algo::hits::HITSAlgorithmSpec;
        use crate::algo::k1coloring::K1COLORINGAlgorithmSpec;
        use crate::algo::kcore::KCOREAlgorithmSpec;
        use crate::algo::kmeans::KMEANSAlgorithmSpec;
        use crate::algo::index_inverse::IndexInverseAlgorithmSpec;
        use crate::algo::indirect_exposure::IndirectExposureAlgorithmSpec;
        use crate::algo::scale_properties::ScalePropertiesAlgorithmSpec;
        use crate::algo::undirected::ToUndirectedAlgorithmSpec;
        use crate::algo::walking::CollapsePathAlgorithmSpec;
        use crate::algo::label_propagation::LabelPropAlgorithmSpec;
        use crate::algo::leiden::LEIDENAlgorithmSpec;
        use crate::algo::louvain::LOUVAINAlgorithmSpec;
        use crate::algo::similarity::node_similarity::NodeSimilarityAlgorithmSpec;
        use crate::algo::similarity::knn::{KnnAlgorithmSpec, SimilarityMetric as KnnMetric};
        use crate::algo::modularity::MODULARITYAlgorithmSpec;
        use crate::algo::modularity_optimization::MODULARITY_OPTIMIZATIONAlgorithmSpec;
        use crate::algo::wcc::WCCAlgorithmSpec;
        use crate::algo::triangle::TRIANGLEAlgorithmSpec;
        use crate::algo::degree_centrality::{Orientation as DegreeOrientation, DEGREE_CENTRALITYAlgorithmSpec};
        use crate::algo::pagerank::PAGERANKAlgorithmSpec;
        use crate::collections::dataframe::pl::{df, NamedFrom, Series};
        use crate::collections::dataset::base_frame::{
            graph_source::{GraphSources, LinkSource, NodeSource},
            link_store::LinkStore,
            node_store::NodeStore,
        };
        use crate::procedures::pathfinding::astar::AStarFacade;
        use crate::procedures::pathfinding::bellman_ford::BellmanFordFacade;
        use crate::procedures::pathfinding::dag_longest_path::DagLongestPathBuilder;
        use crate::procedures::pathfinding::delta_stepping::DeltaSteppingFacade;
        use crate::procedures::pathfinding::dfs::DfsFacade;
        use crate::procedures::pathfinding::dijkstra::DijkstraFacade;
        use crate::procedures::pathfinding::prize_collecting_steiner_tree::PCSTreeBuilder;
        use crate::procedures::pathfinding::random_walk::RandomWalkFacade;
        use crate::procedures::pathfinding::steiner_tree::SteinerTreeBuilder;
        use crate::procedures::pathfinding::yens::YensFacade;
        use crate::procedures::GraphFacade;
        use crate::projection::eval::algorithm::{AlgorithmError, AlgorithmSpec, ConsumerError, ExecutionContext, ExecutionMode};
        use crate::projection::RelationshipType;
        use crate::types::graph::RelationshipIndex;
        use crate::types::graph_store::{GraphSnapshotIdentity, GraphStoreRead};

        let dot = Dot::new();
        let node_path = dot.0.join("nodes.parquet");
        let link_path = dot.0.join("links.parquet");
        let nodes = GDSDataFrame::new(df!(
            "id" => ["a", "b", "c"],
            "latitude" => [0.0, 0.0, 0.0],
            "longitude" => [0.0, 0.0, 0.0],
            "score_f32" => [4.0_f32, 1.0, 10.0],
            "sanctioned" => [1_i32, 0, 0],
            "prize" => [4.0, 1.0, 10.0],
            "seed_label" => [None, Some(10_i64), Some(20_i64)],
            "partition" => [10_i64, 10_i64, 20_i64],
            "embedding" => [
                Series::new("".into(), [0.0, 0.0]),
                Series::new("".into(), [2.0, 0.0]),
                Series::new("".into(), [10.0, 10.0]),
            ],
            "ragged_embedding" => [
                Series::new("".into(), [0.0, 0.0]),
                Series::new("".into(), [2.0]),
                Series::new("".into(), [10.0, 10.0]),
            ],
            "vote_strength" => [1.0, 1.0, 18.0],
        ).unwrap());
        let links = GDSDataFrame::new(df!(
            "id" => ["bc", "ab-fast", "ab-cheap", "ac"],
            "source" => ["b", "a", "a", "a"],
            "target" => ["c", "b", "b", "c"],
            "kind" => ["ROAD", "ROAD", "ROAD", "OTHER"],
            "weight" => [2.0, 9.0, 1.0, 0.5],
            "time" => [6.0, 1.0, 7.0, 0.5],
            "optional_weight" => [None, Some(9.0), Some(1.0), Some(0.5)],
            "disabled_weight" => [None::<f64>, None, None, None],
            "negative_weight" => [-2.0, 9.0, 1.0, 0.5],
            "note" => [None, Some("fast"), Some("cheap"), None],
        ).unwrap());
        parquet::write_table(&node_path, &nodes).unwrap();
        let mut link_store = LinkStore::create(&link_path, links.slice(0, 0), &nodes).unwrap();
        for row in 0..4 {
            link_store.insert(&links.slice(row, 1), &nodes).unwrap();
        }
        let nodes = NodeStore::open(&node_path).unwrap();
        let links = LinkStore::open(&link_path, nodes.nodes()).unwrap();
        let sources = GraphSources::new(
            NodeSource::from_lazy(nodes.nodes().lazy()).unwrap(),
            LinkSource::from_lazy(links.links().lazy()).unwrap(),
        );
        let projection = sources
            .collect_graph_store(GraphSnapshotIdentity::new("roads", "test", 0))
            .unwrap();
        let store = projection.store();
        // Run one call through the Shell, which executes the same spec.
        let shell_call = |name: &str, mode: ExecutionMode, config: serde_json::Value| {
            let mut call = crate::shell::ShellCall::new(name, mode).unwrap();
            for (key, value) in config.as_object().unwrap() {
                call = call.with(key.clone(), value.clone());
            }
            crate::shell::ShellEvaluator::new("test")
                .run(&crate::shell::ShellPlan::new().push(call), store.clone())
                .unwrap()
                .calls
                .remove(0)
        };
        let road = RelationshipType::of("ROAD");
        let ids = store.relationship_property_values(&road, "id").unwrap();
        let ids = ids.polars_column().unwrap().str().unwrap();
        assert_eq!(ids.iter().collect::<Vec<_>>(), [Some("ab-fast"), Some("ab-cheap"), Some("bc")]);
        let weight = store.relationship_property_values(&road, "weight").unwrap();
        assert_eq!(weight.double_value(RelationshipIndex::new(0)).unwrap(), 9.0);
        assert_eq!(weight.double_value(RelationshipIndex::new(1)).unwrap(), 1.0);
        let note = store.relationship_property_values(&road, "note").unwrap();
        let notes = note.polars_column().unwrap().str().unwrap();
        assert_eq!(notes.iter().collect::<Vec<_>>(), [Some("fast"), Some("cheap"), None]);
        assert_eq!(store.relationship_property_values(&RelationshipType::of("OTHER"), "weight")
            .unwrap().double_value(RelationshipIndex::new(0)).unwrap(), 0.5);

        let a = projection.mapped_node_id("a").unwrap();
        let c = projection.mapped_node_id("c").unwrap();
        for (source, target, direction, property, expected) in [
            (a, c, "outgoing", "weight", 3.0),
            (a, c, "outgoing", "time", 7.0),
            (c, a, "incoming", "weight", 3.0),
        ] {
            let path = DijkstraFacade::new(store.clone())
                .source_node(source)
                .target_node(target)
                .direction(direction)
                .relationship_types(vec!["ROAD".into()])
                .weight_property(property)
                .stream_mapped().unwrap().next().unwrap();
            assert_eq!(path.source, source);
            assert_eq!(path.target, target);
            assert_eq!(projection.dataset_node_id(path.path[1]), Some("b"));
            assert_eq!(path.cost, expected);
        }

        let roads = || vec!["ROAD".into()];
        let paths = [
            AStarFacade::new(store.clone()).source_node(c).target_node(a)
                .direction("incoming").relationship_types(roads()).weight_property("weight")
                .stream_mapped().unwrap().next().unwrap(),
            BellmanFordFacade::new(store.clone()).source_node(c)
                .direction("incoming").relationship_types(roads()).weight_property("weight")
                .stream_mapped().unwrap().find(|path| path.target == a).unwrap(),
            DeltaSteppingFacade::new(store.clone()).source_node(c)
                .direction("incoming").relationship_types(roads()).weight_property("weight")
                .stream_mapped().unwrap().find(|path| path.target == a).unwrap(),
            YensFacade::new(store.clone()).source_node(c).target_node(a).k(1)
                .direction("incoming").relationship_types(roads()).weight_property("weight")
                .stream_mapped().unwrap().next().unwrap(),
        ];
        for path in paths {
            assert_eq!(path.source, c);
            assert_eq!(path.target, a);
            let decoded: Vec<_> = path.path.iter().map(|&id| projection.dataset_node_id(id).unwrap()).collect();
            assert_eq!(decoded, ["c", "b", "a"]);
            assert_eq!(path.cost, 3.0);
        }
        let spec_config = serde_json::to_value(AStarConfig {
            source_node: c,
            target_node: a,
            direction: "incoming".into(),
            relationship_types: roads(),
            weight_property: Some("weight".into()),
            ..AStarConfig::default()
        }).unwrap();
        let spec_result = ASTARAlgorithmSpec::new("roads".into())
            .execute(store.as_ref(), &spec_config, &ExecutionContext::new("test"))
            .unwrap();
        assert_eq!(spec_result.result().path.as_deref(), Some([c, projection.mapped_node_id("b").unwrap(), a].as_slice()));
        assert_eq!(spec_result.result().total_cost, 3.0);
        let b = projection.mapped_node_id("b").unwrap();
        let read_store: std::sync::Arc<dyn GraphStoreRead> = store.clone();
        let graph = GraphFacade::new(read_store.clone());
        let scaling = graph.scale_properties().node_properties(vec!["score_f32".into()]);
        let scaled: Vec<_> = scaling.stream_mapped().unwrap().collect();
        assert_eq!(scaled.iter().map(|row| row.node_id).collect::<Vec<_>>(), [a, b, c]);
        let scaled_values: Vec<_> = scaled.into_iter().map(|row| row.values).collect();
        assert_eq!(scaled_values, [vec![1.0 / 3.0], vec![0.0], vec![1.0]]);
        let scale_spec = ScalePropertiesAlgorithmSpec::new("roads".into());
        let parsed = scale_spec.parse_config(&serde_json::json!({"nodeProperties": ["score_f32"]})).unwrap();
        let evaluated = scale_spec.execute(store.as_ref(), &parsed, &ExecutionContext::new("test")).unwrap();
        assert_eq!(evaluated.result().scaled_properties, scaled_values);

        let exposure = graph.indirect_exposure().relationship_weight_property(Some("weight")).stats().unwrap();
        // As in GDS: b takes the larger weighted transfer from a (1 x 9.0) and
        // divides by its own total transfer (2.0); c takes 1 x 0.5 and, with
        // no outgoing transfers, divides by 1.
        assert_eq!(exposure.exposures, [1.0, 4.5, 0.5]);
        let exposure_spec = IndirectExposureAlgorithmSpec::new("roads".into());
        let parsed = exposure_spec.parse_config(&serde_json::json!({"sanctionedProperty": "sanctioned", "relationshipWeightProperty": "weight"})).unwrap();
        let evaluated = exposure_spec.execute(store.as_ref(), &parsed, &ExecutionContext::new("test")).unwrap();
        assert_eq!(evaluated.result().exposures, exposure.exposures);
        assert_eq!(evaluated.result().parents, exposure.parents);

        let controls = GraphFacade::new(store.clone());
        let indexed = controls.index_inverse().relationship_types(["ROAD"]).to_store("roads-indexed").unwrap();
        let other = RelationshipType::of("OTHER");
        assert_eq!(GraphStoreRead::relationship_count(&indexed), 4);
        assert_eq!(GraphStoreRead::relationship_count_for_type(&indexed, &other), 1);
        assert_eq!(GraphStoreRead::inverse_indexed_relationship_types(&indexed), [road.clone()].into_iter().collect());
        let road_time = GraphStoreRead::get_graph_with_types_and_selectors(&indexed,
            &[road.clone()].into_iter().collect(),
            &[(road.clone(), "time".into())].into_iter().collect(),
        ).unwrap();
        let mut incoming: Vec<_> = road_time.stream_inverse_relationships(b, 0.0)
            .map(|cursor| (cursor.source_id(), cursor.property())).collect();
        incoming.sort_by(|left, right| left.1.total_cmp(&right.1));
        assert_eq!(incoming, [(a, 1.0), (a, 7.0)]);
        let indexed_ids = GraphStoreRead::relationship_property_values(&indexed, &road, "id").unwrap();
        assert_eq!(indexed_ids.polars_column().unwrap().str().unwrap().iter().collect::<Vec<_>>(),
                   [Some("ab-fast"), Some("ab-cheap"), Some("bc")]);
        let index_spec = IndexInverseAlgorithmSpec::new("roads".into());
        let parsed = index_spec.parse_config(&serde_json::json!({"relationshipTypes": ["ROAD"]})).unwrap();
        let evaluated = index_spec.execute(store.as_ref(), &parsed, &ExecutionContext::new("test")).unwrap();
        assert_eq!(evaluated.result().relationship_count, 4);

        let collapse = controls.collapse_path().path_templates([["ROAD", "ROAD"]])
            .mutate_relationship_type("SHORTCUT");
        let collapsed = collapse.to_store("roads-collapsed").unwrap();
        let shortcut = RelationshipType::of("SHORTCUT");
        let shortcut_graph = GraphStoreRead::get_graph_with_types(&collapsed, &[shortcut].into_iter().collect()).unwrap();
        let endpoints: Vec<_> = shortcut_graph.stream_relationships(a, 0.0)
            .map(|cursor| cursor.target_id()).collect();
        assert_eq!(endpoints, [c]);
        let collapse_spec = CollapsePathAlgorithmSpec::new("roads".into());
        let parsed = collapse_spec.parse_config(&serde_json::json!({
            "pathTemplates": [["ROAD", "ROAD"]],
            "mutateRelationshipType": "SHORTCUT",
            "mutateGraphName": "roads-collapsed",
        })).unwrap();
        let evaluated = collapse_spec.execute(store.as_ref(), &parsed, &ExecutionContext::new("test")).unwrap();
        assert_eq!(evaluated.result().relationship_count, GraphStoreRead::relationship_count(&collapsed) as u64);

        use crate::algo::undirected::{ToUndirectedAggregations, ToUndirectedConfig};
        let undirected = controls.to_undirected().relationship_type("ROAD")
            .mutate_relationship_type("UNDIRECTED_ROAD").aggregation(crate::core::Aggregation::Sum)
            .to_store("roads-undirected").unwrap();
        let undirected_road = RelationshipType::of("UNDIRECTED_ROAD");
        let undirected_graph = GraphStoreRead::get_graph_with_types_and_selectors(
            &undirected, &[undirected_road.clone()].into_iter().collect(),
            &[(undirected_road.clone(), "weight".into())].into_iter().collect(),
        ).unwrap();
        let into_a: Vec<_> = undirected_graph.stream_relationships(b, 0.0)
            .filter(|cursor| cursor.target_id() == a).map(|cursor| cursor.property()).collect();
        assert_eq!(into_a, [10.0]);
        assert!(!GraphStoreRead::has_relationship_property(&undirected, &undirected_road, "id"));
        let config = ToUndirectedConfig {
            relationship_type: "ROAD".into(),
            mutate_relationship_type: "UNDIRECTED_ROAD".into(),
            mutate_graph_name: "roads-undirected".into(),
            aggregation: Some(ToUndirectedAggregations::new().with_global(crate::core::Aggregation::Sum)),
            ..ToUndirectedConfig::default()
        };
        let spec = ToUndirectedAlgorithmSpec::new("roads".into());
        let parsed = spec.parse_config(&serde_json::to_value(config).unwrap()).unwrap();
        let evaluated = spec.execute(store.as_ref(), &parsed, &ExecutionContext::new("test")).unwrap();
        assert_eq!(evaluated.result().relationship_count, GraphStoreRead::relationship_count(&undirected) as u64);
        assert_eq!(evaluated.result().relationship_count, 8);

        use crate::applications::services::applications_dispatch::handle_algorithms;
        use crate::types::catalog::{GraphCatalog, InMemoryGraphCatalog};
        let catalog: std::sync::Arc<dyn GraphCatalog> = std::sync::Arc::new(InMemoryGraphCatalog::new());
        catalog.set("roads", store.clone());
        let response = handle_algorithms(&serde_json::json!({
            "op": "indirect_exposure", "mode": "stats", "graphName": "roads",
            "config": {"sanctionedProperty": "sanctioned", "relationshipWeightProperty": "weight"},
        }), catalog.clone());
        assert_eq!(response["ok"], true, "{response}");
        assert_eq!(response["data"]["result"]["exposures"], serde_json::json!(exposure.exposures));
        let response = handle_algorithms(&serde_json::json!({
            "op": "scale_properties", "mode": "stream", "graphName": "roads",
            "config": {"nodeProperties": ["score_f32"]},
        }), catalog.clone());
        assert_eq!(response["ok"], true, "{response}");
        assert_eq!(response["data"]["result"]["scaledProperties"][0], serde_json::json!([1.0 / 3.0]));
        assert_eq!(GraphStoreRead::relationship_count(store.as_ref()), 4);

        for (property, total_weight, expected) in [
            ("weight", 24.0, -1.0 / 72.0),
            ("time", 28.0, -9.0 / 98.0),
        ] {
            let result = graph.modularity("partition".into())
                .relationship_types(roads())
                .relationship_weight_property(property)
                .run()
                .unwrap();
            assert_eq!(result.community_count, 2);
            assert_eq!(result.total_relationship_weight, total_weight);
            assert!((result.total_modularity - expected).abs() < 1e-12);
        }
        let partial = graph.modularity("seed_label".into())
            .relationship_types(roads())
            .relationship_weight_property("weight")
            .run()
            .unwrap();
        assert_eq!(partial.total_relationship_weight, 4.0);
        assert_eq!(partial.total_modularity, -0.5);
        let modularity_spec = MODULARITYAlgorithmSpec::new("roads".into());
        let parsed = modularity_spec.parse_config(&serde_json::json!({
            "communityProperty": "seed_label",
            "relationshipTypes": ["ROAD"],
            "relationshipWeightProperty": "weight",
        })).unwrap();
        let evaluated = modularity_spec.execute(store.as_ref(), &parsed, &ExecutionContext::new("test"))
            .unwrap();
        assert_eq!(evaluated.result().total_modularity, partial.total_modularity);
        assert_eq!(evaluated.result().community_modularities, partial.community_modularities);
        let similarity = || graph.node_similarity().similarity_cutoff(0.0);
        let neighborhood_rows: Vec<_> = similarity().stream().unwrap().collect();
        // The pair is reported from each side.
        let mut neighborhood_pairs: Vec<_> = neighborhood_rows.iter().map(|row| (row.source, row.target)).collect();
        neighborhood_pairs.sort();
        assert_eq!(neighborhood_pairs, [(a, b), (b, a)]);
        assert!(neighborhood_rows.iter().all(|row| row.similarity == 0.5));
        assert_eq!(similarity().relationship_types(roads()).stream().unwrap().count(), 0);
        for (column, expected) in [("weight", 1.0 / 24.0), ("time", 1.0 / 28.0)] {
            let rows: Vec<_> = similarity().weight_property(column.into()).stream().unwrap().collect();
            assert_eq!(rows.len(), 2);
            assert!(rows.iter().all(|row| (row.similarity - expected).abs() < 1e-12));
        }

        let similarity_spec = NodeSimilarityAlgorithmSpec::new("roads".into());
        let parsed = similarity_spec.parse_config(&serde_json::json!({
            "similarityCutoff": 0.0,
            "relationshipWeightProperty": "time",
        })).unwrap();
        let evaluated = similarity_spec.execute(store.as_ref(), &parsed, &ExecutionContext::new("test")).unwrap();
        let direct = similarity().weight_property("time".into()).stream().unwrap().next().unwrap();
        let rows = &evaluated.result().similarities;
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().any(|row| (row.source, row.target, row.similarity)
            == (direct.source, direct.target, direct.similarity)));

        let shell: crate::algo::similarity::node_similarity::NodeSimilarityAlgorithmResult =
            shell_call("node_similarity", ExecutionMode::Stream, serde_json::json!({
                "similarityCutoff": 0.0,
                "relationshipWeightProperty": "time",
            })).decode().unwrap();
        let shell_rows = &shell.similarities;
        assert_eq!(shell_rows.len(), 2);
        assert!(shell_rows.iter().any(|row| (row.source, row.target, row.similarity)
            == (direct.source, direct.target, direct.similarity)));

        let filtered = || graph.filtered_node_similarity().similarity_cutoff(0.0);
        let mut filtered_rows: Vec<_> = filtered().weight_property("time".into()).stream().unwrap()
            .map(|row| (row.source, row.target, row.similarity)).collect();
        let mut direct_rows: Vec<_> = similarity().weight_property("time".into()).stream().unwrap()
            .map(|row| (row.source, row.target, row.similarity)).collect();
        filtered_rows.sort_by_key(|row| (row.0, row.1));
        direct_rows.sort_by_key(|row| (row.0, row.1));
        assert_eq!(filtered_rows, direct_rows);
        assert_eq!(filtered().relationship_types(roads()).stream().unwrap().count(), 0);

        let knn = || graph.knn("embedding").metric(KnnMetric::Euclidean).k(2);
        let embedding_rows: Vec<_> = knn().stream_mapped().unwrap().collect();
        assert_eq!(embedding_rows.len(), 6);
        assert_eq!(
            embedding_rows.iter().find(|row| row.source == a && row.target == b).unwrap().similarity,
            1.0 / 3.0,
        );

        let properties = serde_json::json!([
            {"name": "embedding", "metric": "EUCLIDEAN"},
            {"name": "prize", "metric": "DEFAULT"},
        ]);
        let combined: Vec<_> = knn().add_property("prize", KnnMetric::Default).stream().unwrap().collect();
        let collect_scores = |rows: Vec<crate::algo::similarity::knn::KnnResultRow>| {
            let mut scores: Vec<_> = rows.into_iter().map(|row| (row.source, row.target, row.similarity)).collect();
            scores.sort_by_key(|row| (row.0, row.1));
            scores
        };
        let combined = collect_scores(combined);
        let ab = combined.iter().find(|row| row.0 == a.get() && row.1 == b.get()).unwrap();
        assert_eq!(ab.2, (1.0 / 3.0 + 1.0 / 4.0) / 2.0);

        let spec = KnnAlgorithmSpec::new("roads".into());
        let parsed = spec.parse_config(&serde_json::json!({
            "nodeProperties": properties.clone(),
            "topK": 2,
        })).unwrap();
        let evaluated = spec.execute(store.as_ref(), &parsed, &ExecutionContext::new("test")).unwrap();
        assert_eq!(collect_scores(evaluated.into_result().rows), combined);

        let shell: crate::algo::similarity::knn::KnnAlgorithmResult =
            shell_call("knn", ExecutionMode::Stream, serde_json::json!({
                "nodeProperties": properties,
                "topK": 2,
            })).decode().unwrap();
        assert_eq!(collect_scores(shell.rows), combined);

        let filtered_embedding: Vec<_> = graph.filtered_knn("embedding")
            .metric(KnnMetric::Euclidean).k(2).stream_mapped().unwrap().collect();
        let mut filtered_scores: Vec<_> = filtered_embedding.into_iter()
            .map(|row| (row.source, row.target, row.similarity)).collect();
        let mut embedding_scores: Vec<_> = embedding_rows.into_iter()
            .map(|row| (row.source, row.target, row.similarity)).collect();
        filtered_scores.sort_by_key(|row| (row.0, row.1));
        embedding_scores.sort_by_key(|row| (row.0, row.1));
        assert_eq!(filtered_scores, embedding_scores);

        let centroids = || vec![vec![0.0, 0.0], vec![10.0, 10.0]];
        let kmeans = graph.kmeans().node_property("embedding").seed_centroids(centroids())
            .max_iterations(1).compute_silhouette(true);
        let clustered = kmeans.run().unwrap();
        assert_eq!(clustered.centers, [vec![1.0, 0.0], vec![10.0, 10.0]]);
        assert_eq!(clustered.communities, [0, 0, 1]);
        assert_eq!(clustered.distance_from_center, [1.0, 1.0, 0.0]);
        let cluster_rows: Vec<_> = kmeans.stream_mapped().unwrap().collect();
        assert_eq!(cluster_rows.iter().map(|row| row.node_id).collect::<Vec<_>>(), [a, b, c]);
        let ragged = graph.kmeans().node_property("ragged_embedding").run().unwrap_err();
        assert!(ragged.to_string().contains("dimension mismatch"));

        let kmeans_spec = KMEANSAlgorithmSpec::new("roads".into());
        let parsed = kmeans_spec.parse_config(&serde_json::json!({
            "nodeProperty": "embedding",
            "seedCentroids": centroids(),
            "maxIterations": 1,
            "computeSilhouette": true,
        })).unwrap();
        let evaluated = kmeans_spec.execute(store.as_ref(), &parsed, &ExecutionContext::new("test")).unwrap();
        assert_eq!(evaluated.result().centers, clustered.centers);
        assert_eq!(evaluated.result().distance_from_center, clustered.distance_from_center);
        assert_eq!(evaluated.result().silhouette, clustered.silhouette);

        let shell: crate::algo::kmeans::KMeansResult =
            shell_call("kmeans", ExecutionMode::Stream, serde_json::json!({
                "nodeProperty": "embedding",
                "seedCentroids": centroids(),
                "maxIterations": 1,
            })).decode().unwrap();
        assert_eq!(shell.distance_from_center, clustered.distance_from_center);

        let cut = || graph.approx_max_kcut().relationship_types(roads()).min_community_sizes(vec![1, 1]);
        for (column, expected) in [("weight", 12.0), ("time", 14.0), ("optional_weight", 10.0)] {
            assert_eq!(cut().relationship_weight_property(column).run().unwrap().cut_cost, expected);
        }
        let signed = cut().minimize(true).relationship_weight_property("negative_weight").run().unwrap();
        assert_eq!(signed.cut_cost, -2.0);
        let time_cut = cut().relationship_weight_property("time");
        let direct = time_cut.run().unwrap();
        let cut_rows: Vec<_> = time_cut.stream_mapped().unwrap().collect();
        assert_eq!(cut_rows.iter().map(|row| row.node_id).collect::<Vec<_>>(), [a, b, c]);
        let cut_spec = APPROX_MAX_KCUTAlgorithmSpec::new("roads".into());
        let parsed = cut_spec.parse_config(&serde_json::json!({
            "relationshipTypes": ["ROAD"],
            "relationshipWeightProperty": "time",
            "minCommunitySizes": [1, 1],
        })).unwrap();
        let evaluated = cut_spec.execute(store.as_ref(), &parsed, &ExecutionContext::new("test")).unwrap();
        assert_eq!(evaluated.result().communities, direct.communities);
        assert_eq!(evaluated.result().cut_cost, direct.cut_cost);
        let shell: crate::algo::approx_max_kcut::ApproxMaxKCutResult =
            shell_call("approx_max_kcut", ExecutionMode::Stats, serde_json::json!({
                "relationshipTypes": ["ROAD"],
                "relationshipWeightProperty": "time",
                "minCommunitySizes": [1, 1],
            })).decode().unwrap();
        assert_eq!(shell.cut_cost, direct.cut_cost);

        let all_cores = graph.kcore().run().unwrap();
        assert_eq!(all_cores.core_values, [2, 2, 2]);
        let road_core = graph.kcore().relationship_types(roads());
        let cores = road_core.run().unwrap();
        assert_eq!(cores.degeneracy, 2);
        assert_eq!(cores.core_values, [2, 2, 1]);
        let core_rows: Vec<_> = road_core.stream_mapped().unwrap().collect();
        assert_eq!(
            core_rows.iter().map(|row| (row.node_id, row.core_value)).collect::<Vec<_>>(),
            [(a, 2), (b, 2), (c, 1)],
        );
        let core_spec = KCOREAlgorithmSpec::new("roads".into());
        let parsed = core_spec.parse_config(&serde_json::json!({
            "relationshipTypes": ["ROAD"],
        })).unwrap();
        let evaluated = core_spec
            .execute(store.as_ref(), &parsed, &ExecutionContext::new("test")).unwrap();
        assert_eq!(evaluated.result().degeneracy, cores.degeneracy);
        assert_eq!(evaluated.result().core_values, cores.core_values);
        let shell: crate::algo::kcore::KCoreResult = shell_call(
            "kcore",
            ExecutionMode::Stream,
            serde_json::json!({"relationshipTypes": ["ROAD"]}),
        ).decode().unwrap();
        assert_eq!(shell.core_values, cores.core_values);

        let coloring = graph.k1coloring().concurrency(1);
        assert_eq!(coloring.stats().unwrap().color_count, 3);
        let road_coloring = graph.k1coloring().concurrency(1).relationship_types(roads());
        let colors = road_coloring.run().unwrap();
        assert!(colors.did_converge);
        let rows: Vec<_> = road_coloring.stream_mapped().unwrap().collect();
        assert_eq!(rows.iter().map(|row| row.node_id).collect::<Vec<_>>(), [a, b, c]);
        assert_eq!(rows[0].color_id, rows[2].color_id);
        assert_ne!(rows[0].color_id, rows[1].color_id);
        let coloring_spec = K1COLORINGAlgorithmSpec::new("roads".into());
        let parsed = coloring_spec.parse_config(&serde_json::json!({
            "relationshipTypes": ["ROAD"],
            "concurrency": 1,
        })).unwrap();
        let evaluated = coloring_spec
            .execute(store.as_ref(), &parsed, &ExecutionContext::new("test")).unwrap();
        assert_eq!(evaluated.result().colors, colors.colors);
        let shell: crate::algo::k1coloring::K1ColoringResult = shell_call(
            "k1coloring",
            ExecutionMode::Stats,
            serde_json::json!({"relationshipTypes": ["ROAD"], "concurrency": 1}),
        ).decode().unwrap();
        assert_eq!(shell.colors, colors.colors);

        let triangles = graph.triangle().run().unwrap();
        assert_eq!(triangles.global_triangles, 1);
        assert_eq!(triangles.local_triangles, [1, 1, 1]);
        let triangle_rows: Vec<_> = graph.triangle().stream_mapped().unwrap().collect();
        assert_eq!(
            triangle_rows.iter().map(|row| (row.node_id, row.triangles)).collect::<Vec<_>>(),
            [(a, 1), (b, 1), (c, 1)],
        );
        let road_triangles = graph.triangle().relationship_types(roads()).run().unwrap();
        assert_eq!(road_triangles.global_triangles, 0);
        assert_eq!(road_triangles.local_triangles, [0, 0, 0]);
        let triangle_spec = TRIANGLEAlgorithmSpec::new("roads".into());
        let parsed = triangle_spec.parse_config(&serde_json::json!({
            "relationshipTypes": ["ROAD"],
        })).unwrap();
        let evaluated = triangle_spec
            .execute(store.as_ref(), &parsed, &ExecutionContext::new("test")).unwrap();
        assert_eq!(evaluated.result().local_triangles, road_triangles.local_triangles);
        assert_eq!(evaluated.result().global_triangles, road_triangles.global_triangles);

        let shell: crate::algo::triangle::TriangleResult = shell_call(
            "triangle",
            ExecutionMode::Stats,
            serde_json::json!({"relationshipTypes": ["ROAD"]}),
        ).decode().unwrap();
        assert_eq!(shell.global_triangles, road_triangles.global_triangles);

        let conductance = || graph.conductance("partition".into()).relationship_types(roads());
        for (column, expected) in [(None, 1.0 / 3.0), (Some("weight"), 1.0 / 6.0),
                                   (Some("time"), 3.0 / 7.0), (Some("optional_weight"), 0.0)] {
            let mut procedure = conductance();
            if let Some(column) = column {
                procedure = procedure.relationship_weight_property(column);
            }
            let rows: Vec<_> = procedure.stream().unwrap().collect();
            assert_eq!(rows.iter().map(|row| row.community).collect::<Vec<_>>(), [10, 20]);
            assert!((rows[0].conductance - expected).abs() < 1e-12);
            assert!(rows[1].conductance.is_nan());
        }
        let error = conductance().relationship_weight_property("negative_weight").run().unwrap_err();
        assert!(error.to_string().contains("weight must be finite and non-negative"));
        let error = conductance().relationship_weight_property("note").run().unwrap_err();
        assert!(error.to_string().contains("must be numeric"));
        let spec = CONDUCTANCEAlgorithmSpec::new("roads".into());
        let parsed = spec.parse_config(&serde_json::json!({
            "communityProperty": "partition",
            "relationshipTypes": ["ROAD"],
            "relationshipWeightProperty": "time",
        })).unwrap();
        let evaluated = spec.execute(store.as_ref(), &parsed, &ExecutionContext::new("test")).unwrap();
        let direct = conductance().relationship_weight_property("time").run().unwrap();
        assert_eq!(evaluated.result().community_count, direct.community_count);
        assert_eq!(evaluated.result().community_conductances[&10], direct.community_conductances[&10]);
        assert!(evaluated.result().community_conductances[&20].is_nan());

        // A NaN conductance serializes as null, so read the output as JSON.
        let shell = shell_call("conductance", ExecutionMode::Stream, serde_json::json!({
            "communityProperty": "partition",
            "relationshipTypes": ["ROAD"],
            "relationshipWeightProperty": "time",
        }));
        assert_eq!(
            shell.output["communityConductances"]["10"].as_f64(),
            Some(direct.community_conductances[&10]),
        );

        let optimize = || graph.modularity_optimization().relationship_types(roads());
        let disabled = optimize().relationship_weight_property("disabled_weight").run().unwrap();
        assert_eq!(disabled.communities, [0, 1, 2]);
        assert_eq!(disabled.ran_iterations, 0);
        let error = optimize().relationship_weight_property("negative_weight").run().unwrap_err();
        assert!(error.to_string().contains("weight must be finite and non-negative"));
        let optimizer = optimize().relationship_weight_property("optional_weight");
        let optimized = optimizer.run().unwrap();
        let rows: Vec<_> = optimizer.stream_mapped().unwrap().collect();
        assert_eq!(rows.iter().map(|row| row.node_id).collect::<Vec<_>>(), [a, b, c]);
        assert_eq!(rows[0].community_id, rows[1].community_id);
        assert_ne!(rows[0].community_id, rows[2].community_id);
        assert_eq!(optimized.modularity, 0.0);
        let optimization_spec = MODULARITY_OPTIMIZATIONAlgorithmSpec::new("roads".into());
        let parsed = optimization_spec.parse_config(&serde_json::json!({
            "relationshipTypes": ["ROAD"],
            "relationshipWeightProperty": "optional_weight",
        })).unwrap();
        let evaluated = optimization_spec
            .execute(store.as_ref(), &parsed, &ExecutionContext::new("test")).unwrap();
        assert_eq!(evaluated.result().communities, optimized.communities);
        assert_eq!(evaluated.result().modularity, optimized.modularity);
        let leiden = || graph.leiden().relationship_types(roads());
        let seeds: Vec<_> = leiden()
            .seed_property("seed_label")
            .relationship_weight_property("disabled_weight")
            .stream_mapped()
            .unwrap()
            .map(|row| (row.node_id, row.community_id))
            .collect();
        assert_eq!(seeds, [(a, 21), (b, 10), (c, 20)]);
        let weighted = leiden()
            .seed_communities(vec![10, 20, 30])
            .relationship_weight_property("optional_weight")
            .run()
            .unwrap();
        assert_eq!(weighted.communities, [20, 20, 30]);
        let leiden_spec = LEIDENAlgorithmSpec::new("roads".into());
        let leiden_eval = leiden_spec.execute(
                store.as_ref(),
                &serde_json::json!({
                    "relationshipTypes": ["ROAD"],
                    "relationshipWeightProperty": "optional_weight",
                    "seedCommunities": [10, 20, 30]
                }),
                &ExecutionContext::new("test"),
            )
            .unwrap();
        assert_eq!(leiden_eval.result().communities, weighted.communities);
        assert_eq!(leiden_eval.result().modularity, weighted.modularity);
        assert!(matches!(
            leiden_spec.consume_result(leiden_eval, &ExecutionMode::WriteNodeProperty),
            Err(ConsumerError::UnsupportedMode(ExecutionMode::WriteNodeProperty))
        ));
        let louvain = || graph.louvain().relationship_types(roads()).seed_property("seed_label");
        for workers in [1, 4] {
            let initial: Vec<_> = louvain()
                .relationship_weight_property("disabled_weight")
                .concurrency(workers)
                .stream_mapped()
                .unwrap()
                .map(|row| (row.node_id, row.community_id))
                .collect();
            assert_eq!(initial, [(a, 21), (b, 10), (c, 20)]);
            let weighted = louvain()
                .relationship_weight_property("optional_weight")
                .concurrency(workers)
                .run()
                .unwrap();
            assert_eq!(weighted.data[0], weighted.data[1]);
            assert_ne!(weighted.data[0], weighted.data[2]);
            assert_eq!(weighted.data[2], 20);
        }
        let louvain_eval = LOUVAINAlgorithmSpec::new("roads".into())
            .execute(
                store.as_ref(),
                &serde_json::json!({
                    "relationshipTypes": ["ROAD"],
                    "relationshipWeightProperty": "disabled_weight",
                    "seedProperty": "seed_label"
                }),
                &ExecutionContext::new("test"),
            )
            .unwrap();
        assert_eq!(louvain_eval.result().data, [21, 10, 20]);
        let propagation = || {
            graph.label_propagation()
                .seed_property("seed_label")
                .node_weight_property("vote_strength")
                .concurrency(1)
                .max_iterations(1)
        };
        for (property, expected) in [("weight", 10), ("time", 20)] {
            let row = propagation()
                .relationship_weight_property(property)
                .stream_mapped()
                .unwrap()
                .find(|row| row.node_id == a)
                .unwrap();
            assert_eq!(row.label_id, expected, "{property}");
        }
        let labels: Vec<_> = propagation()
            .relationship_types(roads())
            .relationship_weight_property("optional_weight")
            .stream_mapped()
            .unwrap()
            .map(|row| (row.node_id, row.label_id))
            .collect();
        assert_eq!(labels, [(a, 10), (b, 10), (c, 20)]);
        let label_prop = LabelPropAlgorithmSpec::new("roads".into())
            .execute(
                store.as_ref(),
                &serde_json::json!({
                    "relationshipTypes": ["ROAD"],
                    "relationshipWeightProperty": "optional_weight",
                    "seedProperty": "seed_label",
                    "nodeWeightProperty": "vote_strength",
                    "concurrency": 1,
                    "maxIterations": 1
                }),
                &ExecutionContext::new("test"),
            )
            .unwrap();
        assert_eq!(label_prop.result().labels, [10, 10, 20]);
        for concurrency in [1, 4] {
            for (property, expected) in [
                ("weight", [a, a, c]),
                ("time", [a, a, a]),
                ("optional_weight", [a, a, c]),
            ] {
                let components: Vec<_> = graph.wcc()
                    .relationship_types(roads())
                    .relationship_weight_property(property)
                    .threshold(5.0)
                    .concurrency(concurrency)
                    .min_batch_size(1)
                    .stream_mapped()
                    .unwrap()
                    .map(|row| (row.node_id, row.component_id))
                    .collect();
                assert_eq!(
                    components,
                    [(a, expected[0].get()), (b, expected[1].get()), (c, expected[2].get())],
                    "{property} at concurrency {concurrency}",
                );
            }
        }
        let wcc = WCCAlgorithmSpec::new("roads".into())
            .execute(
                store.as_ref(),
                &serde_json::json!({
                    "relationshipTypes": ["ROAD"],
                    "relationshipWeightProperty": "optional_weight",
                    "threshold": 5.0
                }),
                &ExecutionContext::new("test"),
            )
            .unwrap();
        assert_eq!(wcc.result().components, [a.get(), a.get(), c.get()]);
        assert_eq!(wcc.result().component_count, 2);
        for (types, probability, expected) in [
            (roads(), 1.0, [(a, 3.0), (b, 0.0)]),
            (vec!["OTHER".into()], 1.0, [(a, 2.0), (b, 1.0)]),
            (roads(), 0.0, [(a, 1.0), (b, 1.0)]),
        ] {
            let seeds: Vec<_> = graph.celf()
                .relationship_types(types)
                .seed_set_size(2)
                .propagation_probability(probability)
                .stream_mapped()
                .unwrap()
                .map(|row| (row.node_id, row.spread))
                .collect();
            assert_eq!(seeds, expected);
        }
        let celf = CELFAlgorithmSpec::new("roads".into())
            .execute(
                store.as_ref(),
                &serde_json::json!({
                    "relationshipTypes": ["ROAD"],
                    "seedSetSize": 2,
                    "propagationProbability": 1.0
                }),
                &ExecutionContext::new("test"),
            )
            .unwrap();
        assert_eq!(celf.result().seed_set_nodes, [(a.get(), 3.0), (b.get(), 0.0)].into());
        let bridges: Vec<_> = graph.bridges().relationship_types(roads())
            .stream_mapped().unwrap().map(|row| (row.from, row.to)).collect();
        let points: Vec<_> = graph.articulation_points().relationship_types(roads())
            .stream_mapped().unwrap().map(|row| row.node_id).collect();
        assert_eq!(bridges, [(b, c)]);
        assert_eq!(points, [b]);
        assert_eq!(graph.bridges().stream_mapped().unwrap().count(), 0);
        assert_eq!(graph.articulation_points().stream_mapped().unwrap().count(), 0);

        let cut_config = serde_json::json!({ "relationshipTypes": ["ROAD"] });
        let bridge_eval = BRIDGESAlgorithmSpec::new("roads".into())
            .execute(store.as_ref(), &cut_config, &ExecutionContext::new("test")).unwrap();
        assert_eq!(bridge_eval.result().bridges.len(), 1);
        assert_eq!((bridge_eval.result().bridges[0].from, bridge_eval.result().bridges[0].to), (b.get(), c.get()));
        let point_eval = ARTICULATION_POINTSAlgorithmSpec::new("roads".into())
            .execute(store.as_ref(), &cut_config, &ExecutionContext::new("test")).unwrap();
        assert_eq!(point_eval.result().articulation_points, [b.get()]);
        let marks = GraphFacade::new(store.clone()).bridges().relationship_types(roads())
            .mutate("is_road_bridge").unwrap();
        assert_eq!(marks.summary.edges_updated, 3);
        assert!(!marks.updated_store.has_relationship_property(&RelationshipType::of("OTHER"), "is_road_bridge"));
        assert!(store.inverse_indexed_relationship_types().is_empty());
        let hits = |concurrency| {
            graph.hits()
                .relationship_types(roads())
                .concurrency(concurrency)
        };
        let rows: Vec<_> = hits(4).max_iterations(1).stream_mapped().unwrap().collect();
        let hub_norm = 17.0_f64.sqrt();
        let authority_norm = 65.0_f64.sqrt();
        for (row, expected) in rows.iter().zip([
            (a, 4.0 / hub_norm, 0.0),
            (b, 1.0 / hub_norm, 8.0 / authority_norm),
            (c, 0.0, 1.0 / authority_norm),
        ]) {
            assert_eq!(row.node_id, expected.0);
            assert!((row.hub_score - expected.1).abs() < 1e-12);
            assert!((row.authority_score - expected.2).abs() < 1e-12);
        }
        assert_eq!(rows.len(), 3);
        let single = hits(1).max_iterations(30).tolerance(1e-8);
        let parallel = hits(4).max_iterations(30).tolerance(1e-8);
        let stats = parallel.stats().unwrap();
        assert!(stats.converged && stats.iterations < 30);
        assert!(stats.iterations > hits(4).tolerance(0.5).stats().unwrap().iterations);
        for (left, right) in single.stream_mapped().unwrap().zip(parallel.stream_mapped().unwrap()) {
            assert_eq!(left.node_id, right.node_id);
            assert!((left.hub_score - right.hub_score).abs() < 1e-12);
            assert!((left.authority_score - right.authority_score).abs() < 1e-12);
        }
        let spec = HITSAlgorithmSpec::new("roads".into())
            .execute(
                store.as_ref(),
                &serde_json::json!({ "relationshipTypes": ["ROAD"], "maxIterations": 1 }),
                &ExecutionContext::new("test"),
            )
            .unwrap();
        assert_eq!(spec.result().iterations, 1);
        for ((&hub, &authority), row) in spec.result().hub_scores.iter()
            .zip(&spec.result().authority_scores)
            .zip(rows)
        {
            assert!((hub - row.hub_score).abs() < 1e-12);
            assert!((authority - row.authority_score).abs() < 1e-12);
        }
        for (direction, types, closeness, harmonic) in [
            ("outgoing", roads(), [0.0, 1.0, 2.0 / 3.0], [0.0, 0.5, 0.75]),
            ("incoming", roads(), [2.0 / 3.0, 1.0, 0.0], [0.75, 0.5, 0.0]),
            ("both", roads(), [2.0 / 3.0, 1.0, 2.0 / 3.0], [0.75, 1.0, 0.75]),
            ("outgoing", Vec::new(), [0.0, 1.0, 1.0], [0.0, 0.5, 1.0]),
        ] {
            let closeness_rows: Vec<_> = graph
                .closeness()
                .relationship_types(types.clone())
                .direction(direction)
                .stream_mapped()
                .unwrap()
                .map(|row| (row.node_id, row.score))
                .collect();
            let harmonic_rows: Vec<_> = graph
                .harmonic()
                .relationship_types(types)
                .direction(direction)
                .stream_mapped()
                .unwrap()
                .map(|row| (row.node_id, row.score))
                .collect();
            assert_eq!(closeness_rows, [(a, closeness[0]), (b, closeness[1]), (c, closeness[2])]);
            assert_eq!(harmonic_rows, [(a, harmonic[0]), (b, harmonic[1]), (c, harmonic[2])]);
        }
        let distance_config = serde_json::json!({
            "direction": "outgoing",
            "relationshipTypes": ["ROAD"]
        });
        let closeness = CLOSENESSAlgorithmSpec::new("roads".into())
            .execute(store.as_ref(), &distance_config, &ExecutionContext::new("test"))
            .unwrap();
        let harmonic = HARMONICAlgorithmSpec::new("roads".into())
            .execute(store.as_ref(), &distance_config, &ExecutionContext::new("test"))
            .unwrap();
        assert_eq!(closeness.result().centralities, [0.0, 1.0, 2.0 / 3.0]);
        assert_eq!(harmonic.result().centralities, [0.0, 0.5, 0.75]);
        let degree = GraphFacade::new(read_store.clone())
            .degree_centrality()
            .relationship_types(roads());
        for (orientation, property, expected) in [
            (DegreeOrientation::Natural, "weight", [10.0, 2.0, 0.0]),
            (DegreeOrientation::Natural, "time", [8.0, 6.0, 0.0]),
            (DegreeOrientation::Reverse, "weight", [0.0, 10.0, 2.0]),
            (DegreeOrientation::Undirected, "weight", [10.0, 12.0, 2.0]),
        ] {
            let rows: Vec<_> = GraphFacade::new(read_store.clone())
                .degree_centrality()
                .relationship_types(roads())
                .orientation(orientation)
                .relationship_weight_property(property)
                .stream_mapped()
                .unwrap()
                .map(|row| (row.node_id, row.score))
                .collect();
            assert_eq!(rows, [(a, expected[0]), (b, expected[1]), (c, expected[2])]);
        }
        let counts: Vec<_> = degree
            .relationship_weight_property("weight")
            .weighted(false)
            .stream_mapped()
            .unwrap()
            .map(|row| (row.node_id, row.score))
            .collect();
        assert_eq!(counts, [(a, 2.0), (b, 1.0), (c, 0.0)]);
        let degree = DEGREE_CENTRALITYAlgorithmSpec::new("roads".into())
            .execute(
                store.as_ref(),
                &serde_json::json!({
                    "orientation": "reverse",
                    "normalize": true,
                    "relationshipTypes": ["ROAD"],
                    "relationshipWeightProperty": "time"
                }),
                &ExecutionContext::new("test"),
            )
            .unwrap();
        assert_eq!(degree.result().centralities, [0.0, 1.0, 0.75]);
        for (direction, types, sample, expected) in [
            ("outgoing", roads(), Some(1), 1.0),
            ("incoming", roads(), Some(1), 0.0),
            ("incoming", roads(), None, 1.0),
            ("both", roads(), None, 1.0),
            ("outgoing", Vec::new(), Some(1), 0.0),
        ] {
            let rows: Vec<_> = GraphFacade::new(read_store.clone())
                .betweenness()
                .direction(direction)
                .relationship_types(types)
                .relationship_weight_property(Some("weight".into()))
                .sampling_size(sample)
                .stream_mapped()
                .unwrap()
                .map(|row| (row.node_id, row.score))
                .collect();
            assert_eq!(rows, [(a, 0.0), (b, expected), (c, 0.0)], "{direction}");
        }
        let betweenness = BETWEENNESSAlgorithmSpec::new("roads".into())
            .execute(
                store.as_ref(),
                &serde_json::json!({
                    "direction": "outgoing",
                    "samplingSize": 1,
                    "relationshipTypes": ["ROAD"],
                    "relationshipWeightProperty": "weight"
                }),
                &ExecutionContext::new("test"),
            )
            .unwrap();
        assert_eq!(betweenness.result().centralities, [0.0, 1.0, 0.0]);
        for concurrency in [1, 4] {
            for (property, road_weight) in [("weight", 10.0), ("time", 8.0)] {
                let scores: std::collections::HashMap<_, _> = GraphFacade::new(read_store.clone())
                    .pagerank()
                    .relationship_weight_property(property)
                    .damping_factor(0.5)
                    .iterations(5)
                    .concurrency(concurrency)
                    .stream_mapped()
                    .unwrap()
                    .map(|row| (row.node_id, row.score))
                    .collect();
                let share = road_weight / (road_weight + 0.5);
                for (node, expected) in [
                    (a, 0.5),
                    (b, 0.5 + 0.25 * share),
                    (c, 1.0 - 0.125 * share),
                ] {
                    assert!((scores[&node] - expected).abs() < 1e-12, "{property} at {node}");
                }
            }
        }
        let pagerank = PAGERANKAlgorithmSpec::new("roads".into())
            .execute(
                store.as_ref(),
                &serde_json::json!({
                    "relationshipTypes": ["ROAD"],
                    "relationshipWeightProperty": "weight",
                    "dampingFactor": 0.5,
                    "maxIterations": 5
                }),
                &ExecutionContext::new("test"),
            )
            .unwrap();
        assert_eq!(pagerank.result().scores, [0.5, 0.75, 0.875]);
        let text_pagerank_weight = GraphFacade::new(read_store.clone())
            .pagerank()
            .relationship_types(roads())
            .relationship_weight_property("note")
            .stream_mapped();
        assert!(matches!(
            text_pagerank_weight,
            Err(AlgorithmError::InvalidGraph(message)) if message.contains("must be numeric")
        ));
        let pcst = |property| {
            PCSTreeBuilder::new(read_store.clone())
                .prize_property("prize")
                .relationship_types(roads())
                .relationship_weight_property(property)
        };
        let selected = pcst("weight").stats().unwrap();
        assert_eq!(selected.node_count, 3);
        assert_eq!(selected.total_prize, 15.0);
        assert_eq!(selected.total_cost, 3.0);
        assert_eq!(selected.net_value, 12.0);
        let rows: Vec<_> = pcst("time").stream().unwrap().collect();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].node, c.get());
        assert_eq!(rows[0].parent, None);
        for (property, bc_cost, ab_cost) in [("weight", 2.0, 1.0), ("time", 6.0, 1.0)] {
            let rows: Vec<_> = SteinerTreeBuilder::new(read_store.clone())
                .source_mapped_node(c)
                .target_mapped_nodes(vec![a, b])
                .relationship_types(roads())
                .relationship_weight_property(property)
                .delta(100.0)
                .stream_mapped()
                .unwrap()
                .map(|row| (row.node, row.parent, row.cost_to_parent))
                .collect();
            assert_eq!(
                rows,
                [(a, Some(b), ab_cost), (b, Some(c), bc_cost), (c, None, 0.0)]
            );
        }
        for concurrency in [1, 4] {
            for (property, costs) in [
                ("weight", [0.0, 9.0, 11.0]),
                ("time", [0.0, 7.0, 13.0]),
            ] {
                let path = DagLongestPathBuilder::new(read_store.clone())
                    .relationship_types(roads())
                    .weight_property(property)
                    .concurrency(concurrency)
                    .stream()
                    .unwrap()
                    .find(|path| path.target_node == c)
                    .unwrap();
                assert_eq!(path.node_ids, [a, b, c]);
                assert_eq!(path.costs, costs);
                assert_eq!(path.total_cost, costs[2]);
            }
        }
        let text_weight = DagLongestPathBuilder::new(read_store.clone())
            .relationship_types(roads())
            .weight_property("note")
            .stream();
        assert!(matches!(
            text_weight,
            Err(AlgorithmError::InvalidGraph(message)) if message.contains("must be numeric")
        ));
        let walks: Vec<_> = RandomWalkFacade::new(read_store)
            .source_mapped_nodes(vec![b])
            .walks_per_node(2)
            .walk_length(5)
            .concurrency(2)
            .stream_mapped()
            .unwrap()
            .collect();
        assert_eq!(walks.len(), 2);
        assert!(walks.iter().all(|row| row.path == [b, c]));
        let invalid_walk = RandomWalkFacade::new(store.clone())
            .source_nodes(vec![u64::MAX])
            .stream_mapped();
        assert!(matches!(
            invalid_walk,
            Err(AlgorithmError::InvalidGraph(_))
        ));
        let visited = DfsFacade::new(store).source_node(a).target_node(c)
            .stream_mapped().unwrap().find(|row| row.target == c).unwrap();
        assert_eq!(visited.source, a);
    }

    #[test]
    fn parquet_scc_respects_direction_and_link_selection() {
        use crate::algo::scc::SCCAlgorithmSpec;
        use crate::collections::dataframe::pl::df;
        use crate::collections::dataset::base_frame::{
            graph_source::{GraphSources, LinkSource, NodeSource},
            link_store::LinkStore,
            node_store::NodeStore,
        };
        use crate::procedures::GraphFacade;
        use crate::projection::eval::algorithm::{AlgorithmSpec, ExecutionContext};
        use crate::types::graph_store::{GraphSnapshotIdentity, GraphStoreRead};

        let dot = Dot::new();
        let node_path = dot.0.join("nodes.parquet");
        let link_path = dot.0.join("links.parquet");
        let nodes = GDSDataFrame::new(df!("id" => ["a", "b", "c", "isolated"]).unwrap());
        let links = GDSDataFrame::new(df!(
            "id" => ["ab", "bc", "ba"],
            "source" => ["a", "b", "b"],
            "target" => ["b", "c", "a"],
            "kind" => ["FORWARD", "FORWARD", "RETURN"],
        ).unwrap());
        parquet::write_table(&node_path, &nodes).unwrap();
        parquet::write_table(&link_path, &links).unwrap();
        let nodes = NodeStore::open(&node_path).unwrap();
        let links = LinkStore::open(&link_path, nodes.nodes()).unwrap();
        let sources = GraphSources::new(
            NodeSource::from_lazy(nodes.nodes().lazy()).unwrap(),
            LinkSource::from_lazy(links.links().lazy()).unwrap(),
        );
        let projected = sources
            .collect_graph_store(GraphSnapshotIdentity::new("routes", "scc", 0))
            .unwrap();
        let [a, b, c, isolated] =
            ["a", "b", "c", "isolated"].map(|id| projected.mapped_node_id(id).unwrap());
        let store = projected.store();
        let read_store: std::sync::Arc<dyn GraphStoreRead> = store.clone();
        assert!(read_store.inverse_indexed_relationship_types().is_empty());
        let graph = GraphFacade::new(read_store);
        for (types, labels) in [
            (vec!["FORWARD".to_owned()], [a, b, c, isolated]),
            (Vec::new(), [a, a, c, isolated]),
        ] {
            let result: Vec<_> = graph.scc()
                .relationship_types(types)
                .stream_mapped()
                .unwrap()
                .map(|row| (row.node_id, row.component_id))
                .collect();
            assert_eq!(result, [a, b, c, isolated].into_iter().zip(labels).collect::<Vec<_>>());
        }
        assert_eq!(graph.wcc().stats().unwrap().component_count, 2);

        let filtered = SCCAlgorithmSpec::new("routes".into())
            .execute(
                store.as_ref(),
                &serde_json::json!({ "relationshipTypes": ["FORWARD"] }),
                &ExecutionContext::new("test"),
            )
            .unwrap();
        assert_eq!(filtered.result().components, [a.get(), b.get(), c.get(), isolated.get()]);
    }

    #[test]
    fn link_property_table_round_trips_and_is_removed_when_the_stage_is_rewritten() {
        use crate::collections::dataset::link::object::LinkColumn;

        let table = tbl_def!(
            (id: ["ab", "bc"]),
            (source: ["a", "b"]),
            (target: ["b", "c"]),
            (weight: i64 => [2, 3]),
        )
        .unwrap();
        let link = Link::from_column(LinkColumn::from_dataframe(table).unwrap());
        let dot = Dot::new();
        let folder = FrameFolder::open(&dot.0).unwrap();
        let written = folder.write_concept_files("bf", 0, &link).unwrap();
        let properties = folder.file("bf", "link", 0, "properties.parquet");
        assert!(properties.is_file());
        assert_eq!((OCULUS.a.concept.u.read)(&folder, "bf", 0).unwrap().fingerprint(), written.fingerprint);

        let mut restored = folder.read_concept::<Link>("bf", 0).unwrap();
        assert_eq!(restored.column().unwrap().get(1).unwrap().target(), "c");
        assert!(restored.find("b", 0, None).unwrap());
        let value = restored.current_record(0).unwrap();
        assert_eq!(value.id(), "bc");
        assert!(matches!(
            value.property("weight").unwrap(),
            crate::collections::dataframe::pl::AnyValue::Int64(3)
        ));

        let deferred = Link::new(link.lazyframe().clone());
        folder.write_concept_files("bf", 0, &deferred).unwrap();
        assert!(!properties.exists());
        assert!(folder.read_concept::<Link>("bf", 0).unwrap().column().is_none());
    }

    #[test]
    fn managed_path_objects_round_trip_on_disk_and_missing_tables_are_refused() {
        use crate::collections::dataframe::pl::{DataFrame, DataType, NamedFrom, Series};
        use crate::collections::dataset::base_frame::graph_source::{GraphSources, NodeSource, LinkSource};
        use crate::collections::dataset::path::pattern::Pattern;
        use crate::procedures::community::wcc::WccFacade;
        use crate::projection::RelationshipType;
        use crate::types::graph_store::{GraphSnapshotIdentity, GraphStoreRead};
        let nodes = GDSDataFrame::new(DataFrame::new(2, vec![
            Series::new("id".into(), ["b", "a"]).into(),
            Series::new("community".into(), [None, Some(7_i64)]).into(),
            Series::new("title".into(), [Some("Bee"), None]).into(),
        ]).unwrap());
        let links = GDSDataFrame::new(DataFrame::new(1, vec![
            Series::new("id".into(), ["ab"]).into(),
            Series::new("source".into(), ["a"]).into(),
            Series::new("target".into(), ["b"]).into(),
        ]).unwrap());
        let sources = GraphSources::new(NodeSource::from_lazy(nodes.lazy()).unwrap(), LinkSource::from_lazy(links.lazy()).unwrap());
        let mut start = Node::new(nodes.clone());
        start.set_identity(Some(lit("a")));
        let mut pattern = Pattern::new();
        pattern.add_element(start).unwrap();
        pattern.add_element(Link::new(links.lazy())).unwrap();
        pattern.add_element(Node::new(nodes)).unwrap();
        let mut path = BasePath::from_graph(sources);
        path.add_pattern(pattern);
        let dot = Dot::new();
        let folder = FrameFolder::open(&dot.0).unwrap();
        folder.write_concept_files("bf", 0, &path).unwrap();
        assert_eq!((OCULUS.a.concept.m.read)(&folder, "bf", 0).unwrap().fingerprint(), path.fingerprint().unwrap());
        let mut restored: BasePath = folder.read_concept("bf", 0).unwrap();
        let loaded_graph = restored.graph_sources().unwrap()
            .collect_graph_store(GraphSnapshotIdentity::new("graph", "stored-path", 0)).unwrap();
        let a = loaded_graph.mapped_node_id("a").unwrap().get();
        let b = loaded_graph.mapped_node_id("b").unwrap().get();
        let store = loaded_graph.store();
        let communities = store.node_property_values("community").unwrap();
        assert_eq!(communities.long_value(a).unwrap(), 7);
        assert!(!communities.has_value(b));
        let titles = store.node_property_values("title").unwrap();
        let titles = titles.polars_column().unwrap();
        assert_eq!(titles.dtype(), &DataType::String);
        assert_eq!(titles.str().unwrap().get(b as usize), Some("Bee"));
        assert_eq!(titles.str().unwrap().get(a as usize), None);
        let assigned: Vec<_> = WccFacade::new(store).seed_property("community")
            .stream().unwrap().map(|row| row.component_id).collect();
        assert_eq!(assigned, [7, 7]);
        let projection = folder
            .concept_frames::<BasePath>("bf", 0)
            .unwrap()
            .graph_sources::<BasePath>("definition")
            .unwrap()
            .collect_graph_store(GraphSnapshotIdentity::new("path-definition", "test", 0))
            .unwrap();
        assert!(projection.mapped_node_id("path").is_some());
        assert_eq!(
            projection.store().relationship_count_for_type(&RelationshipType::of("USES_GRAPH")),
            1
        );
        assert_eq!(restored.patterns().patterns().len(), 1);
        assert!(restored.next_match().unwrap());
        assert!(!restored.next_match().unwrap());
        let index = folder.file("bf", "path", 0, "objects.parquet");
        fs::remove_file(&index).unwrap();
        assert!(matches!(folder.read_concept::<BasePath>("bf", 0), Err(FrameFolderError::Missing { .. })));
        folder.write_concept_files("bf", 0, &path).unwrap();
        let appearance = folder.file("bf", "path", 0, "pattern_0_element_0_appearance.parquet");
        fs::remove_file(&appearance).unwrap();
        assert!(matches!(folder.read_concept::<BasePath>("bf", 0), Err(FrameFolderError::Missing { .. })));
        let plan_only = BasePath::new(path.plan().clone());
        folder.write_concept_files("bf", 0, &plan_only).unwrap();
        let legacy: BasePath = folder.read_concept("bf", 0).unwrap();
        assert!(legacy.graph_sources().is_none());
        assert!(legacy.patterns().patterns().is_empty());
        assert_eq!(folder.concept_frame_files::<BasePath>("bf", 0).unwrap().len(), 1);
    }

}
