//! The Frame folder: a Dataset persisted as a point.
//!
//! A Dataset is a folder, a "dot". Beside its visible content sits one hidden
//! `.frame/` holding the three Frames, each with its triad:
//!
//! ```text
//! .frame/
//! ├── frame.json              manifest: version and the three triads
//! ├── df/  dataframe/ lazyframe/ plan/            <GDSDataFrame, GDSLazyFrame, GDSPlan>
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
//! `lf/` is laid out but empty: the LogicFrame is not built yet.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::collections::dataframe::pl::PolarsError;
use crate::collections::dataframe::{GDSDataFrame, GDSFrameError, GDSPlan};
use crate::collections::dataset::feature::featstruct::{
    format_featstruct, parse_featstruct, FeatStruct,
};
use crate::collections::dataset::lab::compile::OntologyDataFrameImage;
use crate::collections::dataset::meta_frame::{
    MetaFrame, MetaFrameError, MetaFrameMaterialization, PersistentModel,
};
use crate::collections::dataset::model::appropriateness::MeaningSchema;
use crate::collections::dataset::model::prep::FeatureMark;
use crate::collections::dataset::model::ModelSpec;
use crate::collections::dataset::plan::Plan;
use crate::collections::dataset::Dataset;
use crate::collections::io::parquet;

/// The hidden folder inside a dot.
pub const FRAME_DIR: &str = ".frame";

const VERSION: u32 = 1;

/// The three Frames and the folders of each triad.
const LAYOUT: [(&str, &[&str]); 3] = [
    ("df", &["dataframe", "lazyframe", "plan"]),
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
}

/// The Persistent Model as written to `mf/model/`.
#[derive(Debug, Serialize, Deserialize)]
struct ModelRecord {
    spec: ModelSpec,
    schema: Option<MeaningSchema>,
    essence: Option<String>,
}

/// One Feature as written to `mf/feature/`.
#[derive(Debug, Serialize, Deserialize)]
struct FeatureRecord {
    name: String,
    modality: String,
    mark: Option<String>,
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

        // df: the realized frame, and the lowered plan that realized it.
        parquet::write_table(
            &self.file("df", "dataframe", stage, "parquet"),
            materialization.appearance().table(),
        )?;
        fs::write(
            self.file("df", "plan", stage, "dsl"),
            materialization.lowered().to_bytes()?,
        )?;
        let explain = format!(
            "-- authored --\n{}\n\n-- optimized --\n{}\n",
            materialization.lowered().explain(false)?,
            materialization.optimized()?.explain()
        );
        fs::write(self.file("df", "plan", stage, "explain.txt"), explain)?;

        // mf: the Concept, Model, Feature and Plan, and the account of the doing.
        let persistent = materialization.persistent_model();
        let model = ModelRecord {
            spec: persistent.spec,
            schema: persistent.schema,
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
                    status,
                }
            })
            .collect();
        fs::write(
            self.file("mf", "feature", stage, "json"),
            serde_json::to_vec_pretty(&features)?,
        )?;
        fs::write(
            self.file("mf", "plan", stage, "txt"),
            materialization.meta_frame().plan().describe_steps(),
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
        let path = self.file("df", "dataframe", stage, "parquet");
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

    /// The lowered Polars plan of a stage, as it was run.
    pub fn read_plan(&self, stage: usize) -> Result<GDSPlan, FrameFolderError> {
        let path = self.file("df", "plan", stage, "dsl");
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
        let essence: Option<FeatStruct> = match record.essence {
            Some(text) => {
                Some(
                    parse_featstruct(&text).map_err(|error| FrameFolderError::Malformed {
                        path: path.clone(),
                        reason: format!("essence does not parse: {error:?}"),
                    })?,
                )
            }
            None => None,
        };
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
                ("df", "plan", "dsl"),
                ("mf", "model", "json"),
                ("mf", "feature", "json"),
                ("mf", "plan", "txt"),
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
        })
    }
}

/// The last stage read back from disk: the Persistent Model and the appearance that
/// the next stage begins from.
#[derive(Debug, Clone)]
pub struct Resumed {
    pub stage: usize,
    pub model: PersistentModel,
    pub appearance: Dataset,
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
        // df: the realized frame and the plan that realized it.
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
            fs::read_to_string(folder.path().join("df/plan/0000.explain.txt")).expect("explain");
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
        parquet::write_table(&folder.file("df", "dataframe", 0, "parquet"), &other)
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
            &folder.file("df", "dataframe", 0, "parquet"),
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
}
