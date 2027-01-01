//! Nested values should stay in the client DSL in eager and deferred use.
use gds::dataframe::prelude::*;

fn pairs() -> PolarsResult<GDSSeries> {
    GDSSeries::from_list_i64("counts", &[vec![2, 1], vec![0, 3]])
        .list()
        .to_array(2)
}

#[test]
fn list_operations_preserve_rows_and_support_series_operands() -> PolarsResult<()> {
    let left = GDSSeries::from_list_i64("orders", &[vec![2, 1, 1], vec![], vec![4]]);
    let right = GDSSeries::from_list_i64("extra", &[vec![2, 3]]);
    for (operation, expected) in [
        (SetOperation::Intersection, vec![2_i64]),
        (SetOperation::Union, vec![1, 2, 3]),
        (SetOperation::Difference, vec![1]),
        (SetOperation::SymmetricDifference, vec![1, 3]),
    ] {
        let result = left.list().set_operation(&right, operation)?;
        assert_eq!(result.len(), 3);
        let sorted = result.get_list(0).unwrap().sort(false, false, false)?;
        assert!(sorted.equals(&GDSSeries::from("item", expected.as_slice())));
        let deferred = left
            .to_frame()?
            .select(&[list_ns(col("orders")).set_operation(lit(&right), operation)])?;
        assert!(result.equals(&deferred.column("orders")?));
    }
    assert!(left
        .list()
        .set_union(&right)?
        .equals(&left.list().set_operation(&right, SetOperation::Union)?));
    assert_eq!(
        left.list().slice(1, None)?.list().sum()?.first(false),
        AnyValue::Int64(2)
    );
    assert_eq!(left.list().explode()?.len(), 5);
    assert_eq!(left.list().explode_with_options(false, true)?.len(), 4);
    Ok(())
}

#[test]
fn arrays_broadcast_and_validate_shape_and_type() -> PolarsResult<()> {
    let counts = pairs()?;
    let price = GDSSeries::from("price", &[2.5_f64, 3.][..]).reshape(&[1, 2])?;
    let totals = counts.arr().dot(&price)?;
    assert_eq!(totals.dtype(), &DataType::Float64);
    assert!(totals.equals(&GDSSeries::from("total", &[8., 9.][..])));
    assert!(price.arr().dot(&counts)?.equals(&totals));
    assert!(counts.arr().dot(lit(1)).is_err());
    assert!(counts.arr().dot(&price.arr().to_list()?).is_err());
    assert!(counts.arr().dot(&price.reshape(&[2, 1])?).is_err());
    assert!(counts.arr().to_struct_named(&["only"]).is_err());
    assert_eq!(
        counts
            .arr()
            .slice(1, None, true)?
            .arr()
            .first()?
            .last(false),
        AnyValue::Int64(3)
    );
    Ok(())
}

#[test]
fn inner_nulls_skip_products_and_null_arrays_stay_null() -> PolarsResult<()> {
    let left = GDSSeries::from("qty", &[Some(2_i64), None, None, None][..]).reshape(&[2, 2])?;
    let prices = pairs()?;
    let totals = left.arr().dot(&prices)?;
    assert_eq!(totals.first(false), AnyValue::Int64(4));
    assert_eq!(totals.last(false), AnyValue::Int64(0));
    let missing = left
        .to_frame()?
        .select(&[when(arr_ns(col("qty")).first().is_not_null())
            .then(col("qty"))
            .otherwise(lit(NULL))
            .alias("qty")])?
        .column("qty")?;
    assert_eq!(missing.arr().dot(&prices)?.last(false), AnyValue::Null);
    Ok(())
}

#[test]
fn struct_expansion_keeps_all_columns_and_distinguishes_literal_names() -> PolarsResult<()> {
    let named = pairs()?.arr().to_struct_named(&["*", "^x$"])?;
    let fields = named.struct_();
    assert_eq!(fields.field_exact("*")?.first(false), AnyValue::Int64(2));
    assert_eq!(fields.field_exact("^x$")?.first(false), AnyValue::Int64(1));
    assert!(fields.field_by_name("*").is_err());
    assert_eq!(fields.field_by_index(0)?.name(), "*");
    let both = fields.multiple_fields(&["*"])?;
    assert_eq!(both.column_names(), ["*", "^x$"]);
    assert!(both.equals(&fields.unnest()?));
    let named = fields.rename_fields(&["plain", "seeded"])?;
    let fields = named.struct_();
    assert_eq!(fields.field_by_index(-1)?.name(), "seeded");
    assert_eq!(fields.field_many(&["^p.*$", "seeded"])?.width(), 2);
    assert!(fields.drop(&["bad"], true).is_err());
    assert!(fields.drop(&["bad"], false)?.equals(&named));
    assert_eq!(fields.drop(&["plain"], true)?.struct_fields()?, ["seeded"]);
    Ok(())
}

