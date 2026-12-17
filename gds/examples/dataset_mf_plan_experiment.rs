//! Does a change in counting rule alter the citation count for every citing document?
//! Kernel / conceptual validity. Run with cargo run -p gds --example dataset_mf_plan_experiment
use gds::collections::dataframe::{col, lit, pl::DataType, when};
use gds::collections::dataset::{
    base_frame::{
        gql_ir::{ExpressionItem, Reducer},
        kg::KnowledgeGraph,
        statement::Statement,
    },
    core::taxonomy::Taxonomy,
    dsl::functions::graph::{gql_col, matching, node, outgoing},
    feature::{
        featstruct::{FeatStruct, FeatValue},
        Feature,
    },
    meta_frame::{MetaFrame, MetaFrameError},
    model::{MeaningSchema, ModelId, ModelKind, ModelSpec, ModelView},
    plan::{DesignError, ExperimentalDesign, JudgmentInput, Plan, PlanEnv},
};
use gds::{gql_return, tbl_def};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Each Link is one mention. The population is documents with outgoing citations.
    let nodes = tbl_def!(
        (id: ["a", "b", "c"]),
        (label: ["Document", "Document", "Document"]),
    )?;
    let links = tbl_def!(
        (id: ["1", "2", "3", "4"]),
        (source: ["a", "a", "a", "b"]),
        (target: ["b", "b", "c", "c"]),
        (kind: ["CITES", "CITES", "CITES", "CITES"]),
    )?;
    let graph = KnowledgeGraph::new(nodes, links)?;
    let documents = matching(
        node("d").with_label("Document"),
        [outgoing("r", node("work").with_label("Document")).with_type("CITES")],
    )
    .aggregate(
        [ExpressionItem::new(gql_col("d", "id"), "document")],
        [
            Reducer::Count.of(gql_col("r", "id"), "mentions"),
            Reducer::CountDistinct.of(gql_col("work", "id"), "works"),
        ],
    );
    let base = Statement::new(documents, graph.sources()).run_base(None, None)?;
    println!("Citing documents\n{}", base.dataframe().dataframe());

    let sorts = Taxonomy::from_edges([
        ("CitationCount".into(), "Count".into()),
        ("Count".into(), "Quantity".into()),
    ])?;
    let form = MeaningSchema::new()
        .with_taxonomy(sorts)
        .atoms("rule", ["mentions", "works"])
        .sort("citations", "Quantity");
    let citations = when(col("rule").eq(lit("mentions")))
        .then(col("mentions"))
        .otherwise(col("works"));
    let propose = |sort: &str| -> Result<MetaFrame, MetaFrameError> {
        let promise = FeatStruct::Dict([("citations".into(), FeatValue::text(sort))].into());
        Ok(MetaFrame::build(
            ModelSpec {
                id: ModelId("citation-counting".into()),
                kind: ModelKind::FeatureModel,
                input: ModelView::Features,
                output: ModelView::Features,
                description: None,
            },
            None,
            vec![JudgmentInput::required(
                Feature::additive("citations", citations.clone()),
                promise,
            )],
            Plan::from_base(base.clone()).named("count-citations"),
        )?
        .with_schema(form.clone()))
    };

    let design = ExperimentalDesign::paired(
        "document",
        "rule",
        ["mentions", "works"],
        ("citations", DataType::UInt32),
    )
    .hold("mentions", DataType::UInt32)
    .hold("works", DataType::UInt32)
    .requiring("Count");
    let env = PlanEnv::new();
    // Same calculation and physical type. Only the declared promise changes.
    let too_broad = propose("Quantity")?
        .design(design.clone(), &env)
        .unwrap_err();
    println!("Before Fit, {too_broad}");
    assert!(matches!(too_broad, DesignError::Sort { .. }));
    let model = propose("CitationCount")?;
    let study = model.design(design, &env)?;
    for review in study.review() {
        println!(
            "Before Fit, {:?} admits {:?}. {} satisfies Count and Polars resolves citations as {}.",
            review.level,
            review.admission.admitted(),
            review.provided.as_deref().unwrap(),
            review.output.try_get("citations")?
        );
    }

    let result = study.run()?;
    let pairs = result.comparison?;
    println!(
        "Baseline counts mentions. Variant counts distinct works.\n{}",
        pairs.dataframe().dataframe()
    );
    let changed = pairs.dataframe().get_column("changed")?;
    assert_eq!(
        changed.bool()?.into_iter().collect::<Vec<_>>(),
        [Some(true), Some(false)]
    );

    // Return to GQL to inspect the Plan's recorded dependency.
    let query = gql_return!(matching(node("reader").with_label("Feature"), [
        outgoing("r", node("provider").with_label("Feature")).with_type("DEPENDS_ON"),
    ]); reader.name as response, provider.name as factor, reader.status as decision);
    let evidence = Statement::new(query, result.variant.stage_sources()?).run(None, None)?;
    assert_eq!(evidence.height(), 1);
    for (field, expected) in [
        ("response", "citations"),
        ("factor", "rule"),
        ("decision", "admitted"),
    ] {
        assert_eq!(evidence.get_column(field)?.str()?.get(0), Some(expected));
    }
    println!(
        "What did the admitted Feature read?\n{}",
        evidence.dataframe()
    );
    Ok(())
}
