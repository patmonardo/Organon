//! Rust client contracts. See crates/polars-python/src/{dataframe,lazyframe}/general.rs,
//! expr/selector.rs and functions/aggregation.rs in the upstream Polars checkout.
use gds::dataframe::prelude::*;

fn frame() -> DataFrame {
    TableBuilder::new()
        .with_i64_column("id", &[1, 2, 3, 4])
        .with_str_column("group", &["a", "a", "a", "b"])
        .with_bool_opt_column("keep", &[Some(true), None, Some(false), Some(true)])
        .build()
        .unwrap()
}

fn ids(table: &DataFrame) -> Vec<i64> {
    table
        .get_column("id")
        .unwrap()
        .i64()
        .unwrap()
        .no_null_iter()
        .collect()
}

#[test]
fn frame_column_access_and_gather() {
    let mut df = frame();
    assert_eq!(df.to_series(-1).unwrap().name(), "keep");
    assert_eq!(df.to_series(-3).unwrap().name(), "id");
    for index in [-4, 3, isize::MIN] {
        assert!(df.to_series(index).is_err());
    }
    let indices = TableBuilder::new()
        .with_u32_column("idx", &[3, 0, 3])
        .build()
        .unwrap();
    let gathered = df.gather(vec![3, 0, 3]).unwrap();
    assert_eq!(ids(&gathered), [4, 1, 4]);
    assert_eq!(
        df.gather_with_series(&indices.get_column("idx").unwrap())
            .unwrap()
            .fingerprint(),
        gathered.fingerprint()
    );
    assert!(df.gather(vec![4]).is_err());
    assert!(df
        .gather_with_series(&df.get_column("group").unwrap())
        .is_err());
    df.set_column_names(&["group", "id", "keep"]).unwrap();
    assert_eq!(df.get_column_index("id").unwrap(), 1);
    assert!(df.set_column_names(&["a", "b", "a"]).is_err());
    assert_eq!(df.columns(), ["group", "id", "keep"]);
}

#[test]
fn series_access_uses_the_same_coordinates_as_frame() {
    let df = frame();
    let keep: GDSSeries = df.series(-1).unwrap();
    assert_eq!(keep.name(), "keep");
    assert_eq!(keep.len(), df.height());
    assert!(keep.has_nulls());
    assert_eq!(keep.null_count(), 1);
    assert_eq!(keep.get_index_signed(-3).unwrap(), AnyValue::Null);
    assert_eq!(keep.get_index(0).unwrap(), AnyValue::Boolean(true));
    assert!(keep.get_index_signed(isize::MIN).is_err());
    assert!(keep.get_index_signed(4).is_err());
    let indices = GDSSeries::from("idx", &[3_u32, 0, 3][..]);
    let ids = df.series(0).unwrap().gather_with_series(&indices).unwrap();
    assert_eq!(
        ids.series()
            .i64()
            .unwrap()
            .no_null_iter()
            .collect::<Vec<_>>(),
        [4, 1, 4]
    );
    assert!(ids.gather_with_series(&keep).is_err());
}

#[test]
fn selectors_are_deferred_and_respect_explicit_order() {
    let df = frame();
    let names = Selector::by_name(&["keep", "id"], true, false);
    assert_eq!(
        df.select_selector(&names).unwrap().columns(),
        ["keep", "id"]
    );
    let indices = Selector::by_index(&[-1, 0], true);
    assert_eq!(
        df.select_selector(&indices).unwrap().columns(),
        ["keep", "id"]
    );
    let pattern = Selector::by_name(&["^gro.*$"], true, true);
    assert_eq!(df.select_selector(&pattern).unwrap().columns(), ["group"]);
    let optional = Selector::by_name(&["absent", "id"], false, false);
    assert_eq!(df.select_selector(&optional).unwrap().columns(), ["id"]);
    let missing = cs::by_name(&["absent", "id"]);
    assert!(cs::expand_selector(df.dataframe(), &missing).is_err());
    assert_eq!(
        cs::expand_selector(df.dataframe(), &optional).unwrap(),
        ["id"]
    );
    let lazy = df
        .lazy()
        .with_columns_exprs(vec![lit(7_i64).alias("extra")])
        .select(vec![Selector::by_index(&[-1, 1], true).into()], None)
        .unwrap();
    let prepared = lazy.prepare().unwrap();
    let restored = GDSPlan::from_bytes(&prepared.plan().to_bytes().unwrap()).unwrap();
    assert_eq!(
        restored.collect_frame().unwrap().columns(),
        ["extra", "group"]
    );
    assert_eq!(
        prepared.collect_frame().unwrap().columns(),
        ["extra", "group"]
    );
    for invalid in [
        cs::by_name(&["missing"]),
        cs::by_index(&[3]),
        Selector::by_index(&[-1, 2], true),
    ] {
        assert!(df.select_selector(&invalid).is_err());
        let deferred = df.lazy().select(vec![invalid.into()], None).unwrap();
        assert!(deferred.prepare().is_err());
    }
}