#[test]
fn struct_projection_and_update_replay_as_distinct_plans() -> Result<(), Box<dyn std::error::Error>>
{
    let source = pairs()?.arr().to_struct_named(&["plain", "seeded"])?;
    let total = (field("plain") + field("seeded")).alias("total");
    let selection = source.struct_().eval(vec![total.clone()])?;
    assert_eq!(selection.name(), "counts");
    assert_eq!(selection.struct_fields()?, ["total"]);
    assert_eq!(
        selection.struct_().field("total")?.first(false),
        AnyValue::Int64(3)
    );
    let update = source.struct_().with_fields(vec![total.clone()])?;
    assert_eq!(update.struct_fields()?, ["plain", "seeded", "total"]);
    let plan = source
        .to_frame()?
        .lazy()
        .select_exprs(vec![
            struct_ns(col("counts"))
                .eval(vec![total.clone()])
                .alias("selected"),
            struct_ns(col("counts"))
                .with_fields(vec![total])
                .alias("updated"),
        ])
        .prepare()?;
    let replay = GDSPlan::from_bytes(&plan.plan().to_bytes()?)?.collect_frame()?;
    assert!(plan.collect_frame()?.equals(&replay));
    assert!(replay.column("selected")?.equals(&selection));
    assert!(replay.column("updated")?.equals(&update));
    assert_eq!(source.struct_().eval(vec![])?.struct_fields()?.len(), 0);
    Ok(())
}

#[test]
fn rename_checks_the_schema_even_without_rows() -> Result<(), Box<dyn std::error::Error>> {
    let source = pairs()?.arr().to_struct()?;
    for names in [&["one"][..], &["x", "x"], &["x", "y", "z"]] {
        assert!(source.struct_().rename_fields(names).is_err());
        let lazy = source
            .clear()
            .to_frame()?
            .lazy()
            .select_exprs(vec![struct_ns(col("counts")).rename_fields(names)]);
        assert!(lazy.prepare().is_err());
    }
    let plan = source
        .to_frame()?
        .lazy()
        .select_exprs(vec![struct_ns(
            struct_ns(col("counts")).rename_fields(&["*", "^x$"]),
        )
        .unnest()])
        .prepare()?;
    let frame = GDSPlan::from_bytes(&plan.plan().to_bytes()?)?.collect_frame()?;
    assert_eq!(frame.column_names(), ["*", "^x$"]);
    assert!(frame.equals(&plan.collect_frame()?));
    Ok(())
}

#[test]
fn parent_nulls_and_empty_lists_have_different_meanings() -> PolarsResult<()> {
    let empty = GDSSeries::from_list_str("items", &[]);
    assert_eq!(empty.dtype(), &DataType::List(Box::new(DataType::String)));
    let items = GDSSeries::from_list_str("items", &[&[], &["z", "a"]]);
    let sorted = items.list().sort(false, true)?.list().first()?;
    assert_eq!(sorted.first(false), AnyValue::Null);
    assert_eq!(sorted.last(false).extract_str(), Some("a"));
    let source = pairs()?.arr().to_struct_named(&["a", "b"])?;
    let named = source
        .to_frame()?
        .select(&[when(struct_ns(col("counts")).field("a").gt(lit(0)))
            .then(col("counts"))
            .otherwise(lit(NULL))
            .alias("counts")])?
        .column("counts")?;
    let renamed = named.struct_().rename_fields(&["x", "y"])?;
    let projected = renamed.struct_().eval(vec![lit(1).alias("constant")])?;
    assert_eq!(renamed.null_count(), 1);
    assert_eq!(projected.null_count(), 1);
    assert_eq!(
        projected.struct_().field("constant")?.last(false),
        AnyValue::Null
    );
    Ok(())
}

#[test]
fn projection_preserves_the_struct_expression_name() -> PolarsResult<()> {
    let frame = pairs()?.to_frame()?;
    let aliased = arr_ns(col("counts"))
        .to_struct_named(&["a", "b"])
        .alias("pair");
    let out = frame.select(&[struct_ns(aliased).eval(vec![field("b")])])?;
    assert_eq!(out.column_names(), ["pair"]);
    assert_eq!(out.column("pair")?.struct_fields()?, ["b"]);
    Ok(())
}

#[test]
fn zero_width_arrays_have_an_empty_dot_product() -> PolarsResult<()> {
    let empty = GDSSeries::from_list_i64("empty", &[vec![], vec![]])
        .list()
        .to_array(0)?;
    let totals = empty.arr().dot(&empty)?;
    assert!(totals.equals(&empty.arr().sum()?));
    assert!(totals.equals(&GDSSeries::from("zeros", &[0_i64, 0][..])));
    Ok(())
}

