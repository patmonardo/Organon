//! A factorial study must keep the assignment, admitted computation and
//! evidence for a judgment distinguishable.
use gds::collections::dataframe::{
    col, lit,
    pl::{df, DataType},
    when, GDSDataFrame, GDSExpr,
};
use gds::collections::dataset::{
    core::{frame::ConceptDriver, taxonomy::Taxonomy},
    feature::{
        featstruct::{FeatStruct, FeatValue},
        Feature, FeatureFrames,
    },
    meta_frame::MetaFrame,
    model::{MeaningSchema, ModelId, ModelKind, ModelSpec, ModelView},
    plan::{DesignError, ExperimentalDesign, Invariance, JudgmentInput, Plan, PlanEnv},
    BaseFrame, Dataset,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn model(plan: Plan, form: MeaningSchema, expression: GDSExpr) -> Result<MetaFrame> {
    Ok(MetaFrame::build(
        ModelSpec {
            id: ModelId("fact".into()),
            kind: ModelKind::FeatureModel,
            input: ModelView::Features,
            output: ModelView::Features,
            description: None,
        },
        None,
        vec![JudgmentInput::contingent(Feature::additive(
            "y", expression,
        ))],
        plan,
    )?
    .with_schema(form))
}

fn source() -> Result<Plan> {
    Ok(Plan::from_dataset(Dataset::new(GDSDataFrame::new(
        df!("id"=>["b","a"], "offset"=>[40i64,0])?,
    ))))
}

#[test]
fn an_eight_run_matrix_recovers_signed_main_and_interaction_effects() -> Result<()> {
    let design = ExperimentalDesign::factorial("id", ("y", DataType::Int64))
        .factor("a", [-1i64, 1])
        .factor("b", [-1i64, 1])
        .factor("c", [-1i64, 1])
        .hold("offset", DataType::Int64);
    let form = MeaningSchema::new().number("a").number("b").number("c");
    let matrix = design.matrix(&form)?;
    assert_eq!(matrix.row_count(), 8);
    let table = matrix.dataframe();
    for (position, name) in ["a", "b", "c"].into_iter().enumerate() {
        let column = table.get_column(name)?;
        for row in 0..8 {
            assert_eq!(
                column.i64()?.get(row),
                Some(if row & (1 << position) == 0 { -1 } else { 1 })
            );
        }
    }
    let response = col("offset") + col("a") * lit(2i64) - col("b") * col("c") * lit(3i64)
        + col("a") * col("b") * col("c") * lit(5i64);
    let experiment = model(source()?, form, response)?;
    let env = PlanEnv::new();
    let study = experiment.factorial(design, &env)?;
    assert_eq!(study.review().len(), 8);
    for proposal in study.trials() {
        assert_eq!(proposal.dependencies().upstream("y").len(), 3);
    }
    let result = study.run()?;
    let beginning = &result.trials[0].history()[0].beginning;
    for stage in &result.trials {
        assert_eq!(stage.history().len(), 1);
        assert_eq!(&stage.history()[0].beginning, beginning);
        let marks = FeatureFrames::from_materialization(stage).frames()?;
        assert_eq!(FeatureFrames::from_frames(&marks)?.features.len(), 4);
    }
    let evidence = result.evidence?;
    let rows = evidence.observations()?;
    assert_eq!(rows.row_count(), 16);
    assert_eq!(
        rows.dataframe().get_column("trial")?.u64()?.get(15),
        Some(7)
    );
    let effects = evidence.effects()?;
    assert_eq!(
        effects
            .iter()
            .map(|e| e.factors.join(""))
            .collect::<Vec<_>>(),
        ["a", "b", "ab", "c", "ac", "bc", "abc"]
    );
    assert_eq!(
        effects.iter().map(|e| e.estimate).collect::<Vec<_>>(),
        [4., 0., 0., 0., 0., -6., 10.]
    );
    assert_eq!(evidence.invariance("b")?.verdict, Invariance::Refuted);
    Ok(())
}

#[test]
fn mixed_levels_are_compared_within_the_same_settings_of_every_other_factor() -> Result<()> {
    let form = MeaningSchema::new()
        .atoms("case", ["same", "upper", "lower"])
        .flag("trim");
    let design = ExperimentalDesign::factorial("id", ("y", DataType::String))
        .factor("case", ["same", "upper", "lower"])
        .factor("trim", [false, true])
        .test_invariance("trim");
    let matrix = design.matrix(&form)?;
    assert_eq!(matrix.row_count(), 6);
    assert_eq!(
        matrix.dataframe().get_column("case")?.str()?.get(3),
        Some("same")
    );
    let study = model(
        source()?,
        form,
        when(col("trim")).then(col("case")).otherwise(col("case")),
    )?;
    let result = study.factorial(design, &PlanEnv::new())?.run()?;
    let e = result.evidence?;
    let case = e.invariance("case")?;
    assert_eq!(case.comparisons.row_count(), 12);
    assert_eq!(case.verdict, Invariance::Refuted);
    assert_eq!(e.judgments().len(), 1);
    let trim = &e.judgments()[0];
    assert_eq!(trim.factor, "trim");
    assert_eq!(trim.verdict, Invariance::Supported);
    assert_eq!(trim.comparisons.row_count(), 6);
    let low = trim.comparisons.dataframe().get_column("baseline_trial")?;
    let high = trim.comparisons.dataframe().get_column("variant_trial")?;
    for i in 0..6 {
        assert_eq!(low.u64()?.get(i).unwrap() + 3, high.u64()?.get(i).unwrap());
    }
    assert!(e.invariance("absent").is_err());
    assert!(e.effects().is_err());
    Ok(())
}

#[test]
fn a_missing_observation_leaves_invariance_open_unless_a_counterexample_exists() -> Result<()> {
    let form = MeaningSchema::new().flag("change");
    for (value, verdict) in [(1i64, Invariance::Undetermined), (2, Invariance::Refuted)] {
        let data = GDSDataFrame::new(df!("id"=>[1i64,2], "x"=>[Some(value),None])?);
        let plan = Plan::from_dataset(Dataset::new(data));
        let m = model(
            plan,
            form.clone(),
            when(col("change")).then(col("x")).otherwise(lit(1i64)),
        )?;
        let design = ExperimentalDesign::factorial("id", ("y", DataType::Int64))
            .factor("change", [false, true]);
        let e = m.factorial(design, &PlanEnv::new())?.run()?.evidence?;
        let report = e.invariance("change")?;
        assert_eq!(report.verdict, verdict);
        assert_eq!(
            report
                .comparisons
                .dataframe()
                .get_column("changed")?
                .null_count(),
            1
        );
        assert!(matches!(e.effects(), Err(DesignError::Evidence(_))));
    }
    Ok(())
}

#[test]
fn each_legal_level_does_not_guarantee_a_legal_crossing() {
    let form = MeaningSchema::new().flag("a").flag("b").agree("a", "b");
    let design = ExperimentalDesign::factorial("id", ("y", DataType::Boolean))
        .factor("a", [false, true])
        .factor("b", [false, true]);
    let reason = design.matrix(&form).unwrap_err().to_string();
    assert!(
        reason.contains("trial 1") && reason.contains("must agree"),
        "{reason}"
    );
}

#[test]
fn roster_prevents_a_match_from_defining_away_a_missing_unit() -> Result<()> {
    let env = PlanEnv::new();
    let study = model(source()?, MeaningSchema::new().flag("flag"), col("flag"))?;
    let design =
        ExperimentalDesign::factorial("id", ("y", DataType::Boolean)).factor("flag", [false, true]);
    let population = |ids: &[&str]| -> Result<BaseFrame> {
        Ok(BaseFrame::of(GDSDataFrame::new(df!("id"=>ids)?)))
    };
    let full = design.clone().population(&population(&["a", "b", "c"])?)?;
    assert!(matches!(
        study.factorial(full, &env),
        Err(DesignError::Evidence(_))
    ));
    let matched = design.population(&population(&["a", "b"])?)?;
    assert_eq!(
        study.factorial(matched, &env)?.run()?.evidence?.effects()?[0].estimate,
        1.
    );
    Ok(())
}

#[test]
fn matrix_refuses_duplicate_roles_mixed_types_and_unbounded_expansion() {
    let d = ExperimentalDesign::factorial("id", ("y", DataType::Int64));
    assert!(d.trial_count().is_err());
    assert!(d.clone().factor("id", [true, false]).trial_count().is_err());
    assert!(d
        .clone()
        .factor("mixed", [FeatValue::Number(1), FeatValue::Bool(true)])
        .trial_count()
        .is_err());
    let mut many = d.factor("a", [1i64, 2, 3]).trial_limit(2);
    assert_eq!(many.trial_count().unwrap(), 3);
    assert!(many.matrix(&MeaningSchema::new().number("a")).is_err());
    for i in 0..usize::BITS {
        many = many.factor(&format!("x{i}"), [true, false]);
    }
    assert!(many.trial_count().is_err());
}

#[test]
fn only_distinct_declared_factors_can_be_tested_before_fit() {
    let d =
        ExperimentalDesign::factorial("id", ("y", DataType::Int64)).factor("change", [false, true]);
    assert!(d.clone().test_invariance("y").trial_count().is_err());
    assert!(d
        .test_invariance("change")
        .test_invariance("change")
        .trial_count()
        .is_err());
}

#[test]
fn nonfinite_values_cannot_establish_invariance_or_an_effect() -> Result<()> {
    let form = MeaningSchema::new().flag("change");
    let data = GDSDataFrame::new(df!("id"=>[1i64,2], "x"=>[f64::NAN,f64::INFINITY])?);
    let plan = Plan::from_dataset(Dataset::new(data));
    let m = model(
        plan,
        form,
        when(col("change")).then(col("x")).otherwise(lit(1.0f64)),
    )?;
    let design = ExperimentalDesign::factorial("id", ("y", DataType::Float64))
        .factor("change", [false, true])
        .test_invariance("change");
    let evidence = m.factorial(design, &PlanEnv::new())?.run()?.evidence?;
    let report = &evidence.judgments()[0];
    assert_eq!(report.verdict, Invariance::Undetermined);
    assert_eq!(
        report
            .comparisons
            .dataframe()
            .get_column("changed")?
            .null_count(),
        2
    );
    assert!(evidence.effects().is_err());
    Ok(())
}

#[test]
fn integer_effects_survive_a_large_common_offset() -> Result<()> {
    let m = model(source()?, MeaningSchema::new().number("n"), col("n"))?;
    let design = ExperimentalDesign::factorial("id", ("y", DataType::Int64))
        .factor("n", [1i64 << 54, (1i64 << 54) + 1]);
    let e = m.factorial(design, &PlanEnv::new())?.run()?.evidence?;
    assert_eq!(e.effects()?[0].estimate, 1.0);
    Ok(())
}

#[test]
fn a_broken_sort_promise_preserves_stages_but_withholds_judgment() -> Result<()> {
    let form = MeaningSchema::new()
        .flag("change")
        .sort("pos", "word")
        .with_taxonomy(Taxonomy::from_edges([
            ("N".into(), "word".into()),
            ("NNP".into(), "N".into()),
            ("VB".into(), "word".into()),
        ])?);
    let mark = FeatStruct::Dict([("pos".into(), FeatValue::text("N"))].into());
    let pos = Feature::additive(
        "pos",
        when(col("change")).then(lit("VB")).otherwise(lit("NNP")),
    );
    let m = MetaFrame::build(
        ModelSpec {
            id: ModelId("pos".into()),
            kind: ModelKind::FeatureModel,
            input: ModelView::Features,
            output: ModelView::Features,
            description: None,
        },
        None,
        vec![JudgmentInput::optional(pos, mark)],
        source()?,
    )?
    .with_schema(form);
    let d = ExperimentalDesign::factorial("id", ("pos", DataType::String))
        .factor("change", [false, true])
        .requiring("N")
        .test_invariance("change");
    let result = m.factorial(d, &PlanEnv::new())?.run()?;
    assert!(result.trials[0].broken_promises().is_empty());
    assert_eq!(result.trials[1].broken_promises().len(), 1);
    let error = result.evidence.unwrap_err().to_string();
    assert!(
        error.contains("promised") && error.contains("VB"),
        "{error}"
    );
    Ok(())
}
