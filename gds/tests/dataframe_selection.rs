//! Public client contracts for comparisons, masks and reductions.
use gds::dataframe::prelude::*;

fn bakery() -> PolarsResult<DataFrame> {
    TableBuilder::new()
        .with_str_column("kind", &["plain", "seeded", "plain", "seeded"])
        .with_i64_opt_column("rolls", &[Some(14), Some(9), Some(23), None])
        .build()
}

fn flags(s: GDSSeries) -> Vec<Option<bool>> {
    s.series().bool().unwrap().iter().collect()
}

#[test]
fn comparisons_produce_named_masks_and_propagate_nulls() -> PolarsResult<()> {
    let frame = bakery()?;
    let s = frame.column("rolls")?;
    let (t, f) = (Some(true), Some(false));
    assert_eq!(s.eq(14)?.name(), "rolls");
    assert_eq!(flags(s.eq(14)?), [t, f, f, None]);
    assert_eq!(flags(s.neq(14)?), [f, t, t, None]);
    assert_eq!(flags(s.lt(14)?), [f, t, f, None]);
    assert_eq!(flags(s.gt(14)?), [f, f, t, None]);
    assert_eq!(flags(s.lt_eq(14)?), [t, t, f, None]);
    assert_eq!(flags(s.gt_eq(14.)?), [t, f, t, None]);
    assert_eq!(flags(s.eq(&s)?), [t, t, t, None]);
    assert_eq!(flags(s.eq_missing(&s)?), [t, t, t, t]);
    assert_eq!(flags(s.neq_missing(14)?), [f, t, t, t]);
    assert_eq!(flags(frame.column("kind")?.eq("plain")?), [t, f, t, f]);
    assert_eq!(flags(s.is_null()), [f, f, f, t]);
    assert_eq!(flags(s.is_not_null()), [t, t, t, f]);
    assert!(s.eq("14").is_err());
    assert!(s.lt(GDSSeries::from("short", &[1, 2][..])).is_err());
    Ok(())
}

#[test]
fn equality_checks_names_dtypes_and_missing_values_explicitly() -> PolarsResult<()> {
    let frame = bakery()?;
    let s = frame.column("rolls")?;
    assert!(frame.equals(&frame));
    assert!(!frame.equals_with_nulls(&frame, false));
    assert!(!frame.equals(&frame.rename(&["rolls"], &["quantity"], true)?));
    assert!(s.equals(&s));
    assert!(!s.equals_with_options(&s, false, false, false));
    let a = GDSSeries::from("a", &[1, 2][..]);
    let b = GDSSeries::from("b", &[1_i64, 2][..]);
    assert!(a.equals(&b));
    assert!(!a.equals_with_options(&b, true, false, true));
    assert!(!a.equals_with_options(&b, false, true, true));
    Ok(())
}

#[test]
fn series_frame_and_lazy_filters_agree_including_unknowns() -> PolarsResult<()> {
    let frame = bakery()?;
    let rolls = frame.column("rolls")?;
    let mask = rolls.gt_eq(14)?;
    let kept = frame.filter(&mask)?;
    let rest = frame.remove(&mask)?;
    assert_eq!(kept.shape(), (2, 2));
    assert_eq!(rest.shape(), (2, 2));
    assert!(kept.column("rolls")?.equals(&rolls.filter(&mask)?));
    assert!(rest.column("rolls")?.equals(&rolls.remove(&mask)?));
    assert_eq!(rest.column("rolls")?.null_count(), 1);
    assert_eq!(frame.filter(mask.not()?)?.height(), 1);
    assert!(frame
        .lazy()
        .filter(col("rolls").gt_eq(lit(14)))
        .collect_frame()?
        .equals(&kept));
    assert!(frame
        .lazy()
        .remove(col("rolls").gt_eq(lit(14)))
        .collect_frame()?
        .equals(&rest));
    assert!(frame
        .filter_inputs(&[(&mask).into()], &[("kind", "plain".into())])?
        .equals(&kept));
    assert!(frame.remove_inputs(&[mask.into()], &[])?.equals(&rest));
    assert!(frame.filter(&rolls).is_err());
    assert!(rolls.filter(&rolls).is_err());
    assert!(rolls.remove(&rolls).is_err());
    let short = GDSSeries::from("short", &[true, false][..]);
    assert!(frame.filter(&short).is_err());
    assert!(rolls.filter(&short).is_err());
    assert!(rolls.is_null().and(&short).is_err());
    Ok(())
}

