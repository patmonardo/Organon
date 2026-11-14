//! A Dataset is a point, a folder: persist it as a `.frame/`.
//!
//! Two stages run and are written. Then everything in memory is dropped and the
//! folder is reopened as a new process would: the Persistent Model (the Form and the
//! essence the doing evidenced) is read back, and it constrains the next stage. Each
//! stage's record carries the End:Beginning dyad as fingerprints, and the chain is
//! checked.
//!
//! Run with:
//!   cargo run -p gds --example dataset_frame_folder
//! The dot stays in `gds/fixtures/collections/dataset/dataset_frame_folder`;
//! rerun to inspect it.
//! Use `-- --reset` to replace that example dot explicitly.

use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::core::folder::FrameFolder;
use gds::collections::dataset::feature::FeatureFrames;
use gds::collections::dataset::meta_frame::MetaFrame;
use gds::collections::dataset::model::appropriateness::MeaningSchema;
use gds::collections::dataset::plan::{EvalMode, PlanEnv};
use gds::collections::dataset::prelude::*;
use gds::tbl_def;

fn feature(name: &str, expr: gds::collections::dataframe::GDSExpr) -> Feature {
    Feature::additive(PlanSource::Var("ds".to_string()), name, expr)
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

fn tree(path: &std::path::Path, depth: usize, out: &mut Vec<String>) {
    let mut entries: Vec<_> = std::fs::read_dir(path).expect("dir").flatten().collect();
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        let is_dir = entry.path().is_dir();
        let files = if is_dir {
            std::fs::read_dir(entry.path())
                .map(|d| d.count())
                .unwrap_or(0)
        } else {
            0
        };
        if is_dir && files == 0 && depth == 2 {
            out.push(format!("{}{name}/ (empty)", "  ".repeat(depth)));
        } else if is_dir {
            out.push(format!("{}{name}/", "  ".repeat(depth)));
            if depth < 2 {
                tree(&entry.path(), depth + 1, out);
            }
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dot = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/collections/dataset/dataset_frame_folder");
    let saved_frame = dot.join(".frame");
    let reset = match std::env::args().nth(1).as_deref() {
        None => false,
        Some("--reset") => true,
        Some(other) => return Err(format!("unknown argument `{other}`; use --reset").into()),
    };
    if saved_frame.exists() && !reset {
        let folder = FrameFolder::open(&dot)?;
        folder.verify()?;
        let stages = folder.stage_count()?;
        println!("saved dot: {}", dot.display());
        println!("verified stages: {stages}");
        for stage in 0..stages {
            let model = folder.read_model(stage)?;
            let features: FeatureFrames = folder.read_concept("mf", stage)?;
            println!("stage {stage}: model={} features={:?}", model.spec.id.0,
                features.features.iter().map(|f| (&f.name, &f.status)).collect::<Vec<_>>());
        }
        return Ok(());
    }
    if reset && saved_frame.exists() {
        std::fs::remove_dir_all(&saved_frame)?;
    }
    std::fs::create_dir_all(&dot)?;
    println!("== a Dataset is a point: {} ==\n", dot.display());

    {
        let folder = FrameFolder::open(&dot)?;
        let form = MeaningSchema::new().atoms("num", ["sg", "pl"]);
        let one = MetaFrame::build(
            spec("model:counter"),
            None,
            vec![FeatureMark::required(
                feature("double", col("value") * lit(2_i64)),
                parse_featstruct("[num='sg']").expect("featstruct"),
            )],
            Plan::from_dataset(Dataset::new(tbl_def!((value: i64 => [1, 2, 3]))?)),
        )?
        .with_schema(form)
        .materialize(&PlanEnv::new(), EvalMode::Fit)?;
        folder.write_stage(&one)?;

        let two = one
            .then(
                spec("model:scorer"),
                vec![FeatureMark::contingent(feature(
                    "triple",
                    col("value") * lit(3_i64),
                ))],
                |plan| plan,
            )?
            .materialize(&PlanEnv::new(), EvalMode::Fit)?;
        folder.write_stage(&two)?;
        println!("wrote stages 0 and 1; dropping everything in memory.\n");
    }

    // A new process: nothing is remembered but the folder.
    let folder = FrameFolder::open(&dot)?;
    let resumed = folder.resume()?;
    println!("-- resumed from stage {} --", resumed.stage);
    println!("model:   {}", resumed.model.spec.id.0);
    println!(
        "form:    {}",
        if resumed.model.schema.is_some() {
            "carried"
        } else {
            "none"
        }
    );
    println!(
        "essence: {}",
        resumed
            .model
            .essence
            .as_ref()
            .map(format_featstruct)
            .unwrap_or_default()
    );
    println!("columns: {:?}\n", resumed.appearance.column_names());

    let three = resumed
        .then(
            spec("model:judge"),
            vec![
                FeatureMark::required(
                    feature("plural", col("value") + lit(1_i64)),
                    parse_featstruct("[num='pl']").expect("featstruct"),
                ),
                FeatureMark::required(
                    feature("dual", col("value") + lit(2_i64)),
                    parse_featstruct("[num='dual']").expect("featstruct"),
                ),
                FeatureMark::contingent(feature("fine", col("value") + lit(3_i64))),
            ],
            |plan| plan,
        )?
        .materialize(&PlanEnv::new(), EvalMode::Fit)?;
    println!("-- stage 2, constrained by what the folder remembered --");
    println!("{}", three.admission().refusals_frame()?.dataframe());
    folder.write_stage(&three)?;

    println!("\n-- the .frame, three Frames and the stream --");
    let mut lines = Vec::new();
    tree(&folder.path().to_path_buf(), 0, &mut lines);
    for line in lines {
        println!("{line}");
    }

    println!("\n-- the dyad: each stage's Beginning is the last one's End --");
    for record in folder.records()? {
        println!(
            "  stage {} {:<14} begins {}.. ends {}..",
            record.stage,
            record.model,
            &record.beginning[..8],
            &record.end[..8]
        );
    }
    folder.verify()?;
    println!("\nverified: the stream is continuous and no appearance has changed.");

    // The Restored Plan: the seeds the folder holds, run over data it has never seen.
    println!("\n-- the Restored Plan: replay the whole stream over new data --");
    let new_data = Dataset::new(tbl_def!((value: i64 => [100, 200]))?);
    let replayed = folder.replay(new_data)?;
    for (index, stage) in replayed.iter().enumerate() {
        println!(
            "  stage {index}: ran {:?}, refused {}",
            stage.admission().admitted(),
            stage.admission().refused().len()
        );
    }
    let last = replayed.last().expect("a replayed stage");
    println!("{}", last.appearance().table().dataframe());
    println!("plural and dual left no seed (they were refused), so they did not run again.");
    Ok(())
}
