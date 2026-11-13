//! The Frame folder: a Dataset persisted as a point.
//!
//! A Dataset is a folder, a "dot". Beside its visible content sits one hidden
//! `.frame/` holding the three Frames, each with its triad:
//!
//! ```text
//! .frame/
//! ├── frame.json              manifest: version and the three triads
//! ├── bf/  dataframe/ lazyframe/ plan/            <GDSDataFrame, GDSLazyFrame, GDSPlan>
//! ├── mf/  model/ feature/ plan/ admission/ image/   <Model, Feature, Plan>
//! ├── lf/  corpus/ language/ logic/               <Corpus, Language, Logic>
//! └── history/                one record per stage: the stream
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
//! `lf/` is laid out but empty: the LogicFrame is not built yet.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::collections::dataframe::pl::PolarsError;
use crate::collections::dataframe::{GDSDataFrame, GDSFrameError, GDSLazyFrame, GDSPlan};
use crate::collections::dataset::base_frame::BaseFrame;
use crate::collections::dataset::core::frame::{ConceptDriver, ConceptFrames, FrameError};
use crate::collections::dataset::core::dag::Dag;
use crate::collections::dataset::corpus::{Corpus, CorpusFrames, LayerForm};
use crate::collections::dataset::feature::featstruct::{
    format_featstruct, parse_featstruct, FeatStruct,
};
use crate::collections::dataset::feature::Feature;
use crate::collections::dataset::lab::compile::OntologyDataFrameImage;
use crate::collections::dataset::language::module::{LanguageModule, ModuleRecord};
use crate::collections::dataset::logic::{
    Calculus, Formula, Logic, ModuleRefusal, ProofTrace, Replay,
};
use crate::collections::dataset::logic_frame::{
    lf_fingerprint, replay_proof, LogicFrame, LogicFrameError,
};
use crate::collections::dataset::meta_frame::{
    MetaFrame, MetaFrameError, MetaFrameMaterialization, PersistentModel,
};
use crate::collections::dataset::model::appropriateness::MeaningSchema;
use crate::collections::dataset::model::prep::{FeatureMark, MarkRequirement};
use crate::collections::dataset::model::ModelSpec;
use crate::collections::dataset::plan::{EvalMode, Plan, PlanEnv, PlanSource, Step};
use crate::collections::dataset::Dataset;
use crate::collections::io::parquet;
use crate::form::program::ProgramFeatureKind;

/// The hidden folder inside a dot.
pub const FRAME_DIR: &str = ".frame";

const VERSION: u32 = 1;

