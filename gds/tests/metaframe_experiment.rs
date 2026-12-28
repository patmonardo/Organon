//! Experimental Design checks a promise, a physical schema, and actual pairs separately.
use gds::collections::dataframe::{
    col, lit,
    pl::{df, DataType},
    GDSDataFrame,
};
use gds::collections::dataset::{
    core::{frame::ConceptDriver, taxonomy::Taxonomy},
    feature::{
        featstruct::{FeatStruct, FeatValue},
        Feature, FeatureFrames,
    },
    meta_frame::MetaFrame,
    model::{MeaningSchema, ModelId, ModelKind, ModelSpec, ModelView},
    plan::{DesignError, ExperimentalDesign, JudgmentInput, Plan, PlanEnv, RefusalReason},
    BaseFrame, Dataset,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn spec() -> ModelSpec {
    ModelSpec {
        id: ModelId("addition".into()),
        kind: ModelKind::FeatureModel,
        input: ModelView::Features,
        output: ModelView::Features,
        description: None,
    }
}

fn study(plan: Plan, promise: &str) -> Result<MetaFrame> {
    let form = MeaningSchema::new()
        .number("increment")
        .sort("total", "Quantity")
        .with_taxonomy(Taxonomy::from_edges([
            ("Count".into(), "Quantity".into()),
            ("CitationCount".into(), "Count".into()),
        ])?);
    let mark = FeatStruct::Dict([("total".into(), FeatValue::text(promise))].into());
    Ok(MetaFrame::build(
        spec(),
        None,
        vec![
            JudgmentInput::required(Feature::additive("total", col("next") + lit(1i64)), mark),
            JudgmentInput::contingent(Feature::additive("next", col("value") + col("increment"))),
            JudgmentInput::contingent(Feature::additive("keep", col("increment").eq(lit(1i64)))),
        ],
        plan,
    )?
    .with_schema(form))
}

fn design() -> ExperimentalDesign {
    ExperimentalDesign::paired("id", "increment", [1i64, 2], ("total", DataType::Int64))
        .hold("value", DataType::Int64)
        .requiring("Count")
}

fn source() -> Result<GDSDataFrame> {
    Ok(GDSDataFrame::new(
        df!("id" => ["b", "a"], "value" => [20i64, 10])?,
    ))
}

#[test]
fn both_trials_share_the_source_and_retain_their_own_marks() -> Result<()> {
    let base = BaseFrame::of(source()?);
    let env = PlanEnv::new().bind_base("docs", base).with_preview_rows(1);
    let model = study(Plan::from_var("docs"), "CitationCount")?;
    let prepared = model.design(design(), &env)?;
    assert!(model.judgment("increment").is_none());
    for review in prepared.review() {
        assert_eq!(review.output.get("total"), Some(&DataType::Int64));
        assert!(review.admission.is_admitted("total"));
        assert_eq!(review.provided.as_deref(), Some("CitationCount"));
    }
    let result = prepared.run()?;
    let pairs = result.comparison?;
    let table = pairs.dataframe();
    assert_eq!(table.get_column("unit")?.str()?.get(0), Some("a"));
    assert_eq!(table.get_column("baseline")?.i64()?.get(0), Some(12));
    assert_eq!(table.get_column("variant")?.i64()?.get(1), Some(23));
    assert_eq!(table.get_column("changed")?.bool()?.sum(), Some(2));
    assert_eq!(
        result.baseline.history()[0].beginning,
        result.variant.history()[0].beginning
    );
    for (stage, level) in [(&result.baseline, 1), (&result.variant, 2)] {
        let frames = FeatureFrames::from_materialization(stage).frames()?;
        let restored = FeatureFrames::from_frames(&frames)?;
        let factor = restored
            .features
            .iter()
            .find(|f| f.name == "increment")
            .unwrap();
        assert_eq!(
            factor.featstruct,
            Some(FeatStruct::Dict(
                [("increment".into(), FeatValue::Number(level))].into()
            ))
        );
        assert_eq!(
            stage.base().path().collect()?.fingerprint(),
            stage.base().node().fingerprint()
        );
    }
    Ok(())
}

#[test]
fn distinct_grounds_for_physical_and_semantic_type_failure() -> Result<()> {
    let env = PlanEnv::new();
    let plan = Plan::from_dataset(Dataset::new(source()?));
    let broad = study(plan.clone(), "Quantity")?;
    let error = broad.design(design(), &env).unwrap_err();
    assert!(
        matches!(error, DesignError::Sort { required, provided: Some(provided), .. }
        if required == "Count" && provided == "Quantity")
    );
    let model = study(plan, "Count")?;
    let mut wrong = design();
    wrong.dtype = DataType::String;
    assert!(matches!(
        model.design(wrong, &env),
        Err(DesignError::Column {
            scope: "output",
            actual: Some(DataType::Int64),
            ..
        })
    ));
    let mut wrong = design();
    wrong.controls[0].1 = DataType::Boolean;
    assert!(matches!(
        model.design(wrong, &env),
        Err(DesignError::Column {
            scope: "source",
            ..
        })
    ));
    Ok(())
}

#[test]
fn reject_invalid_factors_overlaps_and_unrelated_responses_before_fit() -> Result<()> {
    let env = PlanEnv::new();
    let model = study(Plan::from_dataset(Dataset::new(source()?)), "Count")?;
    let mut wrong = design();
    wrong.levels[1] = FeatValue::text("2");
    let mut constant = design();
    constant.levels[1] = FeatValue::Number(1);
    let mut unrelated = design();
    unrelated.factor = "other".into();
    let model = model
        .clone()
        .with_schema(model.schema().unwrap().clone().number("other"));
    let errors = [
        wrong,
        constant,
        design().hold("id", DataType::String),
        unrelated,
    ]
    .map(|d| model.design(d, &env).unwrap_err().to_string());
    assert!(errors[0].contains("increment"));
    assert!(errors[1].contains("must differ"));
    assert!(errors[2].contains("overlapping"));
    assert!(errors[3].contains("does not depend"));
    Ok(())
}

#[test]
fn a_lost_population_is_detected_even_when_the_output_type_is_right() -> Result<()> {
    let env = PlanEnv::new();
    let plan = Plan::from_dataset(Dataset::new(source()?)).select_where("keep");
    let result = study(plan, "Count")?.design(design(), &env)?.run()?;
    assert_eq!(result.baseline.appearance().row_count(), 2);
    assert_eq!(result.variant.appearance().row_count(), 0);
    assert!(matches!(result.comparison, Err(DesignError::Evidence(_))));
    Ok(())
}

#[test]
fn duplicate_or_unknown_unit_cannot_be_paired() -> Result<()> {
    let env = PlanEnv::new();
    for ids in [[Some("a"), Some("a")], [Some("a"), None]] {
        let data = GDSDataFrame::new(df!("id" => ids, "value" => [1i64, 2])?);
        let result = study(Plan::from_dataset(Dataset::new(data)), "Count")?
            .design(design(), &env)?
            .run()?;
        assert!(matches!(result.comparison, Err(DesignError::Evidence(_))));
    }
    Ok(())
}

#[test]
fn a_missing_response_is_unknown_and_a_missing_control_blocks_comparison() -> Result<()> {
    let env = PlanEnv::new();
    let data = GDSDataFrame::new(df!("id" => ["a","b"], "value" => [Some(2i64),None])?);
    let model = study(Plan::from_dataset(Dataset::new(data)), "Count")?;
    let mut d = design();
    assert!(matches!(
        model.design(d.clone(), &env)?.run()?.comparison,
        Err(DesignError::Evidence(_))
    ));
    d.controls.clear();
    let pairs = model.design(d, &env)?.run()?.comparison?;
    assert_eq!(
        pairs.dataframe().get_column("changed")?.bool()?.get(1),
        None
    );
    Ok(())
}

#[test]
fn source_cannot_silently_supply_a_refused_response() -> Result<()> {
    let env = PlanEnv::new();
    let data = source()?.with_columns(&[lit(42i64).alias("total")])?;
    let model = study(Plan::from_dataset(Dataset::new(data)), "Count")?;
    let error = model.design(design(), &env).unwrap_err();
    let DesignError::Refused { refusal, .. } = error else {
        panic!("{error}")
    };
    assert_eq!(refusal.feature, "total");
    assert_eq!(refusal.reason, RefusalReason::Unrealizable);
    Ok(())
}

#[test]
fn a_refused_intermediate_cannot_be_replaced_by_an_unrelated_source_column() -> Result<()> {
    let env = PlanEnv::new();
    for dtype in [DataType::Int32, DataType::Int64] {
        let data = source()?.with_columns(&[lit(10i64).cast(dtype).alias("next")])?;
        let model = study(Plan::from_dataset(Dataset::new(data)), "Count")?;
        let err = model.design(design(), &env).unwrap_err();
        assert!(
            matches!(&err, DesignError::Refused { refusal, .. } if refusal.feature == "next"),
            "{err}"
        );
    }
    Ok(())
}

#[test]
fn output_must_retain_the_declared_controls_and_response_provider() -> Result<()> {
    let env = PlanEnv::new();
    let plan = Plan::from_dataset(Dataset::new(source()?));
    let dropped = study(plan.clone().project(["id", "total"]), "Count")?;
    assert!(
        matches!(dropped.design(design(), &env), Err(DesignError::Column { scope: "output", column, actual: None, .. }) if column == "value")
    );
    let overwritten = study(plan.with_columns([lit(0i64).alias("total")]), "Count")?;
    assert!(matches!(
        overwritten.design(design(), &env),
        Err(DesignError::Invalid(_))
    ));
    Ok(())
}

#[test]
fn replay_can_reorder_units_but_cannot_change_a_control() -> Result<()> {
    let env = PlanEnv::new();
    for (first, valid) in [(10, true), (999, false)] {
        let replay = GDSDataFrame::new(df!("id" => ["a","b"], "value" => [first, 20i64])?).lazy();
        let base = BaseFrame::new(source()?, replay.clone(), replay.plan());
        let result = study(Plan::from_base(base), "Count")?
            .design(design(), &env)?
            .run()?;
        assert_eq!(result.comparison.is_ok(), valid);
    }
    Ok(())
}

#[test]
fn even_a_licensed_level_can_contradict_the_seed() -> Result<()> {
    let env = PlanEnv::new();
    let fixed = FeatStruct::Dict([("switch".into(), FeatValue::Bool(true))].into());
    let model = MetaFrame::build(
        spec(),
        Some(fixed),
        vec![JudgmentInput::contingent(Feature::additive(
            "enabled",
            col("switch"),
        ))],
        Plan::from_dataset(Dataset::new(source()?)),
    )?
    .with_schema(MeaningSchema::new().flag("switch"));
    let design = ExperimentalDesign::paired(
        "id",
        "switch",
        [true, false],
        ("enabled", DataType::Boolean),
    );
    let error = model.design(design, &env).unwrap_err();
    assert!(
        matches!(error, DesignError::Refused { level: FeatValue::Bool(false), refusal }
        if refusal.feature == "switch" && refusal.reason == RefusalReason::ContradictsEssence)
    );
    Ok(())
}