#[test]
fn selector_algebra_and_nested_dtype_checks() {
    let df = frame();
    let ends = Selector::by_index(&[-1, 0], true);
    let flags = cs::boolean();
    for (selector, expected) in [
        (ends.intersect(&flags), vec!["keep"]),
        (ends.difference(&flags), vec!["id"]),
        (
            ends.exclusive_or(&cs::by_name(&["group", "keep"])),
            vec!["id", "group"],
        ),
        (ends.union(&cs::string()), vec!["id", "group", "keep"]),
        (!cs::by_index(&[-1]), vec!["id", "group"]),
    ] {
        assert_eq!(df.select_selector(&selector).unwrap().columns(), expected);
    }
    assert!(Selector::list(Some(&cs::first())).is_err());
    assert!(Selector::array(Some(&cs::by_name(&["id"])), Some(2)).is_err());
    let lists = df
        .select(&[col("id").implode(true), col("group").implode(true)])
        .unwrap();
    let integers = cs::numeric()
        .intersect(&cs::signed_integer())
        .union(&cs::boolean());
    assert_eq!(
        lists
            .select_selector(&Selector::list(Some(&integers)).unwrap())
            .unwrap()
            .columns(),
        ["id"]
    );
    assert_eq!(
        df.select_selector(&Selector::empty()).unwrap().shape(),
        (0, 0)
    );
}

#[test]
fn temporal_selectors_retain_resolution_and_zone_constraints() {
    use cs::{TimeUnitSet, TimeZoneSet};
    let times = frame()
        .select(&[
            col("id")
                .cast(DataType::Datetime(cs::TimeUnit::Milliseconds, None))
                .alias("ts"),
            col("id")
                .cast(DataType::Duration(cs::TimeUnit::Microseconds))
                .alias("delta"),
        ])
        .unwrap();
    let ms = Selector::datetime(TimeUnitSet::MILLI_SECONDS, TimeZoneSet::Unset);
    let tz = Selector::datetime(TimeUnitSet::all(), TimeZoneSet::AnySet);
    let us = Selector::duration(TimeUnitSet::MICRO_SECONDS);
    assert_eq!(times.select_selector(&ms).unwrap().columns(), ["ts"]);
    assert_eq!(times.select_selector(&tz).unwrap().width(), 0);
    assert_eq!(times.select_selector(&us).unwrap().columns(), ["delta"]);
    assert_eq!(
        cs::datetime().hash(),
        Selector::datetime(TimeUnitSet::all(), TimeZoneSet::Any).hash()
    );
}

#[test]
fn projection_preserves_scalars_aliases_and_selector_lists() {
    let df = frame();
    let inputs = parse_projection(
        &["id".into()],
        &[
            ("z", ExprInput::literal(AnyValue::Int64(7))),
            ("a", "group".into()),
        ],
        Default::default(),
    )
    .unwrap();
    let mut result = df.select(&inputs).unwrap();
    assert_eq!(result.columns(), ["id", "z", "a"]);
    assert_eq!(
        result
            .drop_in_place("z")
            .unwrap()
            .i64()
            .unwrap()
            .no_null_iter()
            .collect::<Vec<_>>(),
        [7, 7, 7, 7]
    );
    assert_eq!(
        df.lazy()
            .select_seq(vec![], None)
            .unwrap()
            .collect_frame()
            .unwrap()
            .shape(),
        (0, 0)
    );
    assert_eq!(
        df.lazy()
            .with_columns(vec![], None)
            .unwrap()
            .collect_frame()
            .unwrap()
            .fingerprint(),
        df.fingerprint()
    );
    let only = ParseExprOptions {
        require_selector: true,
        ..Default::default()
    };
    assert_eq!(
        df.select_inputs(&["group".into(), "id".into()], None, only)
            .unwrap()
            .columns(),
        ["group", "id"]
    );
    assert!(parse_into_expression(expr!(id > 1), only).is_err());
    let packed = parse_projection(
        &[],
        &[("record", cs::all().into())],
        ParseExprOptions {
            structify: true,
            ..Default::default()
        },
    )
    .unwrap();
    let packed = df.lazy().select_exprs(packed).collect_frame().unwrap();
    assert_eq!(packed.shape(), (4, 1));
    assert!(
        matches!(packed.get_column("record").unwrap().dtype(), DataType::Struct(fields) if fields.len() == 3)
    );
}

#[test]
fn predicates_and_constraints_distinguish_removed_rows_from_nulls() {
    let df = frame();
    let conditions = ["keep".into(), expr!(id > 0_i64).into()];
    let constraints = [("group", "a".into())];
    assert_eq!(
        ids(&df.filter_inputs(&conditions, &constraints).unwrap()),
        [1]
    );
    assert_eq!(
        ids(&df.remove_inputs(&conditions, &constraints).unwrap()),
        [2, 3, 4]
    );
    assert_eq!(
        ids(&df
            .lazy()
            .remove_inputs(&["keep".into()], &[])
            .unwrap()
            .collect_frame()
            .unwrap()),
        [2, 3]
    );
    assert_eq!(ids(&df.filter_inputs(&[], &[]).unwrap()), [1, 2, 3, 4]);
    assert!(df.filter_inputs(&[true.into(), true.into()], &[]).is_err());
    assert!(df
        .remove_inputs(&[false.into(), false.into()], &[])
        .is_err());
    assert_eq!(df.remove_inputs(&[], &[]).unwrap().shape(), (0, 3));
    assert_eq!(
        df.filter_inputs(&[false.into()], &[]).unwrap().shape(),
        (0, 3)
    );
    assert_eq!(
        ids(&df.filter_inputs(&[true.into()], &constraints).unwrap()),
        [1, 2, 3]
    );
    assert!(df
        .filter_inputs(&[df.get_column("group").unwrap().into()], &[])
        .is_err());
}

