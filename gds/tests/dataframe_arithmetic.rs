//! External Rust client contracts for Frame and Series arithmetic.
use gds::dataframe::prelude::*;

fn series(name: &str, values: &[i64]) -> GDSSeries {
    GDSSeries::from(name, values)
}

fn ints(s: GDSSeries) -> Vec<Option<i64>> {
    s.series().i64().unwrap().iter().collect()
}

#[test]
fn series_operations_preserve_order_names_and_nulls() -> PolarsResult<()> {
    let frame = TableBuilder::new()
        .with_i64_opt_column("count", &[Some(7), None, Some(-7)])
        .build()?;
    let count = frame.column("count")?;
    let sizes = series("size", &[2, 4, 3]);
    assert_eq!(ints((&count + &sizes)?), [Some(9), None, Some(-4)]);
    assert_eq!(ints((&count - &sizes)?), [Some(5), None, Some(-10)]);
    assert_eq!(ints((&count * &sizes)?), [Some(14), None, Some(-21)]);
    assert_eq!(ints(count.floordiv(&sizes)?), [Some(3), None, Some(-3)]);
    assert_eq!(ints((&count % &sizes)?), [Some(1), None, Some(2)]);
    assert_eq!(ints((&count / 2_i64)?), [Some(3), None, Some(-4)]);
    let fraction = count.div(2_f64)?;
    assert_eq!(fraction.dtype(), &DataType::Float64);
    assert_eq!(fraction.get_index(0)?, AnyValue::Float64(3.5));
    assert_eq!(count.get_index(0)?, AnyValue::Int64(7));
    assert!(frame.column("missing").is_err());
    Ok(())
}

#[test]
fn scalars_work_on_either_side_and_keep_the_column_name() -> PolarsResult<()> {
    let s = series("x", &[2, 4]);
    assert_eq!(ints((10_i64 - &s)?), [Some(8), Some(6)]);
    assert_eq!(ints((12_i64 / &s)?), [Some(6), Some(3)]);
    assert_eq!(ints((11_i64 % &s)?), [Some(1), Some(3)]);
    assert_eq!(ints((3_i64 * &s)?), [Some(6), Some(12)]);
    assert_eq!((1.5_f64 + &s)?.name(), "x");
    assert_eq!(ints(s.add(1_i64)?.mul(3_i64)?), [Some(9), Some(15)]);
    assert_eq!(s.div(0_i64)?.null_count(), 2);
    assert_eq!(s.floordiv(0_i64)?.null_count(), 2);
    assert_eq!((0.5_f64 * &s)?.get_index(0)?, AnyValue::Float64(1.));
    Ok(())
}

#[test]
fn broadcast_preserves_height_and_rejects_unpaired_rows() -> PolarsResult<()> {
    let frame = tbl_def!((x: i64 => [7, 8, 9]), (y: i64 => [2, 4, 6]))?;
    let step = series("step", &[2, 2, 4]);
    let added = (&frame + &step)?;
    assert_eq!(ints(added.column("x")?), [Some(9), Some(10), Some(13)]);
    assert_eq!(ints(added.column("y")?), [Some(4), Some(6), Some(10)]);
    assert_eq!(
        ints(frame.sub(frame.get_column("y")?)?.column("x")?),
        [Some(5), Some(4), Some(3)]
    );
    assert_eq!(
        ints((&frame * 2_i64)?.column("y")?),
        [Some(4), Some(8), Some(12)]
    );
    assert_eq!(
        frame.div(2_f64)?.column("x")?.get_index(0)?,
        AnyValue::Float64(3.5)
    );
    assert_eq!(
        ints(frame.rem(&step)?.column("x")?),
        [Some(1), Some(0), Some(1)]
    );
    assert_eq!(
        ints(frame.floordiv(&step)?.column("x")?),
        [Some(3), Some(4), Some(2)]
    );
    let short = series("short", &[1, 2]);
    assert!(frame.add(&short).is_err());
    assert!(frame.head(1).mul(&step).is_err());
    assert!(step.floordiv(&short).is_err());
    assert!(short.add(&step).is_err());
    assert_eq!(frame.head(0).add(1_i64)?.shape(), (0, 2));
    Ok(())
}

#[test]
fn paired_frames_align_positions_and_pad_missing_cells() -> PolarsResult<()> {
    let a = tbl_def!((x: i64 => [7, 8, 9]), (y: i64 => [2, 4, 6]))?;
    let b = tbl_def!((y: i64 => [2, 3]), (x: i64 => [1, 2]))?;
    assert_eq!((&a + &b)?.columns(), ["x", "y"]);
    assert_eq!(ints(a.add_df(&b)?.column("x")?), [Some(9), Some(11), None]);
    assert_eq!(ints((&a - &b)?.column("y")?), [Some(1), Some(2), None]);
    assert_eq!(ints((&a * &b)?.column("x")?), [Some(14), Some(24), None]);
    assert_eq!(ints((&a / &b)?.column("y")?), [Some(2), Some(2), None]);
    assert_eq!(ints((&a % &b)?.column("x")?), [Some(1), Some(2), None]);
    assert_eq!(
        ints(a.floordiv_df(&b)?.column("x")?),
        [Some(3), Some(2), None]
    );
    let narrow = tbl_def!((x: i64 => [2]))?;
    for result in [
        a.sub_df(&narrow)?,
        narrow.add_df(&a)?,
        a.floordiv_df(&narrow)?,
    ] {
        assert_eq!(result.shape(), (3, 2));
        assert_eq!(result.column("y")?.null_count(), 3);
        assert_eq!(result.column("x")?.null_count(), 2);
    }
    Ok(())
}

#[test]
fn empty_frames_retain_height_and_unsupported_types_are_fallible() -> PolarsResult<()> {
    let empty = DataFrame::empty_with_height(3);
    assert_eq!(empty.floordiv(4_i64)?.shape(), (3, 0));
    assert_eq!(empty.add(4_i64)?.shape(), (3, 0));
    assert_eq!(
        empty.div_df(&DataFrame::empty_with_height(1))?.shape(),
        (3, 0)
    );
    let names = tbl_def!((name: ["Mon", "Tue"]))?;
    assert!(names.floordiv(2_i64).is_err());
    assert!(names.column("name")?.floordiv(2_i64).is_err());
    Ok(())
}

#[test]
fn numeric_list_and_array_operations_keep_their_shape() -> PolarsResult<()> {
    let list = GDSSeries::from_list_i64("amounts", &[vec![2, 3], vec![4, 5]]);
    let fixed = list
        .series()
        .cast(&DataType::Array(Box::new(DataType::Int64), 2))?;
    let doubled = list.mul(2_i64)?;
    let row = doubled.series().list()?.get_as_series(0).unwrap();
    assert_eq!(ints(GDSSeries::new(row)), [Some(4), Some(6)]);
    let result = GDSSeries::new(fixed).add(3_i64)?;
    let row = result.series().array()?.get_as_series(1).unwrap();
    assert_eq!(ints(GDSSeries::new(row)), [Some(7), Some(8)]);
    Ok(())
}
