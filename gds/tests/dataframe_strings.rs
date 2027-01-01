//! Series and Expr clients use the same String kernels on the same typed inputs.
use gds::dataframe::prelude::*;

fn text(items: &[&str]) -> GDSSeries {
    GDSSeries::from("label", items)
}

fn numbers(items: &[i64]) -> GDSSeries {
    GDSSeries::from("n", items)
}

#[test]
fn slices_names_and_chunks_keep_the_source_intact() -> PolarsResult<()> {
    let original = numbers(&[1, 2, 3]);
    let mut s = original.alias("batch");
    s.append(&numbers(&[4, 5]))?;
    assert_eq!(s.chunk_lengths(), [3, 2]);
    assert_eq!(s.n_chunks(), 2);
    assert_eq!(s.name(), "batch");
    let chunks = s.get_chunks();
    assert!(chunks[0].equals(&original));
    assert!(chunks[1].equals(&numbers(&[4, 5])));
    assert_eq!(chunks[1].name(), "batch");
    assert!(s.head(2).equals(&numbers(&[1, 2])));
    assert!(s.tail(2).equals(&numbers(&[4, 5])));
    assert!(s.slice(-3, None).equals(&numbers(&[3, 4, 5])));
    assert!(s.slice(2, Some(1)).equals(&numbers(&[3])));
    assert!(s.slice(-10, None).equals(&s));
    assert_eq!(s.rechunk().n_chunks(), 1);
    assert_eq!(s.n_chunks(), 2);
    s.rename("rolls").extend(&numbers(&[6]))?;
    s.shrink_to_fit();
    assert!(s.estimated_size() > 0);
    assert!(s.new_from_index(5, 2)?.equals(&numbers(&[6, 6])));
    assert!(s.new_from_index(6, 1).is_err());
    assert_eq!(s.clear().to_frame()?.shape(), (0, 1));
    assert_eq!(s.clear().dtype(), &DataType::Int64);
    assert_eq!(s.clear().name(), "rolls");
    assert_eq!(original.name(), "n");
    assert_eq!(original.len(), 3);
    Ok(())
}

#[test]
fn casting_and_order_distinguish_nulls_from_bad_values() -> PolarsResult<()> {
    let values = text(&["10", "bad", "2"]);
    assert!(values.cast(&DataType::Int64, true, false).is_err());
    let n = values.cast(&DataType::Int64, false, false)?;
    let sorted = n.sort(false, true, false)?;
    assert!(sorted.is_sorted(false, true)?);
    assert!(sorted.is_sorted_ascending_flag());
    assert_eq!(sorted.first(false), AnyValue::Int64(2));
    assert_eq!(sorted.last(false), AnyValue::Null);
    assert!(!n.is_sorted(false, true)?);
    assert!(n.sort(true, false, true)?.is_sorted_descending_flag());
    assert!(numbers(&[2, 1])
        .set_sorted_flag(true)
        .is_sorted_descending_flag());
    assert_eq!(
        numbers(&[257])
            .cast(&DataType::UInt8, true, true)?
            .first(false),
        AnyValue::UInt8(1)
    );
    assert_eq!(numbers(&[1, -1]).shrink_dtype()?.dtype(), &DataType::Int8);
    Ok(())
}

#[test]
fn zip_set_and_numeric_operations_validate_their_operands() -> PolarsResult<()> {
    let x = numbers(&[1, 2, 3]);
    let y = numbers(&[2, 3, 4]);
    let mask = x.gt(1)?;
    assert!(x.zip_with(&mask, &y)?.equals(&numbers(&[2, 2, 3])));
    let set = x.set(&mask, 9)?;
    assert_eq!(set.name(), "n");
    assert!(set.equals_with_options(&numbers(&[1, 9, 9]), true, true, true));
    assert!(x.set(&mask, &y).is_err());
    assert!(x.set(&y, 1).is_err());
    assert!(x.zip_with(&mask, &y.head(2)).is_err());
    assert!(x.bitand(&y)?.equals(&numbers(&[0, 2, 0])));
    assert!(x.bitor(&y)?.equals(&numbers(&[3, 3, 7])));
    assert!(x.bitxor(&y)?.equals(&numbers(&[3, 1, 7])));
    assert!(x.not_()?.equals(&numbers(&[-2, -3, -4])));
    assert!(x.bitand(&y.head(2)).is_err());
    assert_eq!(x.dot(&y)?, AnyValue::Int64(20));
    assert!(x.dot(&text(&["a"])).is_err());
    assert_eq!(x.skew(true)?, Some(0.0));
    assert_eq!(x.kurtosis(true, true)?, Some(-1.5));
    assert_eq!(x.div(2.)?.floor()?.last(false), AnyValue::Float64(1.));
    assert_eq!(
        x.reshape(&[1, -1])?.dtype(),
        &DataType::Array(Box::new(DataType::Int64), 3)
    );
    assert!(x.reshape(&[2, 2]).is_err());
    assert!(x.reshape(&[i64::MAX, 5]).is_err());
    Ok(())
}

