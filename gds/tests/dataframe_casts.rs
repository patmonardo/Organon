use gds::dataframe::prelude::*;

type Result = std::result::Result<(), Box<dyn std::error::Error>>;

#[test]
fn strict_checks_values_at_execution_and_permissive_keeps_the_rows() -> Result {
    let raw = GDSSeries::from("reading", &[Some("12"), None, Some("bad")][..]);
    let frame = raw.to_frame()?;
    let schema = Schema::from_pairs([("reading", DataType::Int64)], true)?;
    assert!(raw.cast(&DataType::Int64, true, false).is_err());
    assert!(frame.cast_schema(&schema, true).is_err());
    let mut strict = frame.lazy().cast_schema(&schema, true);
    assert_eq!(Schema::from_lazy(&mut strict)?, schema);
    assert!(strict.collect_frame().is_err());

    let expected = GDSSeries::from("reading", &[Some(12_i64), None, None][..]);
    let eager = frame.cast_schema(&schema, false)?;
    assert_eq!(Schema::from_frame(&eager), schema);
    assert!(expected.equals(&raw.cast(&DataType::Int64, false, false)?));
    assert!(eager.equals(&expected.to_frame()?));
    assert!(eager.equals(&frame.lazy().cast_schema(&schema, false).collect_frame()?));
    assert_eq!(frame.column("reading")?.null_count(), 1);
    assert!(eager.cast_schema(&schema, true)?.equals(&eager));
    Ok(())
}

#[test]
fn named_casts_are_literal_and_missing_columns_always_fail() -> Result {
    let frame = GDSSeries::from("*", &["12"][..])
        .to_frame()?
        .with_columns(&[lit("abc").alias("label")])?;
    let schema = Schema::from_pairs([("*", DataType::Int64)], true)?;
    let missing = Schema::from_pairs([("typo", DataType::Int64)], true)?;
    for strict in [false, true] {
        let eager = frame.cast_schema(&schema, strict)?;
        assert_eq!(Schema::from_frame(&eager).names(), ["*", "label"]);
        assert_eq!(eager.column("label")?.dtype(), &DataType::String);
        assert!(eager.equals(&frame.lazy().cast_schema(&schema, strict).collect_frame()?));
        assert!(eager.equals(
            &frame
                .lazy()
                .cast([("*".into(), DataType::Int64)].into(), strict)
                .collect_frame()?
        ));
        assert!(frame.cast_schema(&missing, strict).is_err());
        assert!(frame
            .lazy()
            .cast_schema(&missing, strict)
            .collect_frame()
            .is_err());
    }
    Ok(())
}

#[test]
fn nan_is_present_and_propagates_until_explicitly_removed() -> Result {
    let frame = GDSSeries::from("x", &[Some(2.0), Some(f64::NAN), None][..]).to_frame()?;
    let x = col("x");
    let summary = frame.select(&[
        x.clone().count().alias("present"),
        x.clone().mean().alias("mean"),
        x.drop_nans().mean().alias("clean_mean"),
    ])?;
    assert_eq!(
        summary
            .column("present")?
            .get_index(0)?
            .try_extract::<u32>()?,
        2
    );
    assert!(summary
        .column("mean")?
        .get_index(0)?
        .try_extract::<f64>()?
        .is_nan());
    assert_eq!(
        summary
            .column("clean_mean")?
            .get_index(0)?
            .try_extract::<f64>()?,
        2.0
    );
    Ok(())
}

#[test]
fn strict_float_conversion_can_still_merge_distinct_integers() -> Result {
    let origin = 1_i64 << 53;
    let ticks = GDSSeries::from("tick", &[origin, origin + 1][..]);
    let floats = ticks.cast(&DataType::Float64, true, false)?;
    assert_eq!(floats.get_index(0)?, floats.get_index(1)?);
    let restored = floats.cast(&DataType::Int64, true, false)?;
    assert!(!ticks.equals(&restored));
    Ok(())
}
