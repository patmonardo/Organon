//! Which shipments exceed the receiving depot's limit for one delivery?
//! Kernel study of conceptual validity. Each Link identifies a shipment.
//! cargo run -p gds --example dataset_oculus_shipments
use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::{
    base_frame::api::{gql_return, matching, node, outgoing, BaseFrame, KnowledgeGraph, Statement},
    feature::Feature,
    meta_frame::MetaFrame,
    model::{ModelId, ModelKind, ModelSpec, ModelView},
    plan::{EvalMode, JudgmentInput, Plan, PlanEnv},
};
use gds::tbl_def;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let depots = tbl_def!(
        (id: ["A", "B", "C"]),
        (limit_kg: i64 => [150, 90, 110]),
    )?;
    let shipments = tbl_def!(
        (id: ["s1", "s2", "s3"]),
        (source: ["A", "A", "A"]),
        (target: ["B", "B", "C"]),
        (kind: ["SHIPS", "SHIPS", "SHIPS"]),
        (load_kg: i64 => [100, 90, 100]),
    )?;
    println!(
        "1. DataFrames\n{}\n{}",
        depots.dataframe(),
        shipments.dataframe()
    );

    // Two Links connect A to B. The unit of observation is one shipment.
    let graph = KnowledgeGraph::new(depots, shipments)?;
    let pattern = matching(
        node("origin"),
        [outgoing("s", node("dest")).with_type("SHIPS")],
    );
    let query = gql_return!(pattern;
        s.id as shipment, dest.id as receiver, s.load_kg as load_kg, dest.limit_kg as limit_kg);
    let base = BaseFrame::gql(&Statement::new(query, graph.sources()), None, None)?;
    let network = base.inspect();
    println!("2. Network\n{network}\n{}", network.dataframe.dataframe());
    let matched = network.dataframe.sort(&["shipment"], Default::default())?;
    assert!(matched.equals(&tbl_def!(
        (shipment: ["s1", "s2", "s3"]),
        (receiver: ["B", "B", "C"]),
        (load_kg: i64 => [100, 90, 100]),
        (limit_kg: i64 => [90, 90, 110]),
    )?));

    // Declare the reader before its provider. Rate data is deliberately absent.
    let feature = |name, expr| JudgmentInput::contingent(Feature::additive(name, expr));
    let meta = MetaFrame::build(
        ModelSpec {
            id: ModelId("receiving-limit".into()),
            kind: ModelKind::FeatureModel,
            input: ModelView::Graph,
            output: ModelView::Features,
            description: None,
        },
        None,
        vec![
            feature("over_limit", col("excess_kg").gt(lit(0_i64))),
            feature("excess_kg", col("load_kg") - col("limit_kg")),
            feature("cost", col("load_kg") * col("rate_per_kg")),
        ],
        Plan::from_base(base)
            .named("review")
            .select_where("over_limit")
            .project(["shipment", "receiver", "excess_kg"]),
    )?;
    let order = meta.dependency_order();
    println!("3. Before Fit\nFeature order  {order:?}");
    let stage = meta.materialize(&PlanEnv::new(), EvalMode::Fit)?;
    let review = stage.inspect();
    let result = review.base().dataframe();
    println!("4. After Fit\n{review}\n{}", result.dataframe());
    let expected = tbl_def!((shipment: ["s1"]), (receiver: ["B"]), (excess_kg: i64 => [10]))?;
    assert!(result.equals(&expected));
    assert!(stage.lowered().kinds().contains(&"Join"));
    assert!(review.base().path().collect()?.dataframe().equals(result));

    // Ask GQL which Features actually reached this Plan.
    let query = gql_return!(matching(node("f").with_label("Feature"), [
        outgoing("r", node("p").with_label("Plan")).with_type("projects"),
    ]); f.name as feature);
    let projected = BaseFrame::match_pattern(&query, &stage.mediation().binding_sources()?)?;
    let rows = projected
        .dataframe()
        .sort(&["feature"], Default::default())?;
    println!("5. Features that reached review\n{}", rows.dataframe());
    assert!(rows.equals(&tbl_def!((feature: ["excess_kg", "over_limit"]))?));
    let refused = stage.admission().refused();
    assert_eq!(refused.len(), 1);
    assert_eq!(refused[0].feature, "cost");
    Ok(())
}