/// The three Frames and the folders of each triad.
const LAYOUT: [(&str, &[&str]); 3] = [
    ("bf", &["dataframe", "lazyframe", "plan"]),
    ("mf", &["model", "feature", "plan", "admission", "image"]),
    ("lf", &["corpus", "language", "logic"]),
];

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
    /// A Concept's frames could not be made or read back: its own refusal, with its ground.
    Concept(FrameError),
    MetaFrame(MetaFrameError),
    Malformed {
        path: PathBuf,
        reason: String,
    },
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
            Self::NoStages => write!(f, "the .frame has no stage to resume from"),
            Self::PlanNotRestorable { stage, steps } => write!(
                f,
                "stage {stage}'s Plan has raw-expression steps ({}) and cannot be restored: name a Feature instead",
                steps.join(", ")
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

#[derive(Debug, Serialize, Deserialize)]
struct Manifest {
    version: u32,
    frames: Vec<(String, Vec<String>)>,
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

/// A step of a Feature-based Plan, as persisted. A raw-expression step is recorded
/// by its kind only, so the Plan is known not to be restorable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
enum StepRecord {
    Project { columns: Vec<String> },
    SelectWhere { feature: String },
    Raw { kind: String },
}

/// The Plan as written to `mf/plan/*.json`.
#[derive(Debug, Serialize, Deserialize)]
struct PlanRecord {
    name: Option<String>,
    steps: Vec<StepRecord>,
}

/// The Persistent Model as written to `mf/model/`.
#[derive(Debug, Serialize, Deserialize)]
struct ModelRecord {
    spec: ModelSpec,
    schema: Option<MeaningSchema>,
    /// The essence the stage began with.
    seed: Option<String>,
    /// The essence its doing evidenced.
    essence: Option<String>,
}

/// One Feature as written to `mf/feature/`.
#[derive(Debug, Serialize, Deserialize)]
struct FeatureRecord {
    name: String,
    modality: String,
    mark: Option<String>,
    /// `required` or `optional`.
    requirement: String,
    status: String,
}

/// The `.frame/` folder of a dot.
#[derive(Debug, Clone)]
pub struct FrameFolder {
    frame: PathBuf,
}

impl FrameFolder {
    /// Open the `.frame/` folder of `dot`, laying it out if it is not there yet.
    pub fn open(dot: impl AsRef<Path>) -> Result<Self, FrameFolderError> {
        let frame = dot.as_ref().join(FRAME_DIR);
        for (name, triad) in LAYOUT {
            for folder in triad {
                fs::create_dir_all(frame.join(name).join(folder))?;
            }
        }
        fs::create_dir_all(frame.join("history"))?;

        let manifest = frame.join("frame.json");
        if manifest.exists() {
            let found: Manifest = serde_json::from_slice(&fs::read(&manifest)?)?;
            if found.version != VERSION {
                return Err(FrameFolderError::Version {
                    found: found.version,
                });
            }
        } else {
            let manifest_body = Manifest {
                version: VERSION,
                frames: LAYOUT
                    .iter()
                    .map(|(name, triad)| {
                        (
                            (*name).to_string(),
                            triad.iter().map(|f| (*f).to_string()).collect(),
                        )
                    })
                    .collect(),
            };
            fs::write(&manifest, serde_json::to_vec_pretty(&manifest_body)?)?;
        }
        Ok(Self { frame })
    }

    /// The `.frame/` directory.
    pub fn path(&self) -> &Path {
        &self.frame
    }

    fn file(&self, frame: &str, folder: &str, stage: usize, extension: &str) -> PathBuf {
        self.frame
            .join(frame)
            .join(folder)
            .join(format!("{stage:04}.{extension}"))
    }

    fn record_path(&self, stage: usize) -> PathBuf {
        self.frame.join("history").join(format!("{stage:04}.json"))
    }

    /// How many stages have been written.
    pub fn stage_count(&self) -> Result<usize, FrameFolderError> {
        let mut count = 0;
        while self.record_path(count).exists() {
            count += 1;
        }
        Ok(count)
    }

    /// Write one stage across the Frames. Refused when it does not begin where the
    /// previous stage ended. Its `history/` record is written last.
    pub fn write_stage(
        &self,
        materialization: &MetaFrameMaterialization,
    ) -> Result<usize, FrameFolderError> {
        let stage = self.stage_count()?;
        let record = materialization
            .history()
            .last()
            .expect("a materialization records its own stage");
        if stage > 0 {
            let previous = self.record(stage - 1)?;
            if previous.end != record.beginning {
                return Err(FrameFolderError::Chain {
                    stage,
                    expected: previous.end,
                    found: record.beginning.clone(),
                });
            }
        }

        // bf: the Base, its three members: what appeared, the Features' deferred
        // computation of the source, and the lowered plan that realized it.
        let base = materialization.base();
        parquet::write_table(&self.file("bf", "dataframe", stage, "parquet"), base.dataframe())?;
        fs::write(
            self.file("bf", "lazyframe", stage, "dsl"),
            base.lazyframe().plan().to_bytes()?,
        )?;
        fs::write(self.file("bf", "plan", stage, "dsl"), base.plan().to_bytes()?)?;
        let explain = format!(
            "-- authored --\n{}\n\n-- optimized --\n{}\n",
            materialization.lowered().explain(false)?,
            materialization.optimized()?.explain()
        );
        fs::write(self.file("bf", "plan", stage, "explain.txt"), explain)?;

        // mf: the Concept, Model, Feature and Plan, and the account of the doing.
        let persistent = materialization.persistent_model();
        let model = ModelRecord {
            spec: persistent.spec,
            schema: persistent.schema,
            seed: materialization
                .meta_frame()
                .essence()
                .seed
                .as_ref()
                .map(format_featstruct),
            essence: persistent.essence.as_ref().map(format_featstruct),
        };
        fs::write(
            self.file("mf", "model", stage, "json"),
            serde_json::to_vec_pretty(&model)?,
        )?;
        let admission = materialization.admission();
        let features: Vec<FeatureRecord> = materialization
            .meta_frame()
            .essence()
            .features
            .iter()
            .enumerate()
            .map(|(index, marked)| {
                let name = marked
                    .feature
                    .name()
                    .map(str::to_string)
                    .unwrap_or_else(|| format!("feature-{index}"));
                let status = admission
                    .refused()
                    .iter()
                    .find(|refusal| refusal.feature == name)
                    .map(|refusal| refusal.reason.as_str().to_string())
                    .unwrap_or_else(|| "admitted".to_string());
                FeatureRecord {
                    name,
                    modality: format!("{:?}", marked.modality),
                    mark: marked.mark.as_ref().map(format_featstruct),
                    requirement: match marked.requirement {
                        MarkRequirement::Required => "required",
                        MarkRequirement::Optional => "optional",
                    }
                    .to_string(),
                    status,
                }
            })
            .collect();
        fs::write(
            self.file("mf", "feature", stage, "json"),
            serde_json::to_vec_pretty(&features)?,
        )?;
        // The Features' dependencies, as the DAG table: (feature, the Feature it needs).
        let dependencies = materialization
            .meta_frame()
            .dependencies()
            .frame()
            .map_err(|error| FrameFolderError::Frame(error.to_string()))?;
        parquet::write_table(
            &self.file("mf", "feature", stage, "dependencies.parquet"),
            &dependencies,
        )?;
        let plan = materialization.meta_frame().plan();
        fs::write(self.file("mf", "plan", stage, "txt"), plan.describe_steps())?;
        let plan_record = PlanRecord {
            name: plan.name().map(str::to_string),
            steps: plan
                .steps()
                .iter()
                .map(|step| match step {
                    Step::Project(columns) => StepRecord::Project {
                        columns: columns.clone(),
                    },
                    Step::SelectWhere(feature) => StepRecord::SelectWhere {
                        feature: feature.clone(),
                    },
                    other => StepRecord::Raw {
                        kind: other.kind_name().to_string(),
                    },
                })
                .collect(),
        };
        fs::write(
            self.file("mf", "plan", stage, "json"),
            serde_json::to_vec_pretty(&plan_record)?,
        )?;
        parquet::write_table(
            &self.file("mf", "admission", stage, "parquet"),
            &admission.refusals_frame()?,
        )?;
        fs::write(
            self.file("mf", "image", stage, "json"),
            serde_json::to_vec_pretty(materialization.image())?,
        )?;

        // history: the vijnana, last, so that a stage exists when its record does.
        let entry = StageEntry {
            stage,
            model: record.model.clone(),
            plan: record.plan.clone(),
            beginning: record.beginning.clone(),
            end: record.end.clone(),
            rows: record.rows,
            columns: record.columns.clone(),
            admitted: admission.admitted().to_vec(),
            refused: admission
                .refused()
                .iter()
                .map(|refusal| RefusedEntry {
                    feature: refusal.feature.clone(),
                    reason: refusal.reason.as_str().to_string(),
                    ground: refusal.ground.clone(),
                })
                .collect(),
            essence: record.essence.as_ref().map(format_featstruct),
            mode: format!("{:?}", materialization.mode()),
        };
        fs::write(self.record_path(stage), serde_json::to_vec_pretty(&entry)?)?;
        Ok(stage)
    }

    fn record(&self, stage: usize) -> Result<StageEntry, FrameFolderError> {
        let path = self.record_path(stage);
        if !path.exists() {
            return Err(FrameFolderError::Missing { path });
        }
        Ok(serde_json::from_slice(&fs::read(path)?)?)
    }

    /// Every stage's record, oldest first.
    pub fn records(&self) -> Result<Vec<StageEntry>, FrameFolderError> {
        (0..self.stage_count()?).map(|s| self.record(s)).collect()
    }

    pub fn read_appearance(&self, stage: usize) -> Result<GDSDataFrame, FrameFolderError> {
        let path = self.file("bf", "dataframe", stage, "parquet");
        if !path.exists() {
            return Err(FrameFolderError::Missing { path });
        }
        Ok(parquet::read_table(&path)?)
    }

    /// The refusals of a stage as a DataFrame with `feature`, `reason`, `ground`.
    pub fn read_refusals(&self, stage: usize) -> Result<GDSDataFrame, FrameFolderError> {
        let path = self.file("mf", "admission", stage, "parquet");
        if !path.exists() {
            return Err(FrameFolderError::Missing { path });
        }
        Ok(parquet::read_table(&path)?)
    }

    /// A Concept's frames, written for a stage under `<level>/<concept>/`, one Parquet file per frame. The stage must already be
    /// written: a Concept is persisted *with* a stage. The frames are checked against the Concept's schemas as they are made.
    pub fn write_concept<D: ConceptDriver>(
        &self,
        level: &str,
        stage: usize,
        concept: &D,
    ) -> Result<(), FrameFolderError> {
        if stage >= self.stage_count()? {
            return Err(FrameFolderError::Missing {
                path: self.record_path(stage),
            });
        }
        let frames = concept.to_frames()?;
        D::check(&frames)?;
        for (name, frame) in frames.iter() {
            parquet::write_table(
                &self.file(level, D::CONCEPT, stage, &format!("{name}.parquet")),
                frame,
            )?;
        }
        Ok(())
    }

    /// A Concept read back from the frames a stage kept. Reading is checking: a missing file is `Missing`, and a
    /// frame the Concept refuses is [`FrameFolderError::Concept`] with its ground.
    pub fn read_concept<D: ConceptDriver>(
        &self,
        level: &str,
        stage: usize,
    ) -> Result<D, FrameFolderError> {
        let mut frames = ConceptFrames::new();
        for schema in D::schemas() {
            let path = self.file(level, D::CONCEPT, stage, &format!("{}.parquet", schema.name()));
            if !path.exists() {
                return Err(FrameFolderError::Missing { path });
            }
            frames = frames.with(schema.name(), parquet::read_table(&path)?);
        }
        Ok(D::from_frames(&frames)?)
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
    /// and the layer Forms in `lf/corpus`, the Language modules in `lf/language`, and the Logic with
    /// its refusals and the formulas in `lf/logic`, with the `lf` Beginning and End.
    pub fn write_logic_frame(&self, frame: &LogicFrame) -> Result<usize, FrameFolderError> {
        let realized = frame.realized().ok_or_else(|| FrameFolderError::Malformed {
            path: self.frame.clone(),
            reason: "this LogicFrame has no realized stage to write (it was not made by build, open or then)"
                .to_string(),
        })?;
        let lf = |error: LogicFrameError| FrameFolderError::Frame(error.to_string());
        let stage = self.write_stage(realized)?;
        self.write_corpus(stage, frame.corpus(), frame.layers())?;
        let modules: Vec<ModuleRecord> = frame
            .language()
            .iter()
            .map(LanguageModule::to_record)
            .collect();
        fs::write(
            self.file("lf", "language", stage, "json"),
            serde_json::to_vec_pretty(&modules)?,
        )?;
        let record = LogicRecord {
            stage,
            beginning: frame.lf_beginning().to_string(),
            end: frame.lf_end().map_err(lf)?,
            logic: frame.logic().fingerprint(),
            admitted: frame
                .logic()
                .modules()
                .iter()
                .map(|m| m.id().to_string())
                .collect(),
            edges: frame.logic().dag().edges(),
            refused: frame
                .refused_modules()
                .iter()
                .map(|r| RefusedModuleRecord {
                    module: r.module.clone(),
                    reason: r.reason.as_str().to_string(),
                    ground: r.ground.clone(),
                })
                .collect(),
            formulas: frame
                .formulas()
                .iter()
                .map(|f| FormulaRecord {
                    kind: f.kind.as_str().to_string(),
                    text: f.text.clone(),
                    source: f.source.clone(),
                })
                .collect(),
            proofs: frame.proofs().iter().map(ProofRecord::of).collect(),
        };
        fs::write(
            self.file("lf", "logic", stage, "json"),
            serde_json::to_vec_pretty(&record)?,
        )?;
        Ok(stage)
    }

    /// The `lf` record of a stage: its Beginning and End, the Logic's fingerprint and order, its
    /// refusals and its formulas.
    pub fn read_logic_record(&self, stage: usize) -> Result<LogicRecord, FrameFolderError> {
        let path = self.file("lf", "logic", stage, "json");
        if !path.exists() {
            return Err(FrameFolderError::Missing { path });
        }
        Ok(serde_json::from_slice(&fs::read(&path)?)?)
    }

    /// The Language modules written with a stage. Each is checked: a module whose content, ports or
    /// provenance no longer give its stored fingerprint is refused.
    pub fn read_modules(&self, stage: usize) -> Result<Vec<LanguageModule>, FrameFolderError> {
        let path = self.file("lf", "language", stage, "json");
        if !path.exists() {
            return Err(FrameFolderError::Missing { path });
        }
        let records: Vec<ModuleRecord> = serde_json::from_slice(&fs::read(&path)?)?;
        records
            .into_iter()
            .map(|record| {
                LanguageModule::from_record(record).map_err(|error| FrameFolderError::Malformed {
                    path: path.clone(),
                    reason: error.to_string(),
                })
            })
            .collect()
    }

    /// Everything a stage kept at the `lf` level, read back and checked: the modules against their
    /// fingerprints, the Logic re-admitted from them against the stored Corpus (its fingerprint must
    /// be the stored one), and the `lf` End recomputed from the Corpus base, the Logic and the formulas.
    pub fn read_lf(&self, stage: usize) -> Result<StoredLf, FrameFolderError> {
        let record = self.read_logic_record(stage)?;
        let CorpusFrames { corpus, layers } = self.read_concept("lf", stage)?;
        let modules = self.read_modules(stage)?;
        let path = self.file("lf", "logic", stage, "json");
        let malformed = |reason: String| FrameFolderError::Malformed {
            path: path.clone(),
            reason,
        };
        let admission = Logic::admit_all(modules.clone(), Some(&corpus))
            .map_err(|error| malformed(error.to_string()))?;
        if admission.logic.fingerprint() != record.logic {
            return Err(malformed(format!(
                "the Logic re-admitted from the stored modules gives {} but {} was stored",
                admission.logic.fingerprint(),
                record.logic
            )));
        }
        let formulas = record
            .formulas
            .iter()
            .map(|f| {
                ProgramFeatureKind::parse(&f.kind)
                    .map(|kind| Formula::new(kind, f.text.clone(), f.source.clone()))
                    .ok_or_else(|| malformed(format!("unknown formula kind `{}`", f.kind)))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let proofs = record
            .proofs
            .iter()
            .cloned()
            .map(|p| {
                let calculus = p.calculus.clone();
                p.into_proof()
                    .ok_or_else(|| malformed(format!("unknown calculus `{calculus}`")))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let end = lf_fingerprint(&corpus, &layers, &admission.logic, &formulas, &proofs)
            .map_err(|error| malformed(error.to_string()))?;
        if end != record.end {
            return Err(FrameFolderError::Tampered {
                stage,
                expected: record.end,
                found: end,
            });
        }
        Ok(StoredLf {
            record,
            corpus,
            layers,
            modules,
            logic: admission.logic,
            refused: admission.refused,
            formulas,
            proofs,
        })
    }

    /// Resume a LogicFrame from the last stage: the Persistent Model and appearance (as
    /// [`FrameFolder::resume`]) and the `lf` level, read back and checked.
    pub fn resume_logic(&self) -> Result<ResumedLogic, FrameFolderError> {
        let resumed = self.resume()?;
        let lf = self.read_lf(resumed.stage)?;
        Ok(ResumedLogic { resumed, lf })
    }

    /// The dependencies among a stage's Features, as the DAG they were written as.
    pub fn read_dependencies(&self, stage: usize) -> Result<Dag<String>, FrameFolderError> {
        let path = self.file("mf", "feature", stage, "dependencies.parquet");
        if !path.exists() {
            return Err(FrameFolderError::Missing { path });
        }
        Dag::from_frame(&parquet::read_table(&path)?)
            .map_err(|error| FrameFolderError::Frame(error.to_string()))
    }

    /// The Features' deferred computation of a stage's source, before the Plan.
    pub fn read_lazyframe(&self, stage: usize) -> Result<GDSLazyFrame, FrameFolderError> {
        let path = self.file("bf", "lazyframe", stage, "dsl");
        if !path.exists() {
            return Err(FrameFolderError::Missing { path });
        }
        Ok(GDSPlan::from_bytes(&fs::read(path)?)?.lazy())
    }

    /// The Base a stage left: `<GDSDataFrame, GDSLazyFrame, GDSPlan>`.
    pub fn read_base(&self, stage: usize) -> Result<BaseFrame, FrameFolderError> {
        Ok(BaseFrame::new(
            self.read_appearance(stage)?,
            self.read_lazyframe(stage)?,
            self.read_plan(stage)?,
        ))
    }

    /// The lowered Polars plan of a stage, as it was run.
    pub fn read_plan(&self, stage: usize) -> Result<GDSPlan, FrameFolderError> {
        let path = self.file("bf", "plan", stage, "dsl");
        if !path.exists() {
            return Err(FrameFolderError::Missing { path });
        }
        Ok(GDSPlan::from_bytes(&fs::read(path)?)?)
    }

    pub fn read_image(&self, stage: usize) -> Result<OntologyDataFrameImage, FrameFolderError> {
        let path = self.file("mf", "image", stage, "json");
        if !path.exists() {
            return Err(FrameFolderError::Missing { path });
        }
        Ok(serde_json::from_slice(&fs::read(path)?)?)
    }

    /// The Persistent Model a stage left: its Model, Form and evidenced essence.
    pub fn read_model(&self, stage: usize) -> Result<PersistentModel, FrameFolderError> {
        let path = self.file("mf", "model", stage, "json");
        if !path.exists() {
            return Err(FrameFolderError::Missing { path });
        }
        let record: ModelRecord = serde_json::from_slice(&fs::read(&path)?)?;
        let essence = record
            .essence
            .as_deref()
            .map(|text| parse_mark(text, &path))
            .transpose()?;
        Ok(PersistentModel {
            spec: record.spec,
            schema: record.schema,
            essence,
        })
    }

    /// Check the whole folder: the stages are numbered without gaps, each has its
    /// files, each appearance still has the fingerprint it was recorded with, and
    /// every stage began where the previous one ended.
    pub fn verify(&self) -> Result<(), FrameFolderError> {
        let records = self.records()?;
        for (index, record) in records.iter().enumerate() {
            if record.stage != index {
                return Err(FrameFolderError::Malformed {
                    path: self.record_path(index),
                    reason: format!("records stage {}", record.stage),
                });
            }
            for (frame, folder, extension) in [
                ("bf", "lazyframe", "dsl"),
                ("bf", "plan", "dsl"),
                ("mf", "model", "json"),
                ("mf", "feature", "json"),
                ("mf", "plan", "txt"),
                ("mf", "plan", "json"),
                ("mf", "admission", "parquet"),
                ("mf", "image", "json"),
            ] {
                let path = self.file(frame, folder, index, extension);
                if !path.exists() {
                    return Err(FrameFolderError::Missing { path });
                }
            }
            let found = self.read_appearance(index)?.fingerprint();
            if found != record.end {
                return Err(FrameFolderError::Tampered {
                    stage: index,
                    expected: record.end.clone(),
                    found,
                });
            }
            // A stage that has a Corpus has all of it, and its layer Forms still give the
            // guidelines they were pinned as.
            if self.file("lf", "corpus", index, "layer_forms.parquet").exists() {
                self.read_concept::<CorpusFrames>("lf", index)?;
            }
            // The `lf` level, where the stage has one: everything re-checked, and the lf chain (each
            // Beginning is the End before it) holds.
            if self.file("lf", "logic", index, "json").exists() {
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
                if index > 0 {
                    if let Ok(previous) = self.read_logic_record(index - 1) {
                        if lf.record.beginning != previous.end {
                            return Err(FrameFolderError::Chain {
                                stage: index,
                                expected: previous.end,
                                found: lf.record.beginning,
                            });
                        }
                    }
                }
            }
            if index > 0 && record.beginning != records[index - 1].end {
                return Err(FrameFolderError::Chain {
                    stage: index,
                    expected: records[index - 1].end.clone(),
                    found: record.beginning.clone(),
                });
            }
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
        let record = self.record(last)?;
        let appearance = self.read_appearance(last)?;
        let found = appearance.fingerprint();
        if found != record.end {
            return Err(FrameFolderError::Tampered {
                stage: last,
                expected: record.end,
                found,
            });
        }
        Ok(Resumed {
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
    pub stage: usize,
    pub model: PersistentModel,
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
        marks: Vec<FeatureMark>,
        plan: impl FnOnce(Plan) -> Plan,
    ) -> Result<MetaFrame, MetaFrameError> {
        let source = Plan::from_dataset(self.appearance.clone());
        let next = MetaFrame::build(spec, self.model.essence.clone(), marks, plan(source))?;
        Ok(match &self.model.schema {
            Some(schema) => next.with_schema(schema.clone()),
            None => next,
        })
    }
}

/// A stage's `lf` record, as written to `lf/logic`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogicRecord {
    pub stage: usize,
    /// The `lf` Beginning: the previous stage's `lf` End, or the Corpus's base for the first.
    pub beginning: String,
    /// The `lf` End: the Corpus base, the Logic and the formulas, fingerprinted.
    pub end: String,
    /// The Logic's fingerprint (its modules in order, and their edges).
    pub logic: String,
    pub admitted: Vec<String>,
    pub edges: Vec<(String, String)>,
    pub refused: Vec<RefusedModuleRecord>,
    pub formulas: Vec<FormulaRecord>,
    pub proofs: Vec<ProofRecord>,
}

/// A [`ProofTrace`] as stored: what was asked of which layer, the premises' fingerprint, and the outcome.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProofRecord {
    pub layer: String,
    pub guideline: String,
    pub goal: String,
    pub assumptions: Vec<String>,
    pub disjoint: bool,
    pub calculus: String,
    pub proved: bool,
    pub premises: String,
    pub premise_count: usize,
    pub trace: String,
}

impl ProofRecord {
    fn of(proof: &ProofTrace) -> Self {
        Self {
            layer: proof.layer.clone(),
            guideline: proof.guideline.clone(),
            goal: proof.goal.clone(),
            assumptions: proof.assumptions.clone(),
            disjoint: proof.disjoint,
            calculus: proof.calculus.as_str().to_string(),
            proved: proof.proved,
            premises: proof.premises.clone(),
            premise_count: proof.premise_count,
            trace: proof.trace.clone(),
        }
    }

    fn into_proof(self) -> Option<ProofTrace> {
        Some(ProofTrace {
            layer: self.layer,
            guideline: self.guideline,
            goal: self.goal,
            assumptions: self.assumptions,
            disjoint: self.disjoint,
            calculus: Calculus::parse(&self.calculus)?,
            proved: self.proved,
            premises: self.premises,
            premise_count: self.premise_count,
            trace: self.trace,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefusedModuleRecord {
    pub module: String,
    pub reason: String,
    pub ground: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormulaRecord {
    pub kind: String,
    pub text: String,
    pub source: String,
}

/// What a stage kept at the `lf` level, read back and checked.
#[derive(Debug, Clone)]
pub struct StoredLf {
    pub record: LogicRecord,
    pub corpus: Corpus,
    pub layers: Vec<LayerForm>,
    /// The modules as given.
    pub modules: Vec<LanguageModule>,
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
    /// The next stage, across a process boundary: as [`Resumed::then`] for the Dyad, with the Corpus,
    /// the layer Forms, the modules and the formulas carried and the `lf` Beginning the stored `lf` End.
    pub fn then(
        &self,
        spec: ModelSpec,
        marks: Vec<FeatureMark>,
        plan: impl FnOnce(Plan) -> Plan,
        env: &PlanEnv,
        mode: EvalMode,
    ) -> Result<LogicFrame, LogicFrameError> {
        let next = self.resumed.then(spec, marks, plan)?;
        Ok(LogicFrame::realize(
            self.lf.corpus.clone(),
            self.lf.layers.clone(),
            self.lf.modules.clone(),
            self.lf.formulas.clone(),
            self.lf.record.end.clone(),
            next,
            env,
            mode,
        )?
        .with_proofs(self.lf.proofs.clone()))
    }
}

fn parse_mark(text: &str, path: &Path) -> Result<FeatStruct, FrameFolderError> {
    parse_featstruct(text).map_err(|error| FrameFolderError::Malformed {
        path: path.to_path_buf(),
        reason: format!("`{text}` does not parse: {error:?}"),
    })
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
    pub schema: Option<MeaningSchema>,
    /// The executed Features with their marks, in the order they ran.
    pub marks: Vec<FeatureMark>,
    steps: Vec<StepRecord>,
}

impl Restored {
    pub fn features(&self) -> impl Iterator<Item = &Feature> {
        self.marks.iter().map(|mark| &mark.feature)
    }

    /// The kinds of the raw-expression steps the Plan had. They are not persisted as
    /// steps, so the Plan cannot be restored while there are any.
    pub fn unrestorable_steps(&self) -> Vec<String> {
        self.steps
            .iter()
            .filter_map(|step| match step {
                StepRecord::Raw { kind } => Some(kind.clone()),
                _ => None,
            })
            .collect()
    }

    fn plan_over(&self, source: Dataset) -> Plan {
        self.steps
            .iter()
            .fold(Plan::from_dataset(source), |plan, step| match step {
                StepRecord::Project { columns } => plan.project(columns.iter().cloned()),
                StepRecord::SelectWhere { feature } => plan.select_where(feature.clone()),
                StepRecord::Raw { .. } => plan,
            })
    }

    fn assemble(
        &self,
        seed: Option<FeatStruct>,
        plan: Plan,
    ) -> Result<MetaFrame, FrameFolderError> {
        let meta_frame = MetaFrame::build(self.spec.clone(), seed, self.marks.clone(), plan)?;
        Ok(match &self.schema {
            Some(schema) => meta_frame.with_schema(schema.clone()),
            None => meta_frame,
        })
    }

    fn require_restorable(&self) -> Result<(), FrameFolderError> {
        let steps = self.unrestorable_steps();
        if steps.is_empty() {
            Ok(())
        } else {
            Err(FrameFolderError::PlanNotRestorable {
                stage: self.stage,
                steps,
            })
        }
    }

    /// The stage as it was: its Model begun from its own seed, its Features, and its
    /// Plan, over `source`. Refused when the Plan had raw-expression steps.
    pub fn build(&self, source: Dataset) -> Result<MetaFrame, FrameFolderError> {
        self.require_restorable()?;
        self.assemble(self.seed.clone(), self.plan_over(source))
    }

    /// The Restored Plan over `source`, with the Model begun from `seed` instead: the
    /// Persistent Model carries what the doing evidenced into new data.
    pub fn build_continuing(
        &self,
        source: Dataset,
        seed: Option<FeatStruct>,
    ) -> Result<MetaFrame, FrameFolderError> {
        self.require_restorable()?;
        self.assemble(seed, self.plan_over(source))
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
    fn read_json<T: serde::de::DeserializeOwned>(
        &self,
        path: PathBuf,
    ) -> Result<T, FrameFolderError> {
        if !path.exists() {
            return Err(FrameFolderError::Missing { path });
        }
        Ok(serde_json::from_slice(&fs::read(path)?)?)
    }

    /// A stage restored so it can run again. The Features come back from the
    /// persisted lowered plan: each executed Feature's expression is recovered by its
    /// name, so only what was executed returns.
    pub fn restored(&self, stage: usize) -> Result<Restored, FrameFolderError> {
        let model_path = self.file("mf", "model", stage, "json");
        let feature_path = self.file("mf", "feature", stage, "json");
        let model: ModelRecord = self.read_json(model_path.clone())?;
        let features: Vec<FeatureRecord> = self.read_json(feature_path.clone())?;
        let plan: PlanRecord = self.read_json(self.file("mf", "plan", stage, "json"))?;

        let added = self.read_plan(stage)?.added_columns();
        let mut marks = Vec::new();
        for record in features.into_iter().filter(|r| r.status == "admitted") {
            let expression = added
                .iter()
                .find(|(name, _)| *name == record.name)
                .map(|(_, expr)| expr.clone())
                .ok_or_else(|| FrameFolderError::Malformed {
                    path: self.file("bf", "plan", stage, "dsl"),
                    reason: format!(
                        "the lowered plan holds no expression for the executed Feature `{}`",
                        record.name
                    ),
                })?;
            marks.push(FeatureMark {
                mark: record
                    .mark
                    .as_deref()
                    .map(|text| parse_mark(text, &feature_path))
                    .transpose()?,
                requirement: match record.requirement.as_str() {
                    "required" => MarkRequirement::Required,
                    _ => MarkRequirement::Optional,
                },
                feature: Feature::additive(
                    PlanSource::Var("restored".to_string()),
                    record.name,
                    expression,
                ),
                provenance: None,
            });
        }
        Ok(Restored {
            stage,
            spec: model.spec,
            seed: model
                .seed
                .as_deref()
                .map(|text| parse_mark(text, &model_path))
                .transpose()?,
            schema: model.schema,
            marks,
            steps: plan.steps,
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
    pub fn marks(&self) -> &[FeatureMark] {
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
    use crate::collections::dataframe::{col, lit};
    use crate::collections::dataset::feature::Feature;
    use crate::collections::dataset::meta_frame::RefusalReason;
    use crate::collections::dataset::model::{ModelId, ModelKind, ModelView};
    use crate::collections::dataset::plan::{EvalMode, PlanEnv, PlanSource};
    use crate::tbl_def;

    /// A temporary dot, removed when dropped.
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
        Feature::additive(PlanSource::Var("ds".to_string()), name, expr)
    }

    fn contingent(name: &str, offset: i64) -> FeatureMark {
        FeatureMark::contingent(additive(name, col("value") + lit(offset)))
    }

    fn required(name: &str, offset: i64, mark: &str) -> FeatureMark {
        FeatureMark::required(additive(name, col("value") + lit(offset)), parsed(mark))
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
    fn open_lays_out_the_cube_and_is_idempotent() {
        let dot = Dot::new();

        let folder = FrameFolder::open(&dot.0).expect("opened");
        FrameFolder::open(&dot.0).expect("reopened");

        for (name, triad) in LAYOUT {
            for member in triad {
                assert!(
                    folder.path().join(name).join(member).is_dir(),
                    "{name}/{member}"
                );
            }
        }
        assert!(folder.path().join("history").is_dir());
        assert_eq!(folder.stage_count().expect("count"), 0);

        // A layout from the future is refused, not silently reused.
        fs::write(
            folder.path().join("frame.json"),
            br#"{"version": 9, "frames": []}"#,
        )
        .expect("manifest");
        assert!(matches!(
            FrameFolder::open(&dot.0),
            Err(FrameFolderError::Version { found: 9 })
        ));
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
                FeatureMark::contingent(additive("ghost", col("nope") * lit(2_i64)))
            }],
            Plan::from_dataset(numbers([1, 2, 3])),
        )
        .expect("MetaFrame")
        .with_schema(form()));

        let index = folder.write_stage(&stage).expect("written");

        assert_eq!(index, 0);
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
        let explain =
            fs::read_to_string(folder.path().join("bf/plan/0000.explain.txt")).expect("explain");
        assert!(explain.contains("authored") && explain.contains("optimized"));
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
        use crate::collections::dataset::language::taxonomy::Taxonomy;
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
    fn a_corpus_and_its_layer_forms_are_written_with_a_stage_and_read_back() {
        let dot = Dot::new();
        let folder = FrameFolder::open(&dot.0).expect("opened");
        let (corpus, form) = tagged_corpus();
        let stage = run(MetaFrame::build(
            spec("model:curation"),
            None,
            vec![FeatureMark::contingent(additive(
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
        assert_eq!(after.refused().height(), before.refused().height());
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
            vec![FeatureMark::contingent(additive(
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
        assert_eq!(resumed.lf.record.end, end_of_one);
        assert_eq!(resumed.lf.logic.modules().len(), 1);
        assert_eq!(resumed.lf.modules[0].id(), "tagger");
        assert_eq!(resumed.lf.formulas.len(), 1);
        assert_eq!(resumed.lf.record.admitted, ["tagger"]);

        // The next stage: carried modules, the lf Beginning is the stored End.
        let two = resumed
            .then(
                spec("model:second"),
                vec![FeatureMark::contingent(additive(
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
        let record = folder.read_logic_record(1).expect("record");
        assert_eq!(record.beginning, end_of_one);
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
                vec![FeatureMark::contingent(additive(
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
        let logic = dot.0.join(".frame/lf/logic/0000.json");
        let original = fs::read_to_string(&logic).expect("logic");
        fs::write(
            &logic,
            original.replacen("\"proved\": false", "\"proved\": true", 1),
        )
        .expect("edited");
        assert!(matches!(
            folder.read_lf(0),
            Err(FrameFolderError::Tampered { .. })
        ));
        fs::write(&logic, original).expect("restored");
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
                vec![FeatureMark::contingent(additive(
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
        let modules = dot.0.join(".frame/lf/language/0000.json");
        let original = fs::read_to_string(&modules).expect("modules");
        fs::write(&modules, original.replace("\"DT\"", "\"NN\"")).expect("edited");
        assert!(matches!(
            folder.read_modules(0),
            Err(FrameFolderError::Malformed { .. })
        ));
        assert!(folder.verify().is_err());
        fs::write(&modules, original).expect("restored");
        folder.verify().expect("verified again");

        // A formula changed in the record: the lf End no longer follows.
        let logic = dot.0.join(".frame/lf/logic/0000.json");
        let original = fs::read_to_string(&logic).expect("logic");
        fs::write(&logic, original.replace("animal(x)", "plant(x)")).expect("edited");
        assert!(matches!(
            folder.read_lf(0),
            Err(FrameFolderError::Tampered { .. })
        ));
        fs::write(&logic, original).expect("restored");

        // A stage that does not begin where the last lf ended.
        let second = dot.0.join(".frame/lf/logic/0001.json");
        let original = fs::read_to_string(&second).expect("logic");
        let begins = folder.read_logic_record(1).expect("record").beginning;
        fs::write(
            &second,
            original.replace(
                &format!("\"beginning\": \"{begins}\""),
                "\"beginning\": \"not-the-previous-end\"",
            ),
        )
        .expect("edited");
        assert!(matches!(
            folder.verify(),
            Err(FrameFolderError::Chain { .. })
        ));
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
                FeatureMark::contingent(additive("quad", col("double") * lit(2_i64))),
                FeatureMark::contingent(additive("double", col("value") * lit(2_i64))),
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
        use crate::collections::dataset::language::taxonomy::Taxonomy;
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
        parquet::write_table(&folder.file("bf", "dataframe", 0, "parquet"), &other)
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
            &folder.file("bf", "dataframe", 0, "parquet"),
            stage.appearance().table(),
        )
        .expect("restore");
        folder.verify().expect("restored");
        fs::remove_file(folder.file("mf", "image", 0, "json")).expect("remove");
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
    fn double_and_big() -> Vec<FeatureMark> {
        vec![
            required("double", 1, "[num='sg']"),
            FeatureMark::contingent(additive("big", col("double").gt(lit(3_i64)))),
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
        let seeds: Vec<(&str, MarkRequirement)> = resumed
            .marks()
            .iter()
            .map(|m| (m.feature.name().unwrap_or(""), m.requirement))
            .collect();
        assert_eq!(
            seeds,
            [
                ("double", MarkRequirement::Required),
                ("big", MarkRequirement::Optional)
            ]
        );
        assert_eq!(resumed.marks()[0].mark, Some(parsed("[num='sg']")));

        // The Restored Plan over data it has never seen.
        let restored = resumed.restore(numbers([10, 20, 30])).expect("restored");
        assert_eq!(restored.schema(), Some(&form()));
        let ran = run(restored);

        assert_eq!(ran.admission().admitted(), ["double", "big"]);
        assert_eq!(ran.appearance().row_count(), 3);
        assert_eq!(ran.appearance().column_names(), ["value", "double"]);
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
        let ghost = FeatureMark::contingent(additive("ghost", col("nope") * lit(2_i64)));
        let nonsense = FeatureMark::optional(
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
}