#[test]
fn cleaning_can_flow_straight_into_filters_and_counts() -> PolarsResult<()> {
    let raw = GDSSeries::from(
        "label",
        &[Some("  Rye "), Some("RYE\t"), None, Some("Plain")][..],
    );
    let cleaned = raw.str().strip_whitespace()?.str().to_lowercase()?;
    let mask = cleaned.str().starts_with("ry")?;
    assert_eq!(raw.to_frame()?.filter(&mask)?.height(), 2);
    assert!(cleaned.filter(&mask)?.equals(&text(&["rye", "rye"])));
    let counts = cleaned.value_counts(true, false, "batches", false)?;
    assert_eq!(counts.shape(), (3, 2));
    assert_eq!(counts.column("batches")?.first(false), AnyValue::UInt32(2));
    assert_eq!(
        counts.column("label")?.get_index(0)?.extract_str(),
        Some("rye")
    );
    assert_eq!(
        cleaned
            .value_counts(true, false, "fraction", true)?
            .column("fraction")?
            .first(false),
        AnyValue::Float64(0.5)
    );
    assert!(cleaned.value_counts(false, false, "label", false).is_err());
    assert_eq!(cleaned.to_dummies(Some("_"), false, true)?.shape(), (4, 2));
    assert_eq!(cleaned.get_fmt(2, 1)?, "null");
    assert!(cleaned.get_fmt(4, 1).is_err());
    Ok(())
}

#[test]
fn literal_and_regex_splits_have_different_meanings() -> PolarsResult<()> {
    let source = text(&["a--b/c", "d"]);
    let parts = source.str().split_regex(lit("[-/]+"), true)?;
    assert!(parts.get_list(0).unwrap().equals(&text(&["a", "b", "c"])));
    assert!(parts.get_list(1).unwrap().equals(&text(&["d"])));
    assert!(parts.get_list(2).is_none());
    let inclusive = source.str().split_regex_inclusive(lit("[-/]+"), true)?;
    assert!(inclusive
        .get_list(0)
        .unwrap()
        .equals(&text(&["a--", "b/", "c"])));
    assert_eq!(source.str().split("[-/]+")?.get_list(0).unwrap().len(), 1);
    assert!(source.str().split_regex(lit("["), true).is_err());
    assert_eq!(source.str().split_regex(lit("["), false)?.null_count(), 2);
    Ok(())
}