#[test]
fn mask_logic_and_boolean_reductions_observe_unknowns() -> PolarsResult<()> {
    let frame = bakery()?;
    let s = frame.column("rolls")?;
    let high = s.gt(25)?;
    let plain = frame.column("kind")?.eq("plain")?;
    assert_eq!(high.any(false)?, None);
    assert_eq!(high.any(true)?, Some(false));
    assert_eq!(high.not()?.all(false)?, None);
    assert_eq!(high.not()?.all(true)?, Some(true));
    assert_eq!(high.and(&plain)?.any(false)?, Some(false));
    assert_eq!(high.or(&s.is_null())?.any(false)?, Some(true));
    assert!(s.any(true).is_err());
    Ok(())
}

#[test]
fn series_reductions_preserve_types_and_handle_empty_inputs() -> PolarsResult<()> {
    let s = bakery()?.column("rolls")?;
    assert_eq!((s.len(), s.count(), s.n_unique()?), (4, 3, 4));
    assert!(s.approx_n_unique()? > 0);
    assert_eq!(s.first(false), AnyValue::Int64(14));
    assert_eq!(s.last(false), AnyValue::Null);
    assert_eq!(s.last(true), AnyValue::Int64(23));
    assert_eq!(s.arg_min()?, Some(1));
    assert_eq!(s.arg_max()?, Some(2));
    assert_eq!(s.sum()?, AnyValue::Int64(46));
    assert_eq!(s.min()?, AnyValue::Int64(9));
    assert_eq!(s.max()?, AnyValue::Int64(23));
    assert_eq!(s.product()?, AnyValue::Int64(14 * 9 * 23));
    assert_eq!(s.median()?, AnyValue::Float64(14.));
    assert_eq!(
        s.quantile(0.25, QuantileMethod::Linear)?,
        AnyValue::Float64(11.5)
    );
    assert!(s.quantile(f64::NAN, QuantileMethod::Linear).is_err());
    let empty = s.filter(&s.lt(0)?)?;
    assert_eq!(empty.mean()?, AnyValue::Null);
    assert_eq!(empty.sum()?, AnyValue::Int64(0));
    assert_eq!(empty.first(true), AnyValue::Null);
    assert_eq!(empty.arg_max()?, None);
    let a = GDSSeries::from("a", &[1, 3][..]);
    assert_eq!(a.mean()?, AnyValue::Float64(2.));
    assert_eq!(a.std(0)?, AnyValue::Float64(1.));
    assert_eq!(a.var(1)?, AnyValue::Float64(2.));
    assert_eq!(a.bitwise_and()?, AnyValue::Int32(1));
    assert_eq!(a.bitwise_or()?, AnyValue::Int32(3));
    assert_eq!(a.bitwise_xor()?, AnyValue::Int32(2));
    Ok(())
}

#[test]
fn frame_reductions_match_expression_helpers() -> PolarsResult<()> {
    let frame =
        bakery()?.select(&[col("rolls"), col("rolls").fill_null(lit(0)).alias("filled")])?;
    let method = QuantileMethod::Linear;
    for (actual, expression) in [
        (frame.sum()?, sum(&[])),
        (frame.min()?, min(&[])),
        (frame.max()?, max(&[])),
        (frame.mean()?, mean(&[])),
        (frame.median()?, median(&[])),
        (frame.product()?, product(&[])),
        (frame.std(1)?, std(&[], 1)),
        (frame.var(1)?, var(&[], 1)),
        (frame.quantile(0.25, method)?, quantile(&[], 0.25, method)),
        (frame.count()?, count(&["rolls", "filled"])),
        (
            frame.approx_n_unique()?,
            cs::all().as_expr().approx_n_unique(),
        ),
    ] {
        assert_eq!(actual.shape(), (1, 2));
        assert!(actual.equals(&frame.select(&[expression])?));
    }
    assert_eq!(
        frame.count()?.column("rolls")?.first(false),
        AnyValue::UInt32(3)
    );
    assert!(frame.quantile(-1., method).is_err());
    Ok(())
}

