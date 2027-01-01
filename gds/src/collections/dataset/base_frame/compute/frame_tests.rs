//! The parser-free query -> BaseFrame -> MetaFrame -> LogicFrame handoff.
use super::Runner;
use crate::collections::dataframe::{col, lit, GDSDataFrame};
use crate::collections::dataset::base_frame::{
    gql_ir::{AstNode, Direction, LinkPattern, NodePattern, Property, ReturnItem},
    graph_source::{GraphSources, LinkSource, NodeSource},
    statement::Statement,
    BaseFrame,
};
use crate::collections::dataset::{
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

fn queried(corpus: &Corpus) -> BaseFrame {
    let nodes = corpus
        .dataset()
        .lazy()
        .with_columns_exprs(vec![col("fileid").alias("id")]);
    let links = corpus.dataset().lazy().select_exprs(vec![
        col("fileid").alias("id"),
        col("fileid").alias("source"),
        col("fileid").alias("target"),
    ]);
    let sources = GraphSources::new(
        NodeSource::from_lazy(nodes).unwrap(),
        LinkSource::from_lazy(links).unwrap(),
    );
    let ast = AstNode::Return {
        input: Box::new(AstNode::Match {
            start: NodePattern::new("a", None),
            links: vec![LinkPattern {
                variable: Some("r".into()),
                label: None,
                direction: Some(Direction::Outgoing),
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
    assert!(runner.base().is_none());
    runner.run().unwrap();
    assert_eq!(
        runner.base().unwrap().dataframe().fingerprint(),
        runner.results().unwrap().fingerprint()
    );
    let base = runner.into_base().unwrap();
    assert!(base.plan().kinds().contains(&"Join"));
    assert_eq!(base.fingerprint(), corpus.dataset().table().fingerprint());
    base
}

#[test]
fn graph_query_enters_model_admission_and_the_logicframe_dyad_with_its_plan() {
    let corpus = Corpus::from_texts(&["Oculus runs"]).unwrap();
    let base = queried(&corpus);
    let plan = Plan::from_base(base).select_where("long");
    let meta = MetaFrame::build(
        spec(),
        None,
        vec![
            JudgmentInput::contingent(Feature::additive("chars", col("text").str().len_chars())),
            JudgmentInput::contingent(Feature::additive("long", col("chars").gt(lit(5u32)))),
        ],
        plan,
    )
    .unwrap();
    let logic = LogicFrame::open(corpus, meta, &PlanEnv::new(), EvalMode::Fit).unwrap();
    let realized = logic.realized().unwrap();
    assert_eq!(realized.admission().admitted(), ["chars", "long"]);
    assert_eq!(realized.base().row_count(), 1);
    assert!(realized.lowered().kinds().contains(&"Join"));
    assert!(realized.lowered().kinds().contains(&"Filter"));
    let held = logic.dyad().appearance();
    assert_eq!(held.fingerprint(), realized.base().fingerprint());
    assert_eq!(
        GDSDataFrame::new(held.plan().lazy().collect().unwrap()).fingerprint(),
        held.fingerprint()
    );
    assert!(logic
        .history()
        .iter()
        .all(|stage| stage.admission.refused().is_empty()));
    assert_eq!(logic.corpus().dataset().row_count(), 1);
}

#[test]
fn query_base_does_not_bypass_logicframe_corpus_identity() {
    let original = Corpus::from_texts(&["original evidence"]).unwrap();
    let unrelated = Corpus::from_texts(&["different evidence"]).unwrap();
    let meta = MetaFrame::build(
        spec(),
        None,
        vec![JudgmentInput::contingent(Feature::additive(
            "chars",
            col("text").str().len_chars(),
        ))],
        Plan::from_base(queried(&original)),
    )
    .unwrap();
    let result = LogicFrame::open(unrelated, meta, &PlanEnv::new(), EvalMode::Fit);
    assert!(matches!(
        result,
        Err(crate::collections::dataset::logic_frame::LogicFrameError::SourceMismatch { .. })
    ));
}

#[test]
fn preview_limits_query_output_and_retains_the_graph_plan() {
    let corpus = Corpus::from_texts(&["preview evidence", "more evidence"]).unwrap();
    let plan = Plan::from_base(queried(&corpus));
    let env = PlanEnv::new().with_preview_rows(1);
    assert_eq!(
        plan.eval_dataset(&env, EvalMode::Preview)
            .unwrap()
            .row_count(),
        1
    );
    let meta = MetaFrame::build(
        spec(),
        None,
        vec![JudgmentInput::contingent(Feature::additive(
            "chars",
            col("text").str().len_chars(),
        ))],
        plan,
    )
    .unwrap();
    let logic = LogicFrame::open(corpus, meta, &env, EvalMode::Preview).unwrap();
    let realized = logic.realized().unwrap();
    assert_eq!(realized.base().row_count(), 1);
    assert!(realized.lowered().kinds().contains(&"Join"));
    assert_eq!(realized.mode(), EvalMode::Preview);
}