#[test]
fn named_groups_unnest_and_replay_with_row_dependent_patterns(
) -> Result<(), Box<dyn std::error::Error>> {
    let labels = text(&["Rye-12", "Plain-7", "unknown"]);
    let pattern = r"^(?<bread>[A-Za-z]+)-(?<quantity>\d+)$";
    let groups = labels.str().extract_groups(pattern)?;
    assert_eq!(groups.struct_fields()?, ["bread", "quantity"]);
    let result = groups.struct_unnest()?;
    assert_eq!(
        result.column("bread")?.get_index(0)?.extract_str(),
        Some("Rye")
    );
    assert_eq!(
        result
            .column("quantity")?
            .str()
            .to_integer(10, None, true)?
            .sum()?,
        AnyValue::Int64(19)
    );
    assert_eq!(result.column("quantity")?.null_count(), 1);
    assert!(labels.str().extract_groups("(").is_err());
    let frame = labels
        .to_frame()?
        .with_columns(&[lit("-+").alias("pattern")])?;
    let lazy = frame.lazy().select_exprs(vec![
        str_ns(col("label"))
            .extract_groups(pattern)?
            .alias("fields"),
        str_ns(col("label"))
            .split_regex(col("pattern"), true)
            .alias("parts"),
        format_str("Batch {}", &[col("label")])?.alias("display"),
    ]);
    let prepared = lazy.prepare()?;
    let restored = GDSPlan::from_bytes(&prepared.plan().to_bytes()?)?.collect_frame()?;
    assert!(restored.equals(&prepared.collect_frame()?));
    assert!(restored.column("fields")?.equals(&groups));
    assert_eq!(
        restored.column("display")?.get_index(1)?.extract_str(),
        Some("Batch Plain-7")
    );
    assert!(restored
        .column("parts")?
        .get_list(0)
        .unwrap()
        .equals(&text(&["Rye", "12"])));
    assert!(ExprString::format("{} {}", &[col("label")]).is_err());
    Ok(())
}

#[test]
fn unicode_normalization_encoding_and_literal_column_names() -> PolarsResult<()> {
    let a = text(&["é", "e\u{301}", "🥖"]).alias("^not-a-pattern$");
    let normalized = a.str().normalize(UnicodeForm::NFC)?;
    assert_eq!(normalized.n_unique()?, 2);
    assert_eq!(a.str().len_bytes()?.last(false), AnyValue::UInt32(4));
    assert_eq!(a.str().len_chars()?.last(false), AnyValue::UInt32(1));
    assert_eq!(a.get_fmt(2, 1)?, "\"🥖\"");
    assert!(a.as_str().contains("🥖"));
    let star = text(&["abc"]).alias("*");
    assert_eq!(
        star.str().hex_encode()?.get_index(0)?.extract_str(),
        Some("616263")
    );
    assert_eq!(
        star.str().base64_encode()?.get_index(0)?.extract_str(),
        Some("YWJj")
    );
    assert!(star
        .to_frame()?
        .select(&[col_exact("*")])?
        .column("*")?
        .equals(&star));
    Ok(())
}