#[test]
fn a_computed_receipt_can_be_expanded_in_the_projection() -> Result<(), Box<dyn std::error::Error>>
{
    let items =
        GDSSeries::from_list_str("items", &[&["plain", "seeded", "plain"], &["seeded"], &[]]);
    let orders = items.to_frame()?;
    let prices = GDSSeries::from("prices", &[2_u32, 3][..]).reshape(&[1, 2])?;
    let counts = concat_arr(&[
        list_ns(col("items")).count_matches("plain"),
        list_ns(col("items")).count_matches("seeded"),
    ])?;
    let pair = arr_ns(col("counts"));
    let named = pair.clone().to_struct_named(&["plain", "seeded"]);
    let receipt = struct_ns(named).with_fields(vec![pair.dot(&prices).alias("total")]);
    let table = orders
        .lazy()
        .with_columns_exprs(vec![counts.alias("counts")])
        .select_exprs(vec![struct_ns(receipt).unnest()])
        .collect_frame()?;
    assert_eq!(table.column("total")?.first(false), AnyValue::UInt32(7));
    assert_eq!(table.column("total")?.last(false), AnyValue::UInt32(0));
    Ok(())
}

#[test]
fn property_maps_share_order_presence_and_lookup_across_clients(
) -> Result<(), Box<dyn std::error::Error>> {
    let source = GDSSeries::from("n", &[2_i64, 1, 1, 0, -1][..]).to_frame()?;
    let entries = concat_list(&[
        record(vec![
            lit("b").alias("key"),
            lit(NULL).cast(DataType::Int64).alias("value"),
        ]),
        record(vec![lit("a").alias("key"), col("n").alias("value")]),
    ])?;
    let picks = GDSSeries::from("pick", &["a", "b", "a", "b", "a"][..]);
    let source = source.select(&[
        when(col("n").gt_eq(lit(0)))
            .then(list_ns(entries).head_expr(col("n")))
            .otherwise(lit(NULL))
            .alias("m"),
        lit(&picks),
    ])?;
    let raw = source.column("m")?;
    let maps = raw.list().to_map()?;
    let m = maps.map();
    assert!(m.entries()?.equals(&raw));
    assert_eq!(
        m.keys()?.get_list(0).unwrap().first(false).extract_str(),
        Some("b")
    );
    assert_eq!(
        m.values()?.get_list(0).unwrap().last(false),
        AnyValue::Int64(2)
    );
    assert!(m.len()?.equals(&GDSSeries::from(
        "n",
        &[Some(2_u32), Some(1), Some(1), Some(0), None][..]
    )));
    assert!(m.get(&picks)?.equals(&GDSSeries::from(
        "v",
        &[Some(2_i64), None, None, None, None][..]
    )));
    assert!(m.contains_key(&picks)?.equals(&GDSSeries::from(
        "has",
        &[Some(true), Some(true), Some(false), Some(false), None][..]
    )));
    assert_eq!(m.get("a")?.name(), "m");
    assert_eq!(m.get("a")?.first(false), AnyValue::Int64(2));
    assert_eq!(m.contains_key("b")?.first(false), AnyValue::Boolean(true));
    assert_eq!(m.get(NULL)?.null_count(), 5);
    assert_eq!(m.contains_key(NULL)?.first(false), AnyValue::Boolean(false));
    let short = GDSSeries::from("k", &["a", "b"][..]);
    assert!(m.get(&short).is_err());
    assert!(m.contains_key(&short).is_err());

    let map = map_ns(list_ns(col("m")).to_map());
    let projection = vec![
        map.clone().entries().alias("entries"),
        map.clone().keys().alias("keys"),
        map.clone().values().alias("values"),
        map.clone().len().alias("n"),
        map.clone().contains_key(col("pick")).alias("has"),
        map.get(col("pick")).alias("v"),
    ];
    let frame = source.select(&projection)?;
    for (name, values) in [
        ("entries", m.entries()?),
        ("keys", m.keys()?),
        ("values", m.values()?),
        ("n", m.len()?),
        ("has", m.contains_key(&picks)?),
        ("v", m.get(&picks)?),
    ] {
        assert!(frame.column(name)?.equals(&values), "{name}");
    }
    let empty = source.head(0).select(&projection)?;
    assert!(empty.equals(&frame.head(0)));
    let plan = source.lazy().select_exprs(projection).prepare()?;
    let replay = GDSPlan::from_bytes(&plan.plan().to_bytes()?)?.collect_frame()?;
    assert!(frame.equals(&plan.collect_frame()?));
    assert!(frame.equals(&replay));
    Ok(())
}

#[test]
fn property_maps_validate_entries_before_reading_them() -> PolarsResult<()> {
    let frame = GDSSeries::from("n", &[1_i64, 2][..]).to_frame()?;
    for key in [lit("a"), lit(NULL).cast(DataType::String)] {
        let pairs = concat_list(&[
            record(vec![lit("a").alias("key"), col("n").alias("value")]),
            record(vec![key.alias("key"), col("n").alias("value")]),
        ])?;
        let raw = frame.select(&[pairs.alias("m")])?.column("m")?;
        assert!(raw.list().to_map().is_err());
        assert!(raw.map().get("absent").is_err());
        assert!(raw.map().len().is_err());
    }
    assert!(GDSSeries::from_list_i64("bad", &[vec![1, 2]])
        .list()
        .to_map()
        .is_err());
    Ok(())
}