#[test]
fn grouped_filter_replays_as_a_plan_with_distinct_row_and_value_counts() {
    let frame = bakery().unwrap();
    let lazy = frame
        .lazy()
        .remove(col("rolls").lt(lit(10)))
        .group_by(vec![col("kind")], true)
        .agg(vec![
            len().alias("rows"),
            agg!(count(rolls) as known),
            agg!(sum(rolls) as total),
        ]);
    let prepared = lazy.prepare().unwrap();
    let replay = GDSPlan::from_bytes(&prepared.plan().to_bytes().unwrap()).unwrap();
    let output = prepared.collect_frame().unwrap();
    assert!(output.equals(&replay.collect_frame().unwrap()));
    assert_eq!(
        output.column("rows").unwrap().last(false),
        AnyValue::UInt32(1)
    );
    assert_eq!(
        output.column("known").unwrap().last(false),
        AnyValue::UInt32(0)
    );
    assert_eq!(
        output.column("total").unwrap().first(false),
        AnyValue::Int64(37)
    );
}

#[test]
fn horizontal_reductions_return_one_value_per_row() -> PolarsResult<()> {
    let data = TableBuilder::new()
        .with_i64_column("plain", &[14, 23, 30])
        .with_i64_opt_column("seeded", &[Some(9), Some(17), None])
        .build()?;
    assert_eq!(data.sum_horizontal(true)?.last(false), AnyValue::Int64(30));
    assert_eq!(data.sum_horizontal(false)?.last(false), AnyValue::Null);
    assert_eq!(
        data.mean_horizontal(true)?.first(false),
        AnyValue::Float64(11.5)
    );
    assert_eq!(data.max_horizontal()?.first(false), AnyValue::Int64(14));
    assert_eq!(data.min_horizontal()?.first(false), AnyValue::Int64(9));
    let sums = data.select(&[cum_sum_horizontal(&[col("plain"), col("seeded")])?])?;
    assert_eq!(sums.shape(), (3, 1));
    assert!(cum_sum_horizontal(&[]).is_err());
    Ok(())
}

#[test]
fn filtering_list_elements_preserves_batches_and_empty_lists() -> PolarsResult<()> {
    let batches =
        GDSSeries::from_list_i64("batches", &[vec![14, 9], vec![], vec![23, 17], vec![8]]);
    let keep = element().gt_eq(lit(14));
    let filtered = batches.list().filter(keep.clone())?;
    let expected = GDSSeries::from_list_i64("batches", &[vec![14], vec![], vec![23, 17], vec![]]);
    assert!(filtered.equals(&expected));
    let frame = DataFrame::from_series(vec![batches.into_series()])?;
    let result = frame
        .lazy()
        .select_exprs(vec![list_ns(col("batches")).filter(keep)])
        .collect_frame()?;
    assert_eq!(result.height(), 4);
    assert!(result.column("batches")?.equals(&expected));
    Ok(())
}

#[test]
fn filtering_one_expression_leaves_the_other_aggregates_in_scope() -> PolarsResult<()> {
    let frame = bakery()?;
    let plain = col("kind").eq(lit("plain"));
    let totals = frame.select(&[
        len().alias("batches"),
        col("rolls").filter(plain.clone()).sum().alias("plain"),
        col("rolls").sum().alias("all"),
    ])?;
    assert_eq!(
        totals.row(0)?,
        [
            AnyValue::UInt32(4),
            AnyValue::Int64(37),
            AnyValue::Int64(46)
        ]
    );
    let selected = frame.filter(plain)?;
    assert_eq!(selected.height(), 2);
    assert_eq!(selected.column("rolls")?.sum()?, AnyValue::Int64(37));
    Ok(())
}
