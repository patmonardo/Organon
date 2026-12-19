//! A window's mapping determines which results belong on the original rows.
use gds::dataframe::prelude::*;

fn events() -> PolarsResult<DataFrame> {
    tbl_def!(
        (id: i64 => [1,2,3,4,5]),
        (run: ["A","B","A","B","A"]),
        (value: i64 => [10,20,30,40,50])
    )
}

#[test]
fn join_keeps_the_full_group_at_each_original_row() -> PolarsResult<()> {
    let members = col("id").over_with_options(Some([col("run")]), None, WindowMapping::Join)?;
    let result = events()?.with_columns(&[members.alias("members")])?;
    let groups = result.column("members")?;
    let expected = GDSSeries::from_list_i64(
        "members",
        &[
            vec![1, 3, 5],
            vec![2, 4],
            vec![1, 3, 5],
            vec![2, 4],
            vec![1, 3, 5],
        ],
    );
    assert!(groups.equals(&expected));
    assert!(result.column("id")?.equals(&events()?.column("id")?));
    Ok(())
}

#[test]
fn explode_can_shorten_groups_so_map_the_identifiers_too() -> PolarsResult<()> {
    let input = events()?;
    let first_two = |name: &str| {
        col(name)
            .head(Some(2))
            .over_with_options(Some([col("run")]), None, WindowMapping::Explode)
    };
    let result = input
        .select(&[first_two("id")?, first_two("value")?])?
        .sort(&["id"], Default::default())?;
    assert!(result.equals(
        &input
            .filter(col("id").lt(lit(5_i64)))?
            .select_columns(&["id", "value"])?
    ));
    let incompatible = col("id").head(Some(2)).over([col("run")])?;
    assert!(input.with_columns(&[incompatible.alias("short")]).is_err());
    Ok(())
}

#[test]
fn ordered_shift_has_no_predecessor_outside_its_partition() -> PolarsResult<()> {
    let input = events()?;
    let lag = col("id").shift(lit(1_i64)).over_with_options(
        Some([col("run")]),
        Some((
            [col("value")],
            SortOptions {
                descending: true,
                ..Default::default()
            },
        )),
        WindowMapping::GroupsToRows,
    )?;
    let result = input.select(&[lag.alias("previous")])?;
    let expected = GDSSeries::from("previous", &[Some(3_i64), Some(4), Some(5), None, None][..]);
    assert!(result.column("previous")?.equals(&expected));
    Ok(())
}
