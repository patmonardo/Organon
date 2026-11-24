//! Run a programmatic graph query through BaseFrame, MetaFrame and LogicFrame.
//! The tiny fixture gives each document a self-link; no external parser is used.
//! cargo run -p gds --example dataset_baseframe_query
use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::base_frame::{
    graph_source::{GraphSources, LinkSource, NodeSource},
    statement::Statement,
    BaseFrame,
};
use gds::collections::dataset::dsl::functions::graph::{matching, node, outgoing};
use gds::collections::dataset::{
    corpus::Corpus,
    logic_frame::LogicFrame,
    model::{ModelId, ModelKind, ModelSpec, ModelView},
    plan::{EvalMode, Plan, PlanEnv},
};
use gds::{gql_return, meta_frame};

fn spec() -> ModelSpec {
    ModelSpec {
        id: ModelId("model:query-documents".into()),
        kind: ModelKind::FeatureModel,
        input: ModelView::Features,
        output: ModelView::Features,
        description: None,
    }
}

fn queried(corpus: &Corpus) -> Result<BaseFrame, Box<dyn std::error::Error>> {
    let nodes = corpus
        .dataset()
        .lazy()
        .with_columns_exprs(vec![col("fileid").alias("id")]);
    let links = corpus.dataset().lazy().select_exprs(vec![
        col("fileid").alias("id"),
        col("fileid").alias("source"),
        col("fileid").alias("target"),
    ]);
    let sources = GraphSources::new(NodeSource::from_lazy(nodes)?, LinkSource::from_lazy(links)?);
    let query = matching(node("a"), [outgoing("r", node("b"))]);
    let query = gql_return!(query; b.fileid as fileid, b.text as text);
    Ok(Statement::new(query, sources).run_base(None, None)?)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let corpus = Corpus::from_texts(&["Oculus runs"])?;
    let base = queried(&corpus)?;
    println!(
        "BaseFrame: {} row(s), Path {:?}",
        base.row_count(),
        base.plan().kinds()
    );
    let meta = meta_frame! {
        model: spec(),
        features: {
            "chars" => col("text").str().len_chars(),
            "long" => col("chars").gt(lit(5u32)),
        },
        plan: Plan::from_base(base).select_where("long"),
    }?;
    let logic = LogicFrame::open(corpus, meta, &PlanEnv::new(), EvalMode::Fit)?;
    let realized = logic.realized().expect("materialized LogicFrame");
    println!("MetaFrame admitted: {:?}", realized.admission().admitted());
    println!(
        "LogicFrame appearance: {:?}",
        logic.dyad().appearance().dataframe().dataframe()
    );
    println!("Combined Path: {:?}", realized.lowered().kinds());
    Ok(())
}
