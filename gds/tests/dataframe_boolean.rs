use gds::dataframe::prelude::*;

#[test]
fn series_and_expressions_match_the_kleene_table() -> PolarsResult<()> {
    let (t, f, u) = (Some(true), Some(false), None);
    let frame = tbl_def!(
        (a: Option<bool> => [t,t,t,f,f,f,u,u,u]),
        ("b": Option<bool> => [t,f,u,t,f,u,t,f,u])
    )?;
    let a = frame.column("a")?;
    let b = frame.column("b")?;
    let out = frame
        .lazy()
        .select_exprs(vec![
            expr!(a && b).alias("both"),
            expr!(a || b).alias("either"),
            expr!(a ^ b).alias("xor"),
            expr!(!a).alias("negated"),
            all_horizontal([col("a"), col("b")])?.alias("horizontal_all"),
            any_horizontal([col("a"), col("b")])?.alias("horizontal_any"),
            expr!(a || (!a)).alias("excluded_middle"),
        ])
        .collect_frame()?;
    for (name, series, values) in [
        ("both", a.and(&b)?, [t, f, u, f, f, f, u, f, u]),
        ("either", a.or(&b)?, [t, t, t, t, f, u, t, u, u]),
        ("xor", a.xor(&b)?, [f, t, u, t, f, u, u, u, u]),
        ("negated", a.not()?, [f, f, f, t, t, t, u, u, u]),
        (
            "excluded_middle",
            a.or(&a.not()?)?,
            [t, t, t, t, t, t, u, u, u],
        ),
    ] {
        let expected = GDSSeries::from(name, &values[..]);
        assert!(series.equals(&expected), "{name}");
        assert!(out.column(name)?.equals(&expected), "{name}");
    }
    assert!(out.column("both")?.equals(&out.column("horizontal_all")?));
    assert!(out.column("either")?.equals(&out.column("horizontal_any")?));
    Ok(())
}

#[test]
fn literal_booleans_broadcast_and_do_not_resolve_as_column_names() -> PolarsResult<()> {
    let frame = tbl_def!(
        (a: Option<bool> => [Some(true),Some(false),None]),
        ("true": bool => [false,false,false]),
        (enabled: bool => [true,true,true])
    )?;
    let a = frame.column("a")?;
    let out = frame.select(&[
        expr!(a && true).alias("same"),
        expr!(a || false).alias("also_same"),
        expr!(a ^ true).alias("opposite"),
        expr!(a && false).alias("never"),
        expr!(a || true).alias("always"),
    ])?;
    assert!(out.column("same")?.equals(&a));
    assert!(out.column("also_same")?.equals(&a));
    assert!(out.column("opposite")?.equals(&a.xor(&true.into())?));
    assert!(out.column("never")?.equals(&frame.column("true")?));
    assert!(out.column("always")?.equals(&frame.column("enabled")?));
    assert!(a
        .xor(&GDSSeries::from("short", &[true, false][..]))
        .is_err());
    assert!(a.xor(&GDSSeries::from("integer", &[1_i64][..])).is_err());
    Ok(())
}

#[test]
fn reductions_distinguish_no_reports_from_unknown_reports() -> PolarsResult<()> {
    for (values, any, all) in [
        (vec![], Some(false), Some(true)),
        (vec![None], None, None),
        (vec![None, Some(false)], None, Some(false)),
        (vec![None, Some(true)], Some(true), None),
        (vec![None, Some(true), Some(false)], Some(true), Some(false)),
    ] {
        let p = GDSSeries::from("p", &values[..]);
        assert_eq!(p.any(false)?, any);
        assert_eq!(p.all(false)?, all);
        assert_eq!(p.any(true)?, Some(values.contains(&Some(true))));
        assert_eq!(p.all(true)?, Some(!values.contains(&Some(false))));
        let reduced = p.to_frame()?.select(&[
            col("p").any(false).alias("any"),
            col("p").all(false).alias("all"),
        ])?;
        assert_eq!(reduced.column("any")?.get_index(0)?.extract_bool(), any);
        assert_eq!(reduced.column("all")?.get_index(0)?.extract_bool(), all);
    }
    Ok(())
}
