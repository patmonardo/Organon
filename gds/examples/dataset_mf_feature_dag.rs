//! Features are a DAG: the order they run in, and what a refusal costs.
//!
//! A Feature adds columns and reads columns. When it reads one that another Feature adds
//! it is *below* that Feature, and the dependencies form a `Graph` (the same shape as the
//! Model's type hierarchy). The MetaFrame runs Features providers first, whatever order
//! they were written in; refuses a ring of Features when it is built; and when a
//! Feature is refused, refuses the Features that read its column, saying why.
//!
//! Run with:
//!   cargo run -p gds --example dataset_mf_feature_dag
//! Append -- --record to write the five comparisons in Doctrine 038.

#[path = "support/feature_recording.rs"]
mod recording;

use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::core::dag::closure;
use gds::collections::dataset::meta_frame::MetaFrame;
use gds::collections::dataset::plan::{EvalMode, PlanEnv};
use gds::collections::dataset::prelude::*;
use gds::tbl_def;

fn spec(id: &str) -> ModelSpec {
    ModelSpec {
        id: ModelId(id.to_string()),
        kind: ModelKind::FeatureModel,
        input: ModelView::Features,
        output: ModelView::Features,
        description: None,
    }
}

fn adds(name: &str, expr: gds::collections::dataframe::GDSExpr) -> Feature {
    Feature::additive(name, expr)
}

const COUNT: &str = "count";
const SECONDS: &str = "seconds";

fn mark(unit: &str) -> String {
    format!("[unit='{unit}']")
}

fn numbers() -> Dataset {
    Dataset::new(tbl_def!((value: i64 => [1, 2, 3])).expect("table"))
}

// A single declaration supplies both the native experiment and the input
// for a fresh Shell run. The recording keeps proposals separate from decisions.
#[derive(serde::Serialize)]
#[serde(untagged)]
enum Operand {
    Column(&'static str),
    Constant(i32),
}

#[derive(serde::Serialize)]
struct Addition {
    name: &'static str,
    left: &'static str,
    right: Operand,
    unit: &'static str,
}

fn proposals(conflict: Option<&str>) -> [Addition; 4] {
    use Operand::{Column, Constant};
    let add = |name, left, right| Addition {
        name,
        left,
        right,
        unit: if Some(name) == conflict {
            SECONDS
        } else {
            COUNT
        },
    };
    [
        // Written before its provider. The Plan has to put double first.
        add("quad", "double", Column("double")),
        add("plus", "value", Constant(1)),
        add("double", "value", Column("value")),
        add("report", "quad", Column("plus")),
    ]
}

fn chain(conflict: Option<&str>) -> Result<MetaFrame, Box<dyn std::error::Error>> {
    let features = proposals(conflict)
        .into_iter()
        .map(|p| {
            let right = match p.right {
                Operand::Column(name) => col(name),
                Operand::Constant(n) => lit(i64::from(n)),
            };
            JudgmentInput::required(
                adds(p.name, col(p.left) + right),
                parse_featstruct(&mark(p.unit)).expect("mark"),
            )
        })
        .collect();
    Ok(MetaFrame::build(
        spec("model:chain"),
        Some(parse_featstruct(&mark(COUNT)).expect("seed")),
        features,
        Plan::from_dataset(numbers()),
    )?)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let meta_frame = chain(None)?;
    let dependencies = meta_frame.dependencies();
    println!("written as: {:?}", dependencies.labels());
    println!(
        "runs as:    {:?}",
        dependencies
            .order()
            .iter()
            .map(|&i| &dependencies.labels()[i])
            .collect::<Vec<_>>()
    );
    println!(
        "layers (each layer could run together): {:?}\n",
        dependencies.layers()
    );
    println!(
        "the dependencies, a DataFrame (a Feature and the Feature it needs):\n{}\n",
        dependencies.frame()?.dataframe().dataframe()
    );

    // The closure table answers impact before anything runs.
    let impact = closure(dependencies.frame()?.dataframe())?;
    println!(
        "its closure table (feature, everything it needs, how far):\n{}\n",
        impact.dataframe()
    );
    println!(
        "refusing `double` would cost: {:?}\n",
        dependencies.downstream("double")
    );

    let stage = meta_frame.materialize(&PlanEnv::new(), EvalMode::Fit)?;
    println!("admitted: {:?}", stage.admission().admitted());
    println!(
        "columns, in the order they were added: {:?}\n",
        stage.appearance().table().column_names()
    );

    // Now `double` contradicts the Model's essence and is refused, and its dependents with it.
    let refusing = chain(Some("double"))?.materialize(&PlanEnv::new(), EvalMode::Fit)?;
    println!("with `double` refused (its mark contradicts the essence):");
    println!("admitted: {:?}", refusing.admission().admitted());
    println!(
        "{}",
        refusing
            .admission()
            .refusals_frame()?
            .dataframe()
            .dataframe()
    );

    // A ring of Features has no order, and is refused when the MetaFrame is built.
    let ring = MetaFrame::build(
        spec("model:ring"),
        None,
        vec![
            JudgmentInput::contingent(adds("a", col("b") + lit(1_i64))),
            JudgmentInput::contingent(adds("b", col("a") + lit(1_i64))),
        ],
        Plan::from_dataset(numbers()),
    );
    println!("\na ring: {}", ring.err().expect("refused"));
    if std::env::args().any(|arg| arg == "--record") {
        recording::write(&meta_frame)?;
    }
    Ok(())
}
