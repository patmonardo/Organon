//! External client of the DataFrame DSL. No Dataset, graph or engine imports.
use gds::dataframe::prelude::*;

#[test]
fn frame_lazyframe_and_plan_return_the_same_root_type() {
    let frame: gds::GDSDataFrame = tbl_def!((id: i64 => [1, 2, 3])).unwrap();
    let id: Series = frame.get_column("id").unwrap();
    assert_eq!(id.dtype(), &DataType::Int64);
    let predicate: GDSExpr = expr!(id > 1_i64);
    let lazy: GDSLazyFrame = frame.lazy().filter(predicate.clone());
    let prepared: PreparedDataFramePlan = lazy.clone().prepare().unwrap();
    let plan: &GDSPlan = prepared.plan();
    let restored = GDSPlan::from_bytes(&plan.to_bytes().unwrap()).unwrap();
    let expected: gds::DataFrame = tbl_def!((id: i64 => [2, 3])).unwrap();
    let results: [GDSDataFrame; 5] = [
        frame.filter(predicate).unwrap(),
        lazy.collect_frame().unwrap(),
        plan.collect_frame().unwrap(),
        restored.collect_frame().unwrap(),
        prepared.collect_frame().unwrap(),
    ];
    for result in results {
        assert_eq!(result.fingerprint(), expected.fingerprint());
    }
    assert_eq!(frame.shape(), (3, 1));
}

#[test]
fn preparation_refuses_missing_inputs_and_preserves_empty_typed_outputs() {
    let source = tbl_def!((id: i64 => [1])).unwrap();
    let invalid = source.lazy().select_exprs(vec![col("missing")]);
    assert!(matches!(
        invalid.prepare(),
        Err(DataFramePlanError::Polars(_))
    ));

    let prepared = source
        .lazy()
        .filter(expr!(id > 2_i64))
        .select_exprs(vec![col("id").alias("key")])
        .prepare()
        .unwrap();
    assert_eq!(prepared.resolved().schema(), prepared.optimized().schema());
    let result = prepared.collect_frame().unwrap();
    assert_eq!(result.shape(), (0, 1));
    assert_eq!(result.schema().get("key"), Some(&DataType::Int64));
}

#[test]
fn inspection_respects_the_configured_lazyframe() {
    let frame = tbl_def!((id: i64 => [1, 2])).unwrap();
    let lazy = frame
        .lazy()
        .with_columns_exprs(vec![expr!(id * 2_i64).alias("unused")])
        .select_exprs(vec![col("id")]);
    let mut flags = QueryOptFlags::default();
    flags.set_projection_pushdown(false);
    let prepared = lazy.with_optimizations(flags).prepare().unwrap();
    let contains_unused = |plan: &GDSIrPlan| {
        plan.nodes()
            .iter()
            .any(|n| n.schema().get("unused").is_some())
    };
    assert!(contains_unused(prepared.optimized()));
    // A detached logical plan uses Polars defaults on replay.
    assert!(!contains_unused(&prepared.plan().optimized().unwrap()));
    assert_eq!(
        prepared.collect_frame().unwrap().fingerprint(),
        frame.fingerprint()
    );
}