#[test]
fn distinct_rows_use_the_resolved_subset() {
    let mut df = frame();
    assert_eq!(df.n_unique(None).unwrap(), 4);
    assert_eq!(df.n_unique(Some(&[cs::string().as_expr()])).unwrap(), 2);
    assert_eq!(df.n_unique(Some(&[col("keep")])).unwrap(), 3);
    assert_eq!(df.n_unique(Some(&[cs::float().as_expr()])).unwrap(), 1);
    assert_eq!(DataFrame::empty_with_height(3).n_unique(None).unwrap(), 1);
    assert_eq!(DataFrame::empty_with_height(0).n_unique(None).unwrap(), 0);
    df.replace("id", df.get_column("group").unwrap()).unwrap();
    assert_eq!(df.columns(), ["id", "group", "keep"]);
    assert_eq!(df.get_column("id").unwrap().dtype(), &DataType::String);
}

#[test]
fn list_and_array_reductions_run_in_element_scope() {
    use gds::dataframe::expressions::{array::ExprArray, list::ExprList};
    let list = ExprList::new(col("flags"));
    let array = ExprArray::new(col("fixed"));
    let result = frame()
        .select(&[col("keep").implode(true).alias("flags")])
        .unwrap()
        .with_columns(&[col("flags")
            .cast(DataType::Array(Box::new(DataType::Boolean), 4))
            .alias("fixed")])
        .unwrap()
        .select(&[
            list.clone().any().alias("any"),
            array.clone().all().alias("all"),
            list.clone().unique(true).list().len().alias("distinct"),
            array.clone().n_unique().alias("count"),
            array.reverse().arr().get(lit(1), false).alias("second"),
            list.reverse()
                .list()
                .get(lit(1), false)
                .alias("list_second"),
        ])
        .unwrap();
    assert_eq!(
        result.rows().unwrap()[0],
        vec![
            AnyValue::Boolean(true),
            AnyValue::Boolean(false),
            AnyValue::UInt32(3),
            AnyValue::UInt32(3),
            AnyValue::Boolean(false),
            AnyValue::Boolean(false)
        ]
    );
}

#[test]
fn ordered_lazy_projection_and_merge_preserve_keys() {
    let df = frame();
    let named = [("z", "keep".into()), ("a", "group".into())];
    let projection = df.lazy().select(vec!["id".into()], Some(&named)).unwrap();
    assert_eq!(
        projection.collect_frame().unwrap().columns(),
        ["id", "z", "a"]
    );
    let odd = df.gather(vec![0, 2]).unwrap();
    let even = df.gather(vec![1, 3]).unwrap();
    assert_eq!(
        ids(&odd.merge_sorted(&even, &["group", "id"], true).unwrap()),
        [1, 2, 3, 4]
    );
    assert!(odd.merge_sorted(&even, &[], true).is_err());
    assert_eq!(df.sample_n(2, false, None, Some(7)).unwrap().height(), 2);
}

#[test]
fn parquet_statistics_resolve_their_own_footer() {
    use gds::collections::io::parquet;
    let path = std::env::temp_dir().join(format!("gds-client-{}.parquet", std::process::id()));
    parquet::write_table(&path, &frame()).unwrap();
    let flat = parquet::read_column_chunk_metadata(&path);
    let groups = parquet::read_row_group_metadata(&path);
    std::fs::remove_file(path).unwrap();
    let flat = flat.unwrap();
    let groups = groups.unwrap();
    assert_eq!(groups[0].num_rows, 4);
    assert_eq!(flat.len(), 3);
    let stats = flat[0].column.statistics.as_ref().unwrap();
    assert_eq!(stats.min.as_deref(), Some("1"));
    assert_eq!(stats.max.as_deref(), Some("4"));
    assert_eq!(
        groups[0].columns[2].statistics.as_ref().unwrap().null_count,
        Some(1)
    );
}

#[test]
fn deep_plans_resolve_and_collect_on_worker_threads() {
    std::thread::Builder::new()
        .stack_size(2 * 1024 * 1024)
        .spawn(|| {
            let mut lazy = frame().lazy();
            for _ in 0..48 {
                lazy = lazy.with_columns_exprs(vec![(col("id") + lit(1_i64)).alias("id")]);
            }
            assert_eq!(
                lazy.collect_schema().unwrap().get("id"),
                Some(&DataType::Int64)
            );
            assert_eq!(
                ids(&lazy.prepare().unwrap().collect_frame().unwrap()),
                [49, 50, 51, 52]
            );
        })
        .unwrap()
        .join()
        .unwrap();
}