#[test]
fn inferred_text_types_keep_their_column_name() -> PolarsResult<()> {
    let items = text(&[r#"{"n":5}"#, r#"{"n":7}"#]).str_json_decode(None)?;
    assert_eq!(items.name(), "label");
    assert_eq!(
        items.struct_unnest()?.column("n")?.sum()?,
        AnyValue::Int64(12)
    );
    let prices = text(&["1.20", "5.90"]).str_to_decimal_infer(2)?;
    assert!(matches!(prices.dtype(), DataType::Decimal(_, 2)));
    let ambiguity: GDSSeries = "raise".into();
    let dates =
        text(&["2026-05-04 07:30:00"]).str_to_datetime_infer(None, true, true, &ambiguity)?;
    assert_eq!(
        dates.dtype(),
        &DataType::Datetime(TimeUnit::Microseconds, None)
    );
    Ok(())
}

#[test]
fn unicode_scalars_handle_invalid_inputs_and_survive_plan_replay(
) -> Result<(), Box<dyn std::error::Error>> {
    let labels = GDSSeries::from(
        "words",
        &[Some("A"), Some("€uro"), Some("🥖"), Some(""), None][..],
    );
    let codes = labels.str().to_code_point()?;
    assert_eq!(codes.dtype(), &DataType::UInt32);
    assert_eq!(codes.name(), "words");
    assert_eq!(codes.null_count(), 2);
    assert_eq!(codes.get_index(2)?, AnyValue::UInt32('🥖' as u32));
    let first = codes.str().from_code_point()?;
    assert_eq!(first.get_index(1)?.extract_str(), Some("€"));
    assert_eq!(first.get_index(3)?, AnyValue::Null);
    let lazy =
        labels.to_frame()?.lazy().select_exprs(vec![
            str_ns(str_ns(col("words")).to_code_point()).from_code_point()
        ]);
    let prepared = lazy.prepare()?;
    let restored = GDSPlan::from_bytes(&prepared.plan().to_bytes()?)?.collect_frame()?;
    assert!(restored
        .column("words")?
        .equals_with_options(&first, true, true, true));
    assert!(prepared.collect_frame()?.equals(&restored));
    for invalid in [-1, 0xd800, 0xdfff, 0x110000] {
        assert!(numbers(&[65, invalid]).str().from_code_point().is_err());
    }
    assert!(GDSSeries::from("bad", &[u64::MAX][..])
        .str()
        .from_code_point()
        .is_err());
    assert!(text(&["65"]).str().from_code_point().is_err());
    assert_eq!(
        numbers(&[]).str().from_code_point()?.dtype(),
        &DataType::String
    );
    Ok(())
}

#[test]
fn default_search_uses_regex_and_replace_many_observes_leftmost() -> PolarsResult<()> {
    let raw = text(&["abc", "x."]);
    assert_eq!(raw.str().contains(".", None, true)?.all(false)?, Some(true));
    assert_eq!(
        raw.str().find(".", Some(true), true)?.first(false),
        AnyValue::Null
    );
    let patterns = text(&["b", "abc"]);
    let replacements = text(&["X", "Y"]);
    let result = |leftmost| {
        raw.str()
            .replace_many((&patterns).into(), (&replacements).into(), false, leftmost)
    };
    assert_eq!(result(false)?.get_index(0)?.extract_str(), Some("aXc"));
    assert_eq!(result(true)?.get_index(0)?.extract_str(), Some("Y"));
    Ok(())
}

#[test]
fn binary_positions_are_bytes_across_series_and_replayed_expressions(
) -> Result<(), Box<dyn std::error::Error>> {
    use gds::collections::dataframe::expressions::binary::ExprBinary;
    let bytes = GDSSeries::from("payload", &[Some("éx"), Some("cat"), Some(""), None][..]).cast(
        &DataType::Binary,
        true,
        false,
    )?;
    let offsets = numbers(&[0, -1, 0, 1]);
    let bin = bytes.bin();
    assert_eq!(bin.head(1)?.binary()?.get(0), Some(&[0xc3][..]));
    assert_eq!(bin.tail(1)?.binary()?.get(0), Some(&b"x"[..]));
    assert_eq!(bin.slice(-2, 1)?.binary()?.get(0), Some(&[0xa9][..]));
    assert_eq!(bin.get(-1, true)?.u8()?.get(1), Some(b't'));
    assert!(bin.get(0, false).is_err());
    let indexed = bin.get_expr(lit(&offsets), true)?;
    assert_eq!(
        indexed.u8()?.iter().collect::<Vec<_>>(),
        [Some(0xc3), Some(b't'), None, None]
    );
    let frame =
        GDSDataFrame::from_series(vec![bytes.into_series(), offsets.clone().into_series()])?;
    let expr = ExprBinary::new(col("payload"));
    let plan = frame
        .lazy()
        .select_exprs(vec![
            expr.clone().head(1)?.alias("first"),
            expr.clone().tail(1)?.alias("last"),
            expr.clone().slice(-2, 1)?.alias("part"),
            expr.clone()
                .slice_expr(col("n"), lit(1_i64))
                .alias("dynamic"),
            expr.clone().head_expr(col("n")).alias("prefix"),
            expr.clone().tail_expr(col("n")).alias("suffix"),
            expr.get_expr(col("n"), true).alias("byte"),
        ])
        .prepare()?;
    let replay = GDSPlan::from_bytes(&plan.plan().to_bytes()?)?.collect_frame()?;
    assert!(replay.equals(&plan.collect_frame()?));
    for (name, expected) in [
        ("first", bin.head(1)?),
        ("last", bin.tail(1)?),
        ("part", bin.slice(-2, 1)?),
        ("dynamic", bin.slice_expr(lit(&offsets), lit(1_i64))?),
        ("prefix", bin.head_expr(lit(&offsets))?),
        ("suffix", bin.tail_expr(lit(&offsets))?),
        ("byte", indexed),
    ] {
        assert!(
            replay.column(name)?.equals(&GDSSeries::new(expected)),
            "{name}"
        );
    }
    Ok(())
}
