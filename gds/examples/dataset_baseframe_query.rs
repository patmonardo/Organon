//! Run a programmatic graph query through BaseFrame, MetaFrame and LogicFrame.
//! The tiny fixture gives each document a self-link; no external parser is used.
//! cargo run -p gds --example dataset_baseframe_query
use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::base_frame::compute::Runner;
use gds::collections::dataset::base_frame::{
    gql_ir::{AstNode, Direction, LinkPattern, NodePattern, Property, ReturnItem},
    graph_source::{GraphSources, LinkSource, NodeSource},
    statement::Statement,
    BaseFrame,
};
use gds::collections::dataset::{
    corpus::Corpus,
    feature::Feature,
    logic_frame::LogicFrame,
    meta_frame::MetaFrame,
    model::{ModelId, ModelKind, ModelSpec, ModelView},
    plan::{EvalMode, JudgmentInput, Plan, PlanEnv},
};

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
    let ast = AstNode::Return {
        input: Box::new(AstNode::Match {
            start: NodePattern::new("a", None),
            links: vec![LinkPattern {
                variable: Some("r".into()),
                label: None,
                direction: Direction::Outgoing,
                target: NodePattern::new("b", None),
            }],
        }),
        columns: ["fileid", "text"]
            .into_iter()
            .map(|name| ReturnItem {
                property: Property {
                    variable: "b".into(),
                    name: name.into(),
                },
                alias: name.into(),
            })
            .collect(),
    };
    let mut runner = Runner::new(Statement::new(ast, sources), None);
    runner.run()?;
    let base = runner.into_base()?;
    Ok(base)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let corpus = Corpus::from_texts(&["Oculus runs"])?;
    let base = queried(&corpus)?;
    println!(
        "BaseFrame: {} row(s), Path {:?}",
        base.row_count(),
        base.plan().kinds()
    );
    let meta = MetaFrame::build(
        spec(),
        None,
        vec![
            JudgmentInput::contingent(Feature::additive("chars", col("text").str().len_chars())),
            JudgmentInput::contingent(Feature::additive("long", col("chars").gt(lit(5u32)))),
        ],
        Plan::from_base(base).select_where("long"),
    )?;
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
