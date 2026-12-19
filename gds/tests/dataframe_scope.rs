//! Cross-check nested and grouped quantification against independent tables.
use gds::dataframe::prelude::*;

#[test]
fn nested_scope_agrees_with_horizontal_evaluation() -> PolarsResult<()> {
    let (t, f, u) = (Some(true), Some(false), None);
    let input = tbl_def!(
        (a: Option<bool> => [t,t,t,f,f,f,u,u,u]),
        (b: Option<bool> => [t,f,u,t,f,u,t,f,u])
    )?;
    let frame = input.select(&[
        concat_arr(&[col("a"), col("b")])?.alias("pair"),
        all_horizontal([col("a"), col("b")])?.alias("both"),
        any_horizontal([col("a"), col("b")])?.alias("either"),
    ])?;
    let pairs = frame.column("pair")?;
    let list = pairs.arr().to_list()?;
    let both = frame.column("both")?;
    let either = frame.column("either")?;
    assert!(both.equals(&pairs.arr().all_kleene()?));
    assert!(both.equals(&list.list().all_kleene()?));
    assert!(either.equals(&pairs.arr().any_kleene()?));
    assert!(either.equals(&list.list().any_kleene()?));
    assert_eq!(list.list().all()?.get_index(8)?.extract_bool(), Some(true));
    assert_eq!(pairs.arr().any()?.get_index(8)?.extract_bool(), Some(false));
    let reduced = frame
        .lazy()
        .select_exprs(vec![
            arr_ns(col("pair")).all_kleene().alias("both"),
            arr_ns(col("pair")).any_kleene().alias("either"),
        ])
        .collect_frame()?;
    assert!(both.equals(&reduced.column("both")?));
    assert!(either.equals(&reduced.column("either")?));
    Ok(())
}

#[test]
fn all_two_event_two_detector_assignments_obey_quantifier_order() -> PolarsResult<()> {
    // Order false < unknown < true. AND is minimum and OR is maximum.
    let states = [Some(false), None, Some(true)];
    let mut groups = Vec::new();
    let mut a = Vec::new();
    let mut b = Vec::new();
    let mut every = Vec::new();
    let mut same = Vec::new();
    for n in 0_i64..81 {
        let [x, y, z, w] = [1, 3, 9, 27].map(|place| (n / place % 3) as usize);
        groups.extend([n, n]);
        a.extend([states[x], states[z]]);
        b.extend([states[y], states[w]]);
        let per_event = x.max(y).min(z.max(w));
        let fixed = x.min(z).max(y.min(w));
        assert!(fixed <= per_event);
        every.push(states[per_event]);
        same.push(states[fixed]);
    }
    let input = TableBuilder::new()
        .with_i64_column("run", &groups)
        .with_bool_opt_column("a", &a)
        .with_bool_opt_column("b", &b)
        .build()?;
    let result = input
        .lazy()
        .group_by(vec![col("run")], true)
        .agg(vec![
            any_horizontal([col("a"), col("b")])?
                .all(false)
                .alias("every"),
            col("a").all(false).alias("a_all"),
            col("b").all(false).alias("b_all"),
        ])
        .with_columns_exprs(vec![expr!(a_all || b_all).alias("same")])
        .collect_frame()?;
    assert!(result
        .column("every")?
        .equals(&GDSSeries::from("every", &every[..])));
    assert!(result
        .column("same")?
        .equals(&GDSSeries::from("same", &same[..])));
    Ok(())
}
