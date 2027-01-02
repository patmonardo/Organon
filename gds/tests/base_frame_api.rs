//! Exercise the public GQL API from outside the Kernel crate.
use gds::collections::dataset::base_frame::api::*;
use gds::collections::dataset::oculus::OculusHandle;
use gds::shell::{FrameAnalysis, ShellComponent};
use gds::tbl_def;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn graph() -> Result<KnowledgeGraph> {
    let nodes = tbl_def!((id: ["a", "b", "c"]))?;
    let links = tbl_def!(
        (id: ["first", "second", "reverse", "unrelated"]),
        (source: ["a", "a", "b", "a"]),
        (target: ["b", "b", "a", "c"]),
        (kind: ["CITES", "CITES", "CITES", "MENTIONS"]),
    )?;
    Ok(KnowledgeGraph::new(nodes, links)?)
}

fn citations() -> AstNode {
    matching(node("a"), [outgoing("r", node("b")).with_type("CITES")])
}

#[test]
fn inspecting_a_table_exposes_its_data_and_scan_without_a_graph() -> Result<()> {
    let table = tbl_def!((amount: i64 => [30, 40]))?;
    let base = BaseFrame::of(table.clone());
    let inspected = base.inspect();
    assert!(inspected.dataframe.equals(&table));
    assert!(std::ptr::eq(inspected.dataframe, base.node().dataframe()));
    assert!(std::ptr::eq(inspected.lazyframe, base.link().lazyframe()));
    assert!(std::ptr::eq(inspected.plan, base.path().plan()));
    assert!(!inspected.plan.kinds().contains(&"Join"));
    let report = inspected.to_string();
    assert!(report.contains("Node (DataFrame): 2 row(s)"));
    assert!(report.contains("amount"));
    Ok(())
}

#[test]
fn local_and_bound_matches_retain_the_same_witnesses_and_replay() -> Result<()> {
    let query = gql_return!(citations(); r.id as witness, b.id as cited);
    let sources = graph()?.sources();
    let local = BaseFrame::match_pattern(&query, &sources)?;
    let link = Link::match_pattern(&query, &sources)?;
    let collected = BaseFrame::collect_link(link)?;
    let statement = Statement::new(query, sources);
    let bound = BaseFrame::gql(&statement, None, None)?;

    for base in [local, collected, bound] {
        let node: &Node = base.node();
        let link: &Link = base.link();
        let path: &Path = base.path();
        let rows = node.dataframe();
        let witnesses = rows.get_column("witness")?;
        let cited = rows.get_column("cited")?;
        let mut matches = witnesses
            .str()?
            .iter()
            .zip(cited.str()?.iter())
            .collect::<Vec<_>>();
        matches.sort_unstable();
        assert_eq!(
            matches,
            [
                (Some("first"), Some("b")),
                (Some("reverse"), Some("a")),
                (Some("second"), Some("b")),
            ]
        );
        assert!(base.inspect().plan.kinds().contains(&"Join"));
        assert!(path.collect()?.dataframe().equals(rows));
        assert!(Path::from_link(link).collect()?.dataframe().equals(rows));
    }
    Ok(())
}

#[test]
fn undirected_path_visits_each_citation_from_both_ends() -> Result<()> {
    let walk = matching(node("a"), [undirected("r", node("b")).with_type("CITES")]);
    let query = gql_return!(walk; a.id as start, r.id as witness, b.id as finish);
    let base = BaseFrame::match_pattern(&query, &graph()?.sources())?;
    let rows = base.dataframe();
    let starts = rows.get_column("start")?;
    let links = rows.get_column("witness")?;
    let ends = rows.get_column("finish")?;
    let mut visits = starts
        .str()?
        .no_null_iter()
        .zip(links.str()?.no_null_iter())
        .zip(ends.str()?.no_null_iter())
        .collect::<Vec<_>>();
    visits.sort_unstable();
    assert_eq!(
        visits,
        [
            (("a", "first"), "b"),
            (("a", "reverse"), "b"),
            (("a", "second"), "b"),
            (("b", "first"), "a"),
            (("b", "reverse"), "a"),
            (("b", "second"), "a"),
        ]
    );
    assert!(base.path().collect()?.dataframe().equals(rows));
    Ok(())
}

#[test]
fn arguments_and_cancellation_belong_to_one_gql_call() -> Result<()> {
    let query = citations().where_expr(gql_col("a", "id").eq(gql_arg("source")));
    let statement = Statement::new(gql_return!(query; b.id as cited), graph()?.sources());
    let args =
        |id: &str| SourceArguments::from([("source".into(), SourceValue::String(id.into()))]);
    let signal = CancellationToken::default();
    signal.cancel();
    assert!(matches!(
        BaseFrame::gql(&statement, Some(&args("a")), Some(&signal)),
        Err(SourceError::Cancelled)
    ));
    let base = BaseFrame::gql(&statement, Some(&args("a")), None)?;
    assert_eq!(base.row_count(), 2);
    assert_eq!(
        BaseFrame::gql(&statement, Some(&args("c")), None)?.row_count(),
        0
    );
    let via_statement = statement.run_base(Some(&args("a")), None)?;
    let via_oculus = OculusHandle::new().gql(&statement, Some(&args("a")), None)?;
    assert!(via_statement.dataframe().equals(base.dataframe()));
    assert!(via_oculus.dataframe().equals(base.dataframe()));
    Ok(())
}

#[test]
fn native_and_graph_workflow_calls_share_one_shell_name() -> Result<()> {
    let analysis = FrameAnalysis::Gql {
        statement: Statement::new(gql_return!(citations(); b.id as cited), graph()?.sources()),
        args: None,
    };
    assert_eq!(GQL_COMPONENT, "analytics.gql");
    assert_eq!(analysis.component(), GQL_COMPONENT);
    let published: Vec<_> = ShellComponent::all()
        .into_iter()
        .filter(|component| component.canonical_name() == GQL_COMPONENT)
        .map(ShellComponent::name)
        .collect();
    assert_eq!(published, [GQL_COMPONENT]);
    for name in [GQL_COMPONENT, "oculus.gql"] {
        assert_eq!(
            ShellComponent::named(name).unwrap().canonical_name(),
            GQL_COMPONENT
        );
    }
    Ok(())
}

#[test]
fn a_link_property_becomes_the_same_feature_on_other_occurrences() -> Result<()> {
    use gds::collections::dataframe::{col, lit};
    use gds::collections::dataset::{core::ConceptDriver, link::object::LinkColumn, Rows, Table};

    let original = Table::new("observations")
        .text("role", ["author", "editor"])
        .build_base()?;
    let link = original
        .node()
        .with_properties(vec![col("role").eq(lit("author")).alias("is_author")]);
    let saved = link.frames()?;
    let reopened = Link::from_frames(&saved)?;
    let feature = reopened.as_feature()?;
    assert_eq!(feature.read_columns(), ["role"]);
    assert_eq!(feature.added_columns(), ["is_author"]);
    let result = BaseFrame::collect_link(reopened)?;
    assert_eq!(
        Rows::of_base("link", "original", &result).bool("is_author")?,
        [true, false]
    );

    // Parallel relationships and repeated traversal occurrences retain their order.
    let input = Table::new("links")
        .text("id", ["a", "b", "c", "a"])
        .text("source", ["1", "1", "2", "1"])
        .text("target", ["2", "2", "3", "2"])
        .text("kind", ["CREDIT"; 4])
        .opt_text(
            "role",
            vec![
                Some("editor".into()),
                None,
                Some("author".into()),
                Some("editor".into()),
            ],
        )
        .build()?;
    let column = LinkColumn::from_dataframe(input)?;
    let properties = column.property_stream(2);
    let projected = properties.dataset().table();
    assert_eq!(projected.column_names(), ["id", "role"]);
    for record in column.iter() {
        assert!(record
            .properties()
            .equals_with_nulls(&projected.slice(record.row() as i64, 1), true));
    }
    for size in [1, 3, 8] {
        let mut actual = Vec::new();
        for batch in column.property_stream(size).with_feature(&feature).iter() {
            let batch = batch?;
            let ids = batch.column("id")?.str()?;
            let marks = batch.column("is_author")?.bool()?;
            for (id, mark) in ids.iter().zip(marks.iter()) {
                actual.push((id.unwrap().to_owned(), mark));
            }
        }
        assert_eq!(
            actual,
            [
                ("a".to_owned(), Some(false)),
                ("b".to_owned(), None),
                ("c".to_owned(), Some(true)),
                ("a".to_owned(), Some(false)),
            ]
        );
    }
    Ok(())
}

#[test]
fn a_link_cannot_drop_part_of_its_method_to_become_a_feature() -> Result<()> {
    use gds::collections::dataframe::{col, lit};

    let base = BaseFrame::of(tbl_def!((amount: i64 => [10, 20]))?);
    let mark = col("amount").gt(lit(12_i64)).alias("large");
    let link = base.node().with_properties(vec![mark.clone()]);
    assert!(base.link().as_feature().is_err());
    assert!(link.clone().filter(col("large")).as_feature().is_err());
    assert!(link
        .with_properties(vec![col("large").not().alias("small")])
        .as_feature()
        .is_err());
    for exprs in [
        vec![col("amount").sum().alias("total")],
        vec![lit(0_i64).alias("amount")],
        vec![col("unknown").alias("absent")],
        vec![mark, col("amount").alias("copy")],
    ] {
        assert!(base.node().with_properties(exprs).as_feature().is_err());
    }
    Ok(())
}

#[test]
fn a_feature_can_define_a_virtual_relationship_and_keep_both_link_tables() -> Result<()> {
    use gds::collections::dataframe::{col, lit};
    use gds::collections::dataset::{core::ConceptDriver, Feature, Rows};

    // Extract the rule on a different subject. Neither original row can
    // supply a positive answer on the destination graph.
    let original = BaseFrame::of(tbl_def!((kind: ["MENTIONS", "OTHER"]))?);
    let feature = original
        .node()
        .with_properties(vec![col("kind").eq(lit("CITES")).alias("citation")])
        .as_feature()?;
    let graph = graph()?;
    let edges = BaseFrame::of(graph.links().clone());
    let mut marked = edges.node().with_feature(&feature)?;
    assert!(marked.column().is_none());
    assert!(marked.frames()?.get("properties").is_none());
    assert!(marked.clone().with_feature(&feature).is_err());
    assert!(edges
        .node()
        .with_feature(&Feature::additive("flag", col("absent")))
        .is_err());

    let sources = GraphSources::new(graph.sources().nodes, marked.graph_links()?);
    let path = matching(node("a"), [outgoing("r", node("b"))]).where_expr(gql_col("r", "citation"));
    let answer = BaseFrame::match_pattern(&gql_return!(path; r.id as witness), &sources)?;
    let mut ids = Rows::of_base("answer", "rows", &answer).text("witness")?;
    ids.sort();
    assert_eq!(ids, ["first", "reverse", "second"]);
    assert!(answer
        .path()
        .collect()?
        .dataframe()
        .equals(answer.dataframe()));

    marked.materialize_column()?;
    let saved = marked.frames()?;
    let reopened = Link::from_frames(&saved)?;
    let stored = reopened.column().expect("property table").dataframe();
    assert_eq!(
        Rows::of("link", "properties", stored).bool("citation")?,
        [true, true, true, false]
    );
    assert!(Path::from_link(&reopened)
        .collect()?
        .dataframe()
        .equals(stored));
    // A new computation must not reuse the previous column's cached values.
    let revised = reopened.with_feature(&Feature::additive("other", col("citation").not()))?;
    assert!(revised.column().is_none());
    assert_eq!(
        Rows::of("link", "properties", revised.collect_column()?.dataframe()).bool("other")?,
        [false, false, false, true]
    );
    Ok(())
}

#[test]
fn a_directory_checks_both_virtual_schemas_before_polars_reads_values() -> Result<()> {
    use gds::collections::dataframe::{col, pl::DataType};
    use gds::collections::dataset::{
        core::{FrameError, FrameSchema},
        directory, Feature,
    };
    use gds::frame_schema;

    let dir = directory::build_with([
        frame_schema! { Document { id: String, year_text: String, year: Int64 } },
        frame_schema! { TooNarrow { id: String } },
        FrameSchema::open("Citation", [("kind", DataType::String)]),
        FrameSchema::open("BadKind", [("kind", DataType::Boolean)]),
    ])?;
    // A strict cast of this value must fail at execution. Schema resolution
    // can still tell that the prospective column is an integer.
    let nodes = BaseFrame::of(tbl_def!((id: ["a"]), (year_text: ["unknown"]))?);
    let year = Feature::additive("year", col("year_text").strict_cast(DataType::Int64));
    let computed = nodes.node().with_feature(&year)?;
    let links = graph()?.sources().links;
    let bind = |node_path: &str, link_path: &str| {
        directory::graph_sources(
            &dir,
            (node_path, computed.graph_nodes()?),
            (link_path, links.clone()),
        )
    };
    assert!(matches!(bind("/schemas/TooNarrow", "/schemas/Citation"),
        Err(FrameError::Schema { frame, ground, .. }) if frame == "/schemas/TooNarrow" && ground.contains("year_text")));
    assert!(matches!(bind("/schemas/Document", "/schemas/BadKind"),
        Err(FrameError::Schema { frame, ground, .. }) if frame == "/schemas/BadKind" && ground.contains("kind")));
    let sources = bind("/schemas/Document", "/schemas/Citation")?;
    assert!(sources.nodes.scan().collect_frame().is_err());
    Ok(())
}

// openCypher 9, p. 67, Tables 53 and 54. A film connects two people
// through the stored target of both Links.
#[test]
fn shortest_paths_between_people_through_films() -> Result<()> {
    use gds::collections::dataframe::lit;
    use gds::collections::dataset::dsl::functions::graph::{
        gql_at, gql_field, gql_length, gql_nodes,
    };

    let nodes = tbl_def!(
        (id:["martin","oliver","michael","wall","president"]),
        (label:["Person","Person","Person","Movie","Movie"]),
        (name:["Martin Sheen","Oliver Stone","Michael Douglas","Wall Street","The American President"]),
    )?;
    let links = tbl_def!(
        (id:["1","2","3","4","5"]),
        (source:["martin","michael","oliver","martin","michael"]),
        (target:["wall","wall","wall","president","president"]),
        (kind:["ACTED_IN","ACTED_IN","DIRECTED","ACTED_IN","ACTED_IN"]),
    )?;
    let graph = KnowledgeGraph::new(nodes, links)?;
    let person = |var, name: &'static str| {
        node(var)
            .with_label("Person")
            .with_property("name", lit(name))
    };
    let martin = person("a", "Martin Sheen");
    let one = shortest_path(
        "p",
        martin.clone(),
        undirected("r", person("b", "Oliver Stone")),
        1..=15,
    );
    let all = all_shortest_paths(
        "p",
        martin,
        undirected("r", person("b", "Michael Douglas")),
        1..,
    );
    for (walk, expected) in [
        (one, vec!["Wall Street"]),
        (all, vec!["Wall Street", "The American President"]),
    ] {
        let movie = gql_field(gql_at(gql_nodes("p"), lit(1i64)), "name");
        let query = gql_return!(walk; film = movie, hops = gql_length("p"));
        let base = BaseFrame::match_pattern(&query, &graph.sources())?;
        let rows = base.dataframe();
        assert_eq!(
            rows.get_column("film")?
                .str()?
                .no_null_iter()
                .collect::<Vec<_>>(),
            expected
        );
        assert_eq!(
            rows.get_column("hops")?
                .i64()?
                .no_null_iter()
                .collect::<Vec<_>>(),
            vec![2; expected.len()]
        );
        assert!(base.path().collect()?.dataframe().equals(rows));
    }
    Ok(())
}

// openCypher 9, pp. 89–90. A pattern in WHERE filters the current
// Node pairs. Anonymous positions never become new result bindings.
#[test]
fn scalar_pattern_filters_people_and_counts_paths() -> Result<()> {
    use gds::collections::dataframe::lit;
    let graph = KnowledgeGraph::new(
        tbl_def!((id:["1","2","3"]),(name:["Andres","Tobias","Peter"]))?,
        tbl_def!(
            (id:["first","second","third"]),
            (source:["1","1","1"]),
            (target:["2","2","3"]),
            (kind:["KNOWS","KNOWS","KNOWS"]),
        )?,
    )?;
    let people = matching(node("person"), []);
    let pairs = people
        .clone()
        .and_pattern(node("tobias").with_property("name", lit("Tobias")), []);
    let knows = gql_pattern(
        node("tobias"),
        [incoming("", node("person")).with_type("KNOWS")],
    );
    let selected = pairs.where_patterns(|p| {
        gql_col("person", "name")
            .neq(lit("Tobias"))
            .and(p.exists(knows))
    });
    let target = node("").with_property("name", lit("Tobias"));
    let count = gql_pattern(node("person"), [undirected("", target).with_type("KNOWS")]);
    let query = gql_return!(selected.with_pattern_size(count,"n"); name=gql_col("person","name"), paths=gql_var("n"));
    let base = BaseFrame::match_pattern(&query, &graph.sources())?;
    let frame = base.dataframe();
    assert_eq!(frame.height(), 1);
    assert_eq!(frame.get_column("name")?.str()?.get(0), Some("Andres"));
    assert_eq!(frame.get_column("paths")?.u32()?.get(0), Some(2));
    assert!(base.path().collect()?.dataframe().equals(frame));

    let peter = node("").with_property("name", lit("Peter"));
    let knows_peter = gql_pattern(node("person"), [outgoing("", peter).with_type("KNOWS")]);
    let negated = people.where_patterns(|p| p.exists(knows_peter).not());
    let query = gql_return!(negated; person.name as name);
    let result = BaseFrame::match_pattern(&query, &graph.sources())?;
    let names = result.dataframe().get_column("name")?;
    assert_eq!(
        names.str()?.no_null_iter().collect::<Vec<_>>(),
        ["Tobias", "Peter"]
    );
    Ok(())
}

#[test]
fn pattern_comprehension_projects_movie_years() -> Result<()> {
    use gds::collections::dataframe::lit;
    use gds::collections::dataset::dsl::functions::graph::{gql_in, gql_labels};

    // openCypher 9, Table 15. The Link to another Person tests the local WHERE.
    let nodes = tbl_def!(
        (id: ["charlie", "martin", "apocalypse", "red", "wall"]),
        (label: ["Person", "Person", "Movie", "Movie", "Movie"]),
        (name: ["Charlie Sheen", "Martin Sheen", "Apocalypse Now", "Red Dawn", "Wall Street"]),
        (year: i64 => [0, 0, 1979, 1984, 1987]),
    )?;
    let links = tbl_def!(
        (id: ["1", "2", "3", "4", "5"]),
        (source: ["charlie", "charlie", "charlie", "charlie", "martin"]),
        (target: ["apocalypse", "martin", "red", "wall", "wall"]),
        (kind: ["ACTED_IN", "RELATED_TO", "ACTED_IN", "ACTED_IN", "ACTED_IN"]),
    )?;
    let graph = KnowledgeGraph::new(nodes, links)?;
    let people = matching(
        node("a")
            .with_label("Person")
            .with_property("name", lit("Charlie Sheen")),
        [],
    );
    let years = gql_pattern(node("a"), [outgoing("", node("b"))])
        .project(gql_col("b", "year"))
        .where_expr(gql_in(lit("Movie"), gql_labels("b")));
    let query = gql_return!(people; |p| years = p.collect(years));
    let base = BaseFrame::match_pattern(&query, &graph.sources())?;
    let frame = base.dataframe();
    assert_eq!(frame.height(), 1);
    let years = frame.get_column("years")?.list()?.get_as_series(0).unwrap();
    assert_eq!(
        years.i64()?.no_null_iter().collect::<Vec<_>>(),
        [1979, 1984, 1987]
    );
    assert!(base.path().collect()?.dataframe().equals(frame));
    Ok(())
}

#[test]
fn flowquery_calendar_fields_replay_with_an_explicit_zone() -> Result<()> {
    use gds::collections::dataframe::{lit, pl::TimeZone, GDSPlan};
    use gds::collections::dataset::dsl::functions::graph::{
        gql_date, gql_datetime, gql_field, gql_local_datetime, gql_local_time, gql_time,
        gql_timestamp,
    };
    use gds::gql_with;

    let zone = TimeZone::opt_try_new(Some("Asia/Tokyo"))?.unwrap();
    let s = gql_col("n", "instant");
    let nodes = tbl_def!(
        (id: ["a","b","c"]),
        (instant: ["2024-02-29T23:45:06.123Z","1970-01-01T00:59:59.999+01:00","2025-01-01"]),
    )?;
    let graph = KnowledgeGraph::new(nodes, graph()?.links().clone())?;
    let rows = matching(node("n"), []);
    let query = gql_with!(rows;
        d=gql_date(s.clone()), dt=gql_datetime(s.clone()), t=gql_time(s.clone()),
        local=gql_local_datetime(s.clone(),zone.clone()), lt=gql_local_time(s,zone)
    );
    let get = |alias: &str, field: &str| gql_field(gql_var(alias), field);
    let query = gql_return!(query;
        date=get("d","formatted"), datetime=get("dt","formatted"), time=get("t","formatted"),
        local=get("local","formatted"), lt=get("lt","formatted"),
        day=get("d","dayOfYear").cast(gds::dataframe::prelude::DataType::Int64),
        midnight=get("d","epochMillis"), epoch=get("dt","epochMillis"),
        seconds=get("dt","epochSeconds"), local_epoch=get("local","epochMillis"),
        now=gql_timestamp(), before=gql_field(gql_datetime(lit(-1i64)),"formatted")
    );
    let base = BaseFrame::match_pattern(&query, &graph.sources())?;
    let frame = base.dataframe();
    for (column, expected) in [
        ("date", "2024-02-29"),
        ("datetime", "2024-02-29T23:45:06.123Z"),
        ("time", "23:45:06.123Z"),
        ("local", "2024-03-01T08:45:06.123"),
        ("lt", "08:45:06.123"),
        ("before", "1969-12-31T23:59:59.999Z"),
    ] {
        assert_eq!(frame.get_column(column)?.str()?.get(0), Some(expected));
    }
    for (column, expected) in [
        ("day", 60),
        ("midnight", 1709164800000),
        ("epoch", 1709250306123),
        ("local_epoch", 1709250306123),
    ] {
        assert_eq!(frame.get_column(column)?.i64()?.get(0), Some(expected));
    }
    assert_eq!(frame.get_column("seconds")?.i64()?.get(1), Some(-1));
    assert_eq!(
        frame.get_column("datetime")?.str()?.get(2),
        Some("2025-01-01T00:00:00.000Z")
    );
    let now = frame.get_column("now")?;
    assert_eq!(now.i64()?.get(0), now.i64()?.get(2));
    assert!(GDSPlan::from_bytes(&base.path().plan().to_bytes()?)?
        .collect_frame()?
        .equals(frame));
    Ok(())
}

#[test]
fn calendar_expressions_preserve_nulls_and_validate_selected_rows() -> Result<()> {
    use gds::collections::dataframe::{lit, pl::NULL};
    use gds::collections::dataset::dsl::functions::graph::{gql_case, gql_datetime, gql_field};
    let nodes = tbl_def!((id:["a","b","c"]),(text:["bad","2024-01-02T00:01:02","2024-01-03"]))?;
    let graph = KnowledgeGraph::new(nodes, graph()?.links().clone())?;
    let rows = matching(node("n"), []);
    let dt = gql_datetime(gql_col("n", "text"));
    let query = gql_return!(rows.clone();
        time=gql_case(gql_col("n","id").neq(lit("a")),gql_field(dt.clone(),"formatted")).end(),
        absent=gql_datetime(lit(NULL))
    );
    let base = BaseFrame::match_pattern(&query, &graph.sources())?;
    assert_eq!(base.dataframe().get_column("time")?.null_count(), 1);
    assert_eq!(base.dataframe().get_column("absent")?.null_count(), 3);
    assert!(BaseFrame::match_pattern(&gql_return!(rows; dt=dt), &graph.sources()).is_err());
    Ok(())
}

#[test]
fn calendar_duration_keeps_months_days_and_subseconds_separate() -> Result<()> {
    use gds::collections::dataframe::{lit, GDSPlan};
    use gds::collections::dataset::dsl::functions::graph::{gql_duration, gql_field};
    use gds::gql_with;
    let rows = matching(node("a"), []);
    let nodes =
        tbl_def!((id:["a","b","c"]),(span:["P1Y2M3DT4H5M6.123S","P2W1DT0.000000003S","P0D"]))?;
    let sources = KnowledgeGraph::new(nodes, graph()?.links().clone())?.sources();
    let query = gql_with!(rows.clone(); d=gql_duration(gql_col("a","span")));
    let get = |field: &str| gql_field(gql_var("d"), field);
    let query = gql_return!(query; months=get("totalMonths"),days=get("totalDays"),
        seconds=get("totalSeconds"),ms=get("milliseconds"),ns=get("nanoseconds"),s=get("formatted"));
    let base = BaseFrame::match_pattern(&query, &sources)?;
    let frame = base.dataframe();
    for (column, expected) in [("months", 14), ("days", 3), ("seconds", 14706), ("ms", 123)] {
        assert_eq!(frame.get_column(column)?.i64()?.get(0), Some(expected));
    }
    assert_eq!(frame.get_column("days")?.i64()?.get(1), Some(15));
    assert_eq!(frame.get_column("ns")?.i64()?.get(1), Some(3));
    assert_eq!(frame.get_column("s")?.str()?.get(2), Some("PT0S"));
    assert!(GDSPlan::from_bytes(&base.path().plan().to_bytes()?)?
        .collect_frame()?
        .equals(frame));
    for bad in [
        "PT",
        "P1DT",
        "P9223372036854775807Y",
        "P1.2Y",
        "PT0.0123456789S",
    ] {
        let query = gql_return!(rows.clone(); bad=gql_duration(lit(bad)));
        assert!(BaseFrame::match_pattern(&query, &sources).is_err(), "{bad}");
    }
    Ok(())
}

#[test]
fn random_values_follow_row_positions_and_replay_the_seed() -> Result<()> {
    use gds::collections::dataframe::{lit, GDSPlan};
    use gds::collections::dataset::dsl::functions::graph::{gql_rand, gql_rand_seeded, gql_range};
    let rows = matching(node("a").with_identity(lit("a")), [])
        .unwind(gql_range(lit(0i64), lit(4095i64)), "idx");
    let query = gql_return!(rows.clone();
        x=gql_rand(), seeded=gql_rand_seeded(17), again=gql_rand_seeded(17),
        other=gql_rand_seeded(u64::MAX));
    let sources = graph()?.sources();
    let base = BaseFrame::match_pattern(&query, &sources)?;
    let frame = base.dataframe();
    assert_eq!(frame.height(), 4096);
    let values =
        |name| -> Result<Vec<f64>> { Ok(frame.get_column(name)?.f64()?.no_null_iter().collect()) };
    let draws = values("x")?;
    assert!(draws.iter().all(|v| (0.0..1.0).contains(v)));
    assert!(draws.windows(2).any(|w| w[0] != w[1]));
    assert_eq!(values("seeded")?, values("again")?);
    assert_ne!(values("seeded")?, values("other")?);
    assert!(GDSPlan::from_bytes(&base.path().plan().to_bytes()?)?
        .collect_frame()?
        .equals(frame));
    let empty = gql_return!(rows.where_expr(lit(false)); x=gql_rand());
    assert_eq!(
        BaseFrame::match_pattern(&empty, &sources)?
            .dataframe()
            .height(),
        0
    );
    Ok(())
}

#[test]
fn discover_native_expressions_by_category_and_distinguish_both_sums() -> Result<()> {
    use gds::collections::dataframe::{lit, GDSPlan};
    use gds::collections::dataset::dsl::functions::graph::{gql_field, gql_functions, gql_size};
    let rows = matching(node("a").with_identity(lit("a")), []);
    let query = gql_return!(rows.clone(); all=gql_size(gql_functions(None)),
        scalars=gql_size(gql_functions(Some("scalar"))),predicates=gql_size(gql_functions(Some("predicate"))),
        aggregates=gql_size(gql_functions(Some("aggregate"))),missing=gql_size(gql_functions(Some("async"))));
    let sources = graph()?.sources();
    let base = BaseFrame::match_pattern(&query, &sources)?;
    for (name, n) in [
        ("all", 51),
        ("scalars", 40),
        ("predicates", 5),
        ("aggregates", 6),
        ("missing", 0),
    ] {
        assert_eq!(base.dataframe().get_column(name)?.u32()?.get(0), Some(n));
    }
    let functions = rows
        .unwind(gql_functions(None), "f")
        .where_expr(gql_field(gql_var("f"), "name").eq(lit("sum")));
    let query = gql_return!(functions; builder=gql_field(gql_var("f"),"builder"));
    let base = BaseFrame::match_pattern(&query, &sources)?;
    let frame = base.dataframe();
    assert_eq!(
        frame
            .get_column("builder")?
            .str()?
            .no_null_iter()
            .collect::<Vec<_>>(),
        ["gql_sum", "Reducer::Sum"]
    );
    assert!(GDSPlan::from_bytes(&base.path().plan().to_bytes()?)?
        .collect_frame()?
        .equals(frame));
    Ok(())
}

mod grouped_projections {
    use super::*;
    use gds::collections::dataframe::{lit, GDSPlan};
    use gds::collections::dataset::{
        base_frame::compute::Runner,
        dsl::functions::graph::{gql_id, gql_size, gql_to_lower},
    };

    fn items() -> Result<KnowledgeGraph> {
        let nodes = tbl_def!(
            (id: ["a", "b", "c"]),
            (label: ["Item", "Item", "Item"]),
            (name: ["alpha", "beta", "gamma"]),
        )?;
        let links = tbl_def!(
            (id: ["ab1", "ab2", "bc"]),
            (source: ["a", "a", "b"]),
            (target: ["b", "b", "c"]),
            (kind: ["USES", "USES", "USES"]),
            (weight: i64 => [1, 2, 3]),
        )?;
        Ok(KnowledgeGraph::new(nodes, links)?)
    }

    fn uses() -> AstNode {
        matching(
            node("a").with_label("Item"),
            [outgoing("r", node("b")).with_type("USES")],
        )
    }

    fn run(query: AstNode) -> Result<Runner> {
        let statement = Statement::new(query, items()?.sources());
        let mut runner = Runner::new(statement, None).with_provenance();
        runner.run()?;
        let base = runner.base().unwrap();
        let plan = GDSPlan::from_bytes(&base.path().plan().to_bytes()?)?;
        assert!(plan.collect_frame()?.equals(base.dataframe()));
        Ok(runner)
    }

    #[test]
    fn count_links_per_item_keeps_column_order_and_drill_down() -> Result<()> {
        let query = gql_return!(uses(); name=gql_col("a","name"), n=gql_count(gql_id("r")));
        let explicit = uses().aggregate(
            [ExpressionItem::new(gql_col("a", "name"), "name")],
            [Reducer::Count.of(gql_id("r"), "n")],
        );
        assert_eq!(query, explicit);
        let grouped = run(query)?;
        let rows = grouped.results().unwrap();
        assert_eq!(
            rows.get_column("name")?
                .str()?
                .no_null_iter()
                .collect::<Vec<_>>(),
            ["alpha", "beta"]
        );
        assert_eq!(
            rows.get_column("n")?
                .u32()?
                .no_null_iter()
                .collect::<Vec<_>>(),
            [2, 1]
        );

        let query = gql_return!(uses();
            n=gql_count(gql_id("r")), name=gql_col("a","name"),
            total=Reducer::Sum.on(gql_col("r","weight")),
            targets=Reducer::CountDistinct.on(gql_col("b","name"))
        )
        .order_by([OrderItem::desc(gql_var("n"))]);
        let runner = run(query)?;
        let frame = runner.results().unwrap();
        assert_eq!(frame.column_names(), ["n", "name", "total", "targets"]);
        assert_eq!(frame.get_column("total")?.i64()?.get(0), Some(3));
        assert_eq!(frame.get_column("targets")?.u32()?.get(0), Some(1));
        let trace = runner.trace_row(0)?;
        let ids = trace["n"]
            .inputs
            .unwrap()
            .str()?
            .no_null_iter()
            .collect::<Vec<_>>();
        assert_eq!(ids, ["ab1", "ab2"]);
        assert_eq!(
            trace["total"]
                .inputs
                .unwrap()
                .i64()?
                .no_null_iter()
                .collect::<Vec<_>>(),
            [1, 2]
        );
        assert_eq!(runner.provenance()[0].rows().len(), 2);
        assert_eq!(runner.provenance()[1].rows().len(), 1);
        Ok(())
    }

    #[test]
    fn grouped_with_supplies_a_filtered_feature_and_closes_scope() -> Result<()> {
        let grouped = gql_with!(uses();
            name=gql_to_lower(gql_col("a","name")),
            n=gql_count_rows(), total=Reducer::Sum.on(gql_col("r","weight"))
        )
        .where_expr(gql_var("n").gt(lit(1u32)));
        let query = gql_return!(grouped.clone(); name=gql_var("name"),
            mean=gql_var("total").true_div(gql_var("n")));
        let runner = run(query)?;
        let frame = runner.results().unwrap();
        assert_eq!(frame.height(), 1);
        assert_eq!(frame.get_column("name")?.str()?.get(0), Some("alpha"));
        assert_eq!(frame.get_column("mean")?.f64()?.get(0), Some(1.5));
        assert!(run(gql_return!(grouped; stale=gql_col("a","name"))).is_err());
        Ok(())
    }

    #[test]
    fn missing_links_empty_inputs_and_ordinary_rows_have_distinct_counts() -> Result<()> {
        let walk = matching(node("a"), []).optional_path(
            "p",
            node("a"),
            [outgoing("r", node("b")).fixed()],
        );
        let runner = run(
            gql_return!(walk; name=gql_col("a","name"), rows=gql_count_rows(),
            links=gql_count(gql_id("r"))),
        )?;
        let frame = runner.results().unwrap();
        assert_eq!(
            frame
                .get_column("rows")?
                .u32()?
                .no_null_iter()
                .collect::<Vec<_>>(),
            [2, 1, 1]
        );
        assert_eq!(
            frame
                .get_column("links")?
                .u32()?
                .no_null_iter()
                .collect::<Vec<_>>(),
            [2, 1, 0]
        );
        let empty = uses().where_expr(lit(false));
        let global = run(gql_return!(empty.clone(); n=gql_count_rows()))?;
        assert_eq!(
            global.results().unwrap().get_column("n")?.u32()?.get(0),
            Some(0)
        );
        assert_eq!(
            run(gql_return!(empty; name=gql_col("a","name"), n=gql_count_rows()))?
                .results()
                .unwrap()
                .height(),
            0
        );
        assert_eq!(
            run(gql_return!(uses(); name=gql_col("a","name")))?
                .results()
                .unwrap()
                .height(),
            3
        );
        assert!(run(gql_return!(uses(); n=gql_count_rows(), n=gql_col("a","name"))).is_err());
        Ok(())
    }

    #[test]
    fn patterns_can_supply_a_grouping_key() -> Result<()> {
        let others = gql_pattern(node("a"), [outgoing("", node("end"))]).project(gql_id("end"));
        let query = gql_return!(uses(); |p| degree=gql_size(p.collect(others)), n=gql_count_rows());
        let runner = run(query)?;
        let frame = runner.results().unwrap();
        for column in ["degree", "n"] {
            assert_eq!(
                frame
                    .get_column(column)?
                    .u32()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                [2, 1]
            );
        }
        Ok(())
    }

    #[test]
    fn projected_with_keeps_occurrences_and_evidence_but_distinct_groups_them() -> Result<()> {
        let plain = gql_with!(uses(); name = gql_col("a","name"));
        let additive = run(gql_return!(plain; name=gql_var("name"), weight=gql_col("r","weight")))?;
        assert_eq!(additive.results().unwrap().height(), 3);

        // The input to str().to_uppercase() is a Polars Expr, with a graph-qualified name.
        let scoped = gql_with!(uses(); only name = gql_col("a","name").str().to_uppercase());
        let runner = run(gql_return!(scoped.clone(); name=gql_var("name")))?;
        assert_eq!(
            runner
                .results()
                .unwrap()
                .get_column("name")?
                .str()?
                .no_null_iter()
                .collect::<Vec<_>>(),
            ["ALPHA", "ALPHA", "BETA"]
        );
        assert_eq!(
            runner.trace_row(0)?["name"].bindings[0]
                .binding
                .id
                .as_deref(),
            Some("a")
        );
        assert_eq!(
            runner.provenance()[1].binding("r").unwrap().id.as_deref(),
            Some("ab2")
        );
        assert!(run(gql_return!(scoped.clone(); omitted=gql_id("r"))).is_err());
        assert!(run(gql_return!(scoped.clone(); a.name as omitted)).is_err());
        assert!(run(gql_return!(scoped.clone().where_expr(gql_col("r","weight").gt(lit(0i64))); name=gql_var("name"))).is_err());
        assert!(run(gql_return!(scoped; |p| invalid=p.exists(gql_pattern(node("a"),[outgoing("",node(""))])))).is_err());

        let groups = gql_with!(uses(); distinct name=gql_col("a","name"));
        let grouped = run(gql_return!(groups.clone(); name=gql_var("name")))?;
        assert_eq!(
            grouped
                .results()
                .unwrap()
                .get_column("name")?
                .str()?
                .no_null_iter()
                .collect::<Vec<_>>(),
            ["alpha", "beta"]
        );
        assert_eq!(grouped.provenance()[0].rows().len(), 2);
        assert!(run(gql_return!(groups; stale=gql_col("r","weight"))).is_err());
        Ok(())
    }

    #[test]
    fn projected_with_carries_selected_entities_and_paths_into_the_next_match() -> Result<()> {
        use gds::collections::dataset::dsl::functions::graph::gql_length;
        let kept = gql_with!(uses().named_path("p"); only [b,r], walk=gql_var("p"));
        let rows = kept
            .clone()
            .then_match(node("b"), [outgoing("s", node("c"))]);
        let query = gql_return!(rows; via=gql_id("b"), link=gql_id("r"), hops=gql_length("walk"), target=gql_id("c"));
        let runner = run(query)?;
        let frame = runner.results().unwrap();
        assert_eq!(
            frame
                .get_column("link")?
                .str()?
                .no_null_iter()
                .collect::<Vec<_>>(),
            ["ab1", "ab2"]
        );
        assert_eq!(
            frame
                .get_column("target")?
                .str()?
                .no_null_iter()
                .collect::<Vec<_>>(),
            ["c", "c"]
        );
        assert_eq!(frame.get_column("hops")?.i64()?.get(0), Some(1));
        assert_eq!(
            runner.trace_row(0)?["via"].bindings[0]
                .binding
                .id
                .as_deref(),
            Some("b")
        );
        let only_b = gql_with!(kept.clone(); only [b]);
        assert_eq!(
            run(gql_return!(only_b.clone(); b.name as name))?
                .results()
                .unwrap()
                .height(),
            3
        );
        for bad in [
            gql_return!(kept.clone(); old=gql_var("p")),
            gql_return!(kept.clone(); old=gql_id("a")),
            gql_return!(only_b.clone(); stale=gql_var("walk")),
            gql_return!(gql_with!(only_b; only [a]); old=gql_id("a")),
            gql_return!(gql_with!(uses(); only [b,b]); id=gql_id("b")),
            gql_return!(gql_with!(uses(); only []); bad=lit(0i64)),
            gql_return!(kept.then_match(node("a"),[]); id=gql_id("a")),
        ] {
            assert!(run(bad).is_err());
        }
        Ok(())
    }

    #[test]
    fn projected_with_releases_dropped_slots_before_optional_path() -> Result<()> {
        use gds::collections::dataset::dsl::functions::graph::gql_length;
        let before = gql_with!(uses(); stale=lit(99i64));
        let kept = gql_with!(before; only [b]);
        let walk = kept.optional_path("next", node("b"), [outgoing("s", node("c")).fixed()]);
        let query = gql_return!(walk; hops = gql_length("next"));
        let runner = run(query)?;
        assert_eq!(
            runner
                .results()
                .unwrap()
                .get_column("hops")?
                .i64()?
                .iter()
                .collect::<Vec<_>>(),
            [Some(1), Some(1), None]
        );
        Ok(())
    }

    #[test]
    fn projected_local_with_keeps_its_invocation_after_dropping_the_anchor() -> Result<()> {
        let branch = gql_with!(uses(); only value=gql_col("r","weight"));
        let rows = matching(node("a"), []).with_collect(branch, gql_var("value"), "weights");
        let runner = run(gql_return!(rows; weights=gql_var("weights")))?;
        let weights = runner.results().unwrap().get_column("weights")?;
        let lists = weights.list()?;
        for (i, want) in [vec![1, 2], vec![3], vec![]].into_iter().enumerate() {
            let values = lists.get_as_series(i).unwrap();
            assert_eq!(values.i64()?.no_null_iter().collect::<Vec<_>>(), want);
        }
        assert_eq!(runner.provenance()[0].subqueries[0].witnesses.len(), 2);
        Ok(())
    }

    #[test]
    fn ordered_with_reads_a_link_only_for_sorting() -> Result<()> {
        let scoped = gql_with!(uses(); only name=gql_col("a","name"));
        let key = OrderItem::desc(gql_col("r", "weight"));
        for sorted in [
            scoped.clone().order_by_cypher([key.clone()]),
            scoped.clone().order_by([key.clone()]),
        ] {
            let runner = run(gql_return!(sorted.clone().limit(2); name=gql_var("name")))?;
            assert!(runner.metadata().info.relationship_properties["USES"].contains("weight"));
            assert_eq!(runner.results().unwrap().column_names(), ["name"]);
            assert_eq!(
                runner
                    .results()
                    .unwrap()
                    .get_column("name")?
                    .str()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                ["beta", "alpha"]
            );
            assert_eq!(
                runner.provenance()[0].binding("r").unwrap().id.as_deref(),
                Some("bc")
            );
            assert_eq!(
                runner.provenance()[1].binding("r").unwrap().id.as_deref(),
                Some("ab2")
            );
            assert_eq!(runner.trace_row(1)?["name"].bindings.len(), 1);
            assert!(run(gql_return!(sorted; stale=gql_col("r","weight"))).is_err());
        }
        let grouped = gql_with!(uses(); name=gql_col("a","name"), n=gql_count_rows());
        assert!(run(gql_return!(grouped.order_by_cypher([key]); n=gql_var("n"))).is_err());
        Ok(())
    }

    #[test]
    fn ordered_with_pages_each_correlated_branch_before_collect() -> Result<()> {
        let branch = gql_with!(uses(); only link=gql_id("r"))
            .order_by_cypher([OrderItem::desc(gql_col("r", "weight"))])
            .limit(1);
        let rows = matching(node("a"), []).with_collect(branch, gql_var("link"), "links");
        let runner = run(gql_return!(rows; links=gql_var("links")))?;
        let column = runner.results().unwrap().get_column("links")?;
        let links = column.list()?;
        for (i, want) in [vec!["ab2"], vec!["bc"], vec![]].into_iter().enumerate() {
            let values = links.get_as_series(i).unwrap();
            assert_eq!(values.str()?.no_null_iter().collect::<Vec<_>>(), want);
        }
        assert_eq!(runner.provenance()[0].subqueries[0].witnesses.len(), 1);
        Ok(())
    }

    fn mean_weight() -> Projection {
        let weight = gql_col("r", "weight");
        Reducer::Sum.on(weight.clone()) / gql_count(weight)
    }

    #[test]
    fn combined_reducers_keep_fractional_values_column_order_and_link_evidence() -> Result<()> {
        let query = gql_return!(uses();
            mean=mean_weight(), name=gql_col("a","name"),
            span=Reducer::Max.on(gql_col("r","weight")) - Reducer::Min.on(gql_col("r","weight")),
            n=gql_count_rows()
        )
        .order_by_cypher([OrderItem::desc(gql_var("mean"))]);
        let runner = run(query)?;
        let frame = runner.results().unwrap();
        assert_eq!(frame.column_names(), ["mean", "name", "span", "n"]);
        assert_eq!(
            frame
                .get_column("name")?
                .str()?
                .no_null_iter()
                .collect::<Vec<_>>(),
            ["beta", "alpha"]
        );
        assert_eq!(
            frame
                .get_column("mean")?
                .f64()?
                .no_null_iter()
                .collect::<Vec<_>>(),
            [3.0, 1.5]
        );
        assert_eq!(
            frame
                .get_column("span")?
                .i64()?
                .no_null_iter()
                .collect::<Vec<_>>(),
            [0, 1]
        );
        let trace = runner.trace_row(1)?;
        assert_eq!(
            trace["mean"]
                .bindings
                .iter()
                .map(|b| b.binding.id.as_deref().unwrap())
                .collect::<Vec<_>>(),
            ["ab1", "ab2"]
        );
        assert_eq!(trace["n"].inputs.unwrap().len(), 2);
        for key in ["mean#1:Sum", "mean#2:Count"] {
            assert_eq!(
                runner.provenance()[1].inputs[key]
                    .i64()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                [1, 2]
            );
        }
        Ok(())
    }

    #[test]
    fn combined_with_filters_then_regroups_and_keeps_operands_private() -> Result<()> {
        let grouped = gql_with!(uses(); name=gql_col("a","name"), mean=mean_weight());
        let top = grouped.clone().where_expr(gql_var("mean").gt(lit(2.0f64)));
        let runner = run(gql_return!(top; name=gql_var("name")))?;
        assert_eq!(
            runner.results().unwrap().get_column("name")?.str()?.get(0),
            Some("beta")
        );
        let runner = run(
            gql_return!(grouped.clone(); grand=Reducer::Sum.on(gql_var("mean"))/gql_count_rows()),
        )?;
        assert_eq!(
            runner.results().unwrap().get_column("grand")?.f64()?.get(0),
            Some(2.25)
        );
        assert_eq!(runner.provenance()[0].groups.len(), 2);
        assert_eq!(runner.provenance()[0].rows().len(), 3);
        for invalid in [
            gql_return!(grouped.clone(); hidden=gql_var("mean#1:Sum")),
            gql_return!(grouped.order_by([OrderItem::desc(gql_var("mean#2:Count"))]); mean=gql_var("mean")),
            gql_return!(uses(); mean=mean_weight())
                .order_by([OrderItem::desc(gql_col("r", "weight"))]),
            gql_return!(uses(); duplicate=mean_weight(), duplicate=mean_weight()),
            gql_return!(uses(); bad=Reducer::Max.on(gql_col("r","weight").sum()) + gql_count_rows()),
            gql_return!(uses(); bad=mean_weight() + gql_col("r","weight")),
            gql_return!(uses(); mean=mean_weight() + gql_var("mean#1:Sum")),
        ] {
            assert!(run(invalid).is_err());
        }
        Ok(())
    }

    #[test]
    fn combined_reducers_handle_absent_groups_and_correlated_empty_branches() -> Result<()> {
        let empty = uses().where_expr(lit(false));
        let global = run(gql_return!(empty.clone(); mean=mean_weight()))?;
        assert_eq!(
            global.results().unwrap().get_column("mean")?.f64()?.get(0),
            None
        );
        assert_eq!(global.provenance()[0].rows().len(), 0);
        let keyed = run(gql_return!(empty; name=gql_col("a","name"),mean=mean_weight()))?;
        assert_eq!(keyed.results().unwrap().height(), 0);
        let branch = gql_with!(uses(); mean=mean_weight());
        let rows = matching(node("a"), []).with_collect(branch, gql_var("mean"), "means");
        let runner = run(gql_return!(rows; means=gql_var("means")))?;
        let column = runner.results().unwrap().get_column("means")?;
        for (i, expected) in [Some(1.5), Some(3.0), None].into_iter().enumerate() {
            let values = column.list()?.get_as_series(i).unwrap();
            assert_eq!(values.len(), 1);
            assert_eq!(values.f64()?.get(0), expected);
        }
        Ok(())
    }
}

mod path_unwind {
    use super::*;
    use gds::collections::{
        dataframe::{lit, GDSPlan},
        dataset::{
            base_frame::compute::Runner,
            dsl::functions::graph::{
                gql_element_id, gql_field, gql_id, gql_join, gql_labels, gql_nodes, gql_properties,
                gql_relationships, gql_split, gql_type, matching_range,
            },
        },
    };

    fn items() -> Result<KnowledgeGraph> {
        let nodes = tbl_def!(
            (id:["a","b","c"]),
            (label:["Item","Item","Item"]),
            (name:["alpha","beta","gamma"]),
        )?;
        let links = tbl_def!(
            (id:["3","4"]),
            (source:["a","a"]),
            (target:["b","b"]),
            (kind:["USES","USES"]),
            (weight:i64 => [2,4]),
        )?;
        Ok(KnowledgeGraph::new(nodes, links)?)
    }

    fn walk() -> AstNode {
        matching(
            node("a").with_identity(lit("a")),
            [
                outgoing("r", node("b")).with_type("USES"),
                incoming("s", node("a")).with_type("USES"),
            ],
        )
        .named_path("p")
    }

    fn run(query: AstNode) -> Result<Runner> {
        run_with(query, items()?.sources())
    }

    fn run_with(query: AstNode, sources: GraphSources) -> Result<Runner> {
        let local = BaseFrame::match_pattern(&query, &sources)?;
        let mut runner = Runner::new(Statement::new(query, sources), None).with_provenance();
        runner.run()?;
        let base = runner.base().unwrap();
        assert!(local.dataframe().equals(base.dataframe()));
        let plan = GDSPlan::from_bytes(&base.path().plan().to_bytes()?)?;
        assert!(plan.collect_frame()?.equals(base.dataframe()));
        Ok(runner)
    }

    #[test]
    fn repeated_visits_keep_node_operations_and_their_position() -> Result<()> {
        let rows = walk().unwind_indexed(gql_nodes("p"), "n", "i");
        let rows = gql_with!(rows;only visit=gql_var("n"),pos=gql_var("i"));
        let runner = run(gql_return!(rows;
            id=gql_id("visit"),eid=gql_element_id("visit"),
            label=gql_join(gql_labels("visit"),lit(",")),
            name=gql_col("visit","name"),prop=gql_field(gql_properties("visit"),"name"),
            keys=gql_join(gql_keys("visit"),lit(",")),pos=gql_var("pos")
        ))?;
        let frame = runner.results().unwrap();
        assert_eq!(frame.height(), 6);
        for (key, expected) in [
            ("id", ["a", "b", "a", "a", "b", "a"]),
            ("name", ["alpha", "beta", "alpha", "alpha", "beta", "alpha"]),
            ("label", ["Item"; 6]),
            ("keys", ["name"; 6]),
        ] {
            assert_eq!(
                frame
                    .get_column(key)?
                    .str()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                expected
            );
        }
        assert!(frame.column("id")?.equals(&frame.column("eid")?));
        assert!(frame.column("name")?.equals(&frame.column("prop")?));
        for i in 0..6 {
            let occurrence = &runner.provenance()[i].occurrences[0];
            assert_eq!(occurrence.alias, "n");
            assert_eq!(occurrence.index, (i % 3) as u32);
            assert_eq!(
                frame.get_column("pos")?.u32()?.get(i),
                Some(occurrence.index)
            );
            assert_eq!(
                occurrence
                    .value
                    .struct_()?
                    .field_by_name("id")?
                    .str()?
                    .get(0),
                frame.get_column("id")?.str()?.get(i)
            );
            for key in ["id", "name", "label", "prop", "keys"] {
                assert_eq!(runner.trace_row(i)?[key].bindings.len(), 4, "{key}");
            }
        }
        Ok(())
    }

    #[test]
    fn parallel_links_keep_properties_type_and_direction_across_aliases() -> Result<()> {
        let rows = gql_with!(walk();only route=gql_var("p"));
        let rows = gql_with!(rows;only links=gql_relationships("route"));
        let rows = rows
            .unwind(gql_var("links"), "e")
            .where_expr(gql_type("e").eq(lit("USES")));
        let query = gql_return!(rows;
            id=gql_id("e"),kind=gql_type("e"),weight=gql_col("e","weight"),
            nested=gql_field(gql_properties("e"),"weight"),
            keys=gql_join(gql_keys("e"),lit(",")),
            start=gql_field(gql_field(gql_var("e"),"startNode"),"id"),
            source=gql_col("e","source")
        );
        let runner = run(query)?;
        let frame = runner.results().unwrap();
        for (key, expected) in [
            ("id", ["3", "4", "4", "3"]),
            ("kind", ["USES"; 4]),
            ("keys", ["weight"; 4]),
            ("start", ["a", "b", "a", "b"]),
            ("source", ["a"; 4]),
        ] {
            assert_eq!(
                frame
                    .get_column(key)?
                    .str()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                expected
            );
        }
        assert_eq!(
            frame
                .get_column("weight")?
                .i64()?
                .no_null_iter()
                .collect::<Vec<_>>(),
            [2, 4, 4, 2]
        );
        assert!(frame.column("weight")?.equals(&frame.column("nested")?));
        for i in 0..4 {
            let row = &runner.provenance()[i];
            let index = row.occurrences[0].index as usize;
            assert_eq!(index, i % 2);
            assert_eq!(
                row.links[index].id.as_deref(),
                frame.get_column("id")?.str()?.get(i)
            );
            assert_eq!(runner.trace_row(i)?["weight"].bindings.len(), 4);
        }
        Ok(())
    }

    #[test]
    fn range_and_optional_walks_emit_only_actual_link_occurrences() -> Result<()> {
        let step = || outgoing("rs", node("b")).with_type("USES");
        let bounded = matching_range("p", node("a"), step(), 0..=1);
        let open = matching_range("p", node("a"), step(), 1..);
        let optional = matching(node("a"), []).optional_path("p", node("a"), [step().hops(1..=1)]);
        for rows in [bounded, open, optional] {
            for items in [gql_var("rs"), gql_relationships("p")] {
                let query = gql_return!(rows.clone().unwind(items,"e");
                    id=gql_id("e"),weight=gql_col("e","weight"),kind=gql_type("e")
                );
                let runner = run(query)?;
                let frame = runner.results().unwrap();
                assert_eq!(
                    frame
                        .get_column("id")?
                        .str()?
                        .no_null_iter()
                        .collect::<Vec<_>>(),
                    ["3", "4"]
                );
                assert_eq!(
                    frame
                        .get_column("weight")?
                        .i64()?
                        .no_null_iter()
                        .collect::<Vec<_>>(),
                    [2, 4]
                );
                assert_eq!(
                    frame
                        .get_column("kind")?
                        .str()?
                        .no_null_iter()
                        .collect::<Vec<_>>(),
                    ["USES"; 2]
                );
            }
        }
        Ok(())
    }

    #[test]
    fn wrong_kind_and_replaced_variables_cannot_borrow_graph_identity() -> Result<()> {
        let nodes = walk().unwind(gql_nodes("p"), "n");
        let links = walk().unwind(gql_relationships("p"), "e");
        let changed = gql_with!(nodes.clone();n=gql_var("p"));
        let replaced = nodes.clone().unwind(gql_split(lit("x,y"), lit(",")), "n");
        let plain = gql_with!(walk();only p=gql_properties("a"));
        let records =
            gds::collections::dataset::dsl::functions::graph::gql_map(gql_nodes("p"), |n| {
                gds::collections::dataframe::record(vec![gql_field(n, "id").alias("id")])
            });
        let lookalike = walk().unwind(records, "n");
        for query in [
            gql_return!(nodes;wrong=gql_type("n")),
            gql_return!(links;wrong=gql_labels("e")),
            gql_return!(changed;wrong=gql_id("n")),
            gql_return!(replaced;wrong=gql_id("n")),
            gql_return!(plain;wrong=gql_id("p")),
            gql_return!(lookalike;wrong=gql_id("n")),
        ] {
            assert!(BaseFrame::match_pattern(&query, &items()?.sources()).is_err());
        }
        Ok(())
    }

    #[test]
    fn local_unwind_reads_the_outer_path_and_preserves_visit_order() -> Result<()> {
        let local = AstNode::OuterRow.unwind(gql_nodes("p"), "step");
        let rows = walk().with_collect(local, gql_id("step"), "visits");
        let runner = run(gql_return!(rows; visits=gql_join(gql_var("visits"),lit("/"))))?;
        assert_eq!(
            runner
                .results()
                .unwrap()
                .get_column("visits")?
                .str()?
                .no_null_iter()
                .collect::<Vec<_>>(),
            ["a/b/a"; 2]
        );
        Ok(())
    }

    mod selection {
        use super::*;
        use gds::collections::{
            dataframe::{pl::NULL, record},
            dataset::dsl::functions::graph::{
                cypher, gql_at, gql_filter, gql_head, gql_last, gql_length, gql_map, gql_slice,
                gql_tail,
            },
        };

        #[test]
        fn positions_read_nodes_and_parallel_links_without_expanding_the_walk() -> Result<()> {
            let rows = gql_with!(walk(); only visits=gql_nodes("p"), steps=gql_relationships("p"));
            let rows = gql_with!(rows; only
                start=gql_head(gql_var("visits")),middle=gql_at(gql_var("visits"),lit(1i64)),
                end=cypher::last(gql_var("visits")),
                first=cypher::head(gql_var("steps")),last=gql_last(gql_var("steps"))
            );
            let runner = run(gql_return!(rows;
                start=gql_id("start"), end=gql_element_id("end"),
                middle=gql_col("middle","name"),labels=gql_join(gql_labels("middle"),lit(",")),
                first=gql_id("first"),last=gql_id("last"),kind=gql_type("first"),
                weight=gql_field(gql_properties("last"),"weight"),
                keys=gql_join(gql_keys("first"),lit(","))
            ))?;
            let frame = runner.results().unwrap();
            assert_eq!(frame.height(), 2);
            for (key, expected) in [
                ("start", ["a"; 2]),
                ("end", ["a"; 2]),
                ("middle", ["beta"; 2]),
                ("labels", ["Item"; 2]),
                ("first", ["3", "4"]),
                ("last", ["4", "3"]),
                ("kind", ["USES"; 2]),
                ("keys", ["weight"; 2]),
            ] {
                assert_eq!(
                    frame
                        .get_column(key)?
                        .str()?
                        .no_null_iter()
                        .collect::<Vec<_>>(),
                    expected,
                    "{key}"
                );
            }
            assert_eq!(
                frame
                    .get_column("weight")?
                    .i64()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                [4, 2]
            );
            for i in 0..2 {
                assert!(runner.provenance()[i].occurrences.is_empty());
                let trace = runner.trace_row(i)?;
                assert_eq!(trace["middle"].bindings.len(), 4);
                assert_eq!(trace["weight"].bindings.len(), 4);
            }
            Ok(())
        }

        #[test]
        fn flow_lookup_keeps_text_selected_nodes_and_links() -> Result<()> {
            let rows = gql_with!(walk(); only
                via=gql_at(gql_nodes("p"),lit("1")),
                link=gql_at(gql_relationships("p"),lit("0")),
                absent=gql_at(gql_relationships("p"),lit("01"))
            );
            let runner = run(gql_return!(rows;
                via=gql_id("via"),link=gql_id("link"),kind=gql_type("link"),
                absent=gql_id("absent")
            ))?;
            let frame = runner.results().unwrap();
            for (name, want) in [
                ("via", ["b"; 2]),
                ("link", ["3", "4"]),
                ("kind", ["USES"; 2]),
            ] {
                assert_eq!(
                    frame
                        .get_column(name)?
                        .str()?
                        .no_null_iter()
                        .collect::<Vec<_>>(),
                    want
                );
            }
            assert_eq!(frame.get_column("absent")?.null_count(), 2);
            Ok(())
        }

        #[test]
        fn negative_and_missing_indices_keep_the_dialect_and_null_entity_rules() -> Result<()> {
            let rows = gql_with!(walk(); only
                flow=gql_at(gql_relationships("p"),lit(-1i64)),
                back=cypher::at(gql_relationships("p"),lit(-1i64)),
                before=cypher::at(gql_nodes("p"),lit(-4i64)),
                after=gql_at(gql_nodes("p"),lit(3i64)),
                missing=gql_at(gql_relationships("p"),lit(NULL)),
                fraction=gql_at(gql_nodes("p"),lit(0.5f64))
            );
            let runner = run(gql_return!(rows;
                back=gql_id("back"),flow=gql_id("flow"),kind=gql_type("flow"),
                before=gql_labels("before"),name=gql_col("after","name"),after=gql_keys("after"),
                props=gql_properties("missing"),fraction=gql_id("fraction")
            ))?;
            let frame = runner.results().unwrap();
            assert_eq!(
                frame
                    .get_column("back")?
                    .str()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                ["4", "3"]
            );
            for key in [
                "flow", "kind", "before", "name", "after", "props", "fraction",
            ] {
                assert_eq!(frame.get_column(key)?.null_count(), 2, "{key}");
            }
            Ok(())
        }

        #[test]
        fn empty_and_optional_lists_keep_rows_and_dynamic_endpoint_identity() -> Result<()> {
            let step = || outgoing("rs", node("b")).with_type("USES");
            let bounded = matching_range("p", node("a"), step(), 0..=1);
            let rows = gql_with!(bounded; only
                start=gql_head(gql_nodes("p")),
                end=gql_at(gql_nodes("p"),gql_length("p")),
                edge=gql_last(gql_var("rs"))
            );
            let runner = run(gql_return!(rows;
                start=gql_id("start"),end=gql_id("end"),edge=gql_id("edge"),
                kind=gql_type("edge"),weight=gql_col("edge","weight"),keys=gql_keys("edge")
            ))?;
            let frame = runner.results().unwrap();
            assert_eq!(frame.height(), 5);
            for key in ["edge", "kind", "weight", "keys"] {
                assert_eq!(frame.get_column(key)?.null_count(), 3, "{key}");
            }
            for i in 0..5 {
                let start = frame.get_column("start")?;
                let expected = if frame.get_column("edge")?.str()?.get(i).is_some() {
                    Some("b")
                } else {
                    start.str()?.get(i)
                };
                assert_eq!(frame.get_column("end")?.str()?.get(i), expected);
            }
            let optional =
                matching(node("a"), []).optional_path("p", node("a"), [step().hops(1..=1)]);
            let rows = gql_with!(optional;only node=gql_head(gql_nodes("p")),edge=gql_head(gql_relationships("p")));
            let runner = run(
                gql_return!(rows; name=gql_col("node","name"),kind=gql_type("edge"),props=gql_properties("node")),
            )?;
            let frame = runner.results().unwrap();
            assert_eq!(frame.height(), 4);
            for key in ["name", "kind", "props"] {
                assert_eq!(frame.get_column(key)?.null_count(), 2, "{key}");
            }
            Ok(())
        }

        #[test]
        fn flow_slice_keeps_node_and_link_identity_with_mixed_bounds() -> Result<()> {
            use gds::collections::dataset::dsl::functions::graph::gql_slice_expr;
            let rows = gql_with!(walk(); only
                visits=gql_slice_expr(gql_nodes("p"),Some(lit("1")),Some(lit(2.5f64))),
                edges=gql_slice_expr(gql_relationships("p"),Some(lit(-1.5f64)),Some(lit("2")))
            );
            let rows = gql_with!(rows; only via=gql_head(gql_var("visits")),edge=gql_head(gql_var("edges")));
            let runner = run(
                gql_return!(rows; via=gql_col("via","name"),edge=gql_id("edge"),kind=gql_type("edge")),
            )?;
            let frame = runner.results().unwrap();
            for (name, expected) in [
                ("via", ["beta"; 2]),
                ("edge", ["4", "3"]),
                ("kind", ["USES"; 2]),
            ] {
                assert_eq!(
                    frame
                        .get_column(name)?
                        .str()?
                        .no_null_iter()
                        .collect::<Vec<_>>(),
                    expected
                );
            }
            Ok(())
        }

        #[test]
        fn list_selections_retain_identity_through_filter_slice_and_reverse() -> Result<()> {
            let visits = gql_nodes("p");
            let steps = gql_relationships("p");
            let heavy = gql_filter(steps.clone(), |e| gql_field(e, "weight").gt(lit(2i64)));
            let rows = gql_with!(walk();only
                next=gql_head(gql_tail(visits.clone())),
                middle=gql_last(gql_slice(visits,Some(0),Some(2))),
                backward=gql_head(cypher::reverse(steps.clone())),
                suffix=gql_head(cypher::slice(steps,Some(lit(-1i64)),None)),
                heavy=gql_head(heavy)
            );
            let rows = rows.where_expr(gql_type("heavy").eq(lit("USES")));
            let runner = run(gql_return!(rows;
                next=gql_id("next"),middle=gql_id("middle"),heavy=gql_id("heavy"),
                backward=gql_id("backward"),suffix=gql_id("suffix")
            ))?;
            let frame = runner.results().unwrap();
            for (key, expected) in [
                ("next", ["b"; 2]),
                ("middle", ["b"; 2]),
                ("heavy", ["4"; 2]),
                ("backward", ["4", "3"]),
                ("suffix", ["4", "3"]),
            ] {
                assert_eq!(
                    frame
                        .get_column(key)?
                        .str()?
                        .no_null_iter()
                        .collect::<Vec<_>>(),
                    expected,
                    "{key}"
                );
            }
            Ok(())
        }

        #[test]
        fn order_by_reads_the_selected_return_alias_and_rejects_impostors() -> Result<()> {
            let query = gql_return!(walk(); edge=gql_head(gql_relationships("p")))
                .order_by_cypher([OrderItem::desc(gql_col("edge", "weight"))]);
            let runner = run(query)?;
            let edges = runner.results().unwrap().get_column("edge")?;
            assert_eq!(
                edges
                    .struct_()?
                    .field_by_name("id")?
                    .str()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                ["4", "3"]
            );
            let mapped = gql_map(gql_nodes("p"), |n| {
                record(vec![gql_field(n, "id").alias("id")])
            });
            let fake = gql_with!(walk(); only n=gql_head(mapped));
            let wrong = gql_with!(walk();only n=gql_last(gql_nodes("p")));
            let rebound = gql_with!(wrong.clone();n=gql_properties("n"));
            for query in [
                gql_return!(fake; bad=gql_id("n")),
                gql_return!(wrong; bad=gql_type("n")),
                gql_return!(rebound; bad=gql_id("n")),
            ] {
                assert!(BaseFrame::match_pattern(&query, &items()?.sources()).is_err());
            }
            Ok(())
        }
    }

    mod choices {
        use super::*;
        use gds::collections::{
            dataframe::{coalesce, pl::NULL, record},
            dataset::dsl::functions::graph::{gql_at, gql_case, gql_head, gql_last},
        };

        fn candidates() -> AstNode {
            gql_with!(walk(); only
                x=gql_head(gql_relationships("p")), y=gql_last(gql_relationships("p")),
                start=gql_head(gql_nodes("p")), middle=gql_at(gql_nodes("p"),lit(1i64)),
                absent=gql_at(gql_relationships("p"),lit(8i64))
            )
        }

        #[test]
        fn equal_links_retain_distinct_decisions_after_order_by() -> Result<()> {
            let heavy = gql_col("x", "weight").gt(lit(2i64));
            let rows = gql_with!(candidates(); only
                e=gql_case(heavy.clone(), gql_var("x")).otherwise(gql_var("y")),
                n=gql_case(heavy, gql_var("start")).otherwise(gql_var("middle"))
            );
            let rows = rows.where_expr(gql_type("e").eq(lit("USES")));
            let direct = run(gql_return!(rows.clone(); e.weight as weight, n.name as name))?;
            for i in 0..2 {
                let trace = direct.trace_row(i)?;
                assert_eq!(trace["weight"].case_path, [Some(i == 1)]);
                assert_eq!(trace["name"].case_path, [Some(i == 1)]);
            }
            let runner = run(gql_return!(rows;
                id=gql_id("e"), kind=gql_type("e"), weight=gql_col("e","weight"),
                keys=gql_keys("e"), name=gql_col("n","name"), labels=gql_labels("n"),
                props=gql_properties("n"), chosen=gql_var("e")
            )
            .order_by_cypher([OrderItem::asc(gql_var("name"))]))?;
            let frame = runner.results().unwrap();
            assert_eq!(frame.height(), 2);
            for (i, expected) in ["alpha", "beta"].into_iter().enumerate() {
                assert_eq!(frame.get_column("name")?.str()?.get(i), Some(expected));
                assert_eq!(frame.get_column("id")?.str()?.get(i), Some("4"));
                assert_eq!(frame.get_column("kind")?.str()?.get(i), Some("USES"));
                assert_eq!(frame.get_column("weight")?.i64()?.get(i), Some(4));
                let trace = runner.trace_row(i)?;
                for key in [
                    "id", "kind", "weight", "keys", "name", "labels", "props", "chosen",
                ] {
                    assert_eq!(trace[key].case_path, [Some(i == 0)], "{key}");
                    assert_eq!(trace[key].bindings.len(), 4);
                }
                assert!(runner.provenance()[i].occurrences.is_empty());
            }
            Ok(())
        }

        #[test]
        fn nullable_choices_trace_only_reached_candidates() -> Result<()> {
            let rows = gql_with!(candidates();
                maybe=gql_case(gql_col("x","weight").gt(lit(2i64)),gql_var("x")).end(),
                missing=coalesce(&[gql_var("absent"),lit(NULL)])
            );
            let rows = gql_with!(rows;only
                e=coalesce(&[gql_var("maybe"),gql_var("y"),gql_var("absent")]),
                n=coalesce(&[lit(NULL),gql_var("middle")]),
                missing=gql_var("missing"), maybe=gql_var("maybe")
            );
            let runner = run(gql_return!(rows; id=gql_id("e"), first=gql_id("maybe"),
                via=gql_col("n","name"), missing=gql_type("missing")
            ))?;
            let frame = runner.results().unwrap();
            assert_eq!(frame.get_column("missing")?.null_count(), 2);
            for i in 0..2 {
                assert_eq!(frame.get_column("id")?.str()?.get(i), Some("4"));
                assert_eq!(frame.get_column("via")?.str()?.get(i), Some("beta"));
                assert_eq!(
                    frame.get_column("first")?.str()?.get(i),
                    (i == 1).then_some("4")
                );
                let trace = runner.trace_row(i)?;
                let expected = if i == 0 {
                    vec![Some(false), Some(false), Some(true)]
                } else {
                    vec![Some(true), Some(true)]
                };
                assert_eq!(trace["id"].case_path, expected);
                assert_eq!(trace["first"].case_path, [Some(i == 1)]);
                assert_eq!(trace["via"].case_path, [Some(false), Some(true)]);
                assert_eq!(trace["missing"].case_path, [Some(false), Some(false)]);
            }
            Ok(())
        }

        #[test]
        fn coalesce_skips_the_unreached_link_in_cell_writes() -> Result<()> {
            let first = gql_col("r", "weight");
            let maybe = gql_case(first.clone().gt(lit(2i64)), first).end();
            let runner = run(gql_return!(walk();
                weight=coalesce(&[maybe, gql_col("s", "weight")])
            ))?;
            for i in 0..2 {
                let trace = runner.trace_row(i)?;
                assert_eq!(trace["weight"].bindings.len(), 2);
                let selected = runner.trace_cell_writes(i, "weight")?;
                let aliases = selected
                    .iter()
                    .map(|cell| cell.input.reference.alias.as_str())
                    .collect::<Vec<_>>();
                if i == 0 {
                    assert_eq!(aliases, ["r", "s"]);
                } else {
                    assert_eq!(aliases, ["r"]);
                }
            }
            Ok(())
        }

        #[test]
        fn mixed_and_untrusted_choices_cannot_supply_entity_identity() -> Result<()> {
            let fake = record(vec![
                lit("a").alias("id"),
                lit("Item").alias("label"),
                lit("alpha").alias("name"),
            ]);
            for other in [gql_var("x"), fake, lit("a"), gql_properties("middle")] {
                for choice in [
                    gql_case(lit(true), gql_var("start")).otherwise(other.clone()),
                    coalesce(&[gql_var("start"), other]),
                ] {
                    let rows = gql_with!(candidates();only n=choice);
                    let query = gql_return!(rows;bad=gql_id("n"));
                    assert!(BaseFrame::match_pattern(&query, &items()?.sources()).is_err());
                }
            }
            Ok(())
        }

        #[test]
        fn null_when_and_missing_candidate_remain_distinct_in_a_nested_choice() -> Result<()> {
            let unknown = gql_col("absent", "weight").gt(lit(2i64));
            let maybe = gql_case(unknown, gql_var("x")).end();
            let rows = gql_with!(candidates(); only
                selected=coalesce(&[maybe, gql_var("y")])
            );
            let runner = run(gql_return!(rows; id=gql_id("selected")))?;
            for (i, id) in ["4", "3"].into_iter().enumerate() {
                assert_eq!(
                    runner.results().unwrap().get_column("id")?.str()?.get(i),
                    Some(id)
                );
                assert_eq!(
                    runner.trace_row(i)?["id"].case_path,
                    [None, Some(false), Some(true)]
                );
            }
            Ok(())
        }
    }

    mod endpoints {
        use super::*;
        use gds::collections::dataset::dsl::functions::graph::{
            cypher, gql_case, gql_end_node, gql_head, gql_last, gql_start_node,
        };

        #[test]
        fn stored_endpoints_and_the_return_hop_have_opposite_orders() -> Result<()> {
            let rows = gql_with!(walk();
                first=gql_head(gql_relationships("p")), last=gql_last(gql_relationships("p"))
            );
            let rows = gql_with!(rows;
                e=gql_case(gql_col("first","weight").gt(lit(2i64)),gql_var("first")).otherwise(gql_var("last")),
                fixed_start=cypher::start_node("s"),fixed_end=cypher::end_node("s")
            );
            let rows = gql_with!(rows; only
                src=gql_start_node("e"), dst=gql_end_node("e"),
                first=gql_id("fixed_start"), last=gql_id("fixed_end"),
                left=gql_field(gql_field(gql_var("last"),"startNode"),"name"),
                right=gql_field(gql_field(gql_var("last"),"endNode"),"name")
            );
            let runner = run(gql_return!(rows;
                source=gql_col("src","name"),target=gql_col("dst","name"),
                label=gql_join(gql_labels("src"),lit(",")), key=gql_join(gql_keys("dst"),lit(",")),
                first=gql_var("first"),last=gql_var("last"),left=gql_var("left"),right=gql_var("right")
            ))?;
            let frame = runner.results().unwrap();
            for (key, expected) in [
                ("source", "alpha"),
                ("target", "beta"),
                ("label", "Item"),
                ("key", "name"),
                ("first", "a"),
                ("last", "b"),
                ("left", "beta"),
                ("right", "alpha"),
            ] {
                assert_eq!(
                    frame
                        .get_column(key)?
                        .str()?
                        .no_null_iter()
                        .collect::<Vec<_>>(),
                    [expected; 2],
                    "{key}"
                );
            }
            for i in 0..2 {
                let trace = runner.trace_row(i)?;
                for field in ["source", "target"] {
                    assert_eq!(trace[field].case_path, [Some(i == 1)]);
                    assert_eq!(trace[field].bindings.len(), 4);
                }
                assert_eq!(trace["first"].bindings[0].value.str()?.get(0), Some("a"));
                assert_eq!(trace["last"].bindings[0].value.str()?.get(0), Some("b"));
            }
            Ok(())
        }

        #[test]
        fn undirected_links_use_stored_namespaces_even_when_node_ids_match() -> Result<()> {
            use gds::collections::dataset::dsl::functions::graph::{
                gql_end_node_expr, gql_property_expr, gql_start_node_expr,
            };
            let nodes = tbl_def!((id:["x","x"]),(_graph:["one","two"]),(name:["alpha","beta"]))?;
            let links = tbl_def!((id:["cross","loop"]),(source:["x","x"]),(target:["x","x"]),
                (_leftGraph:["one","two"]),(_rightGraph:["two","two"]))?;
            let sources = GraphSources::new(
                NodeSource::from_lazy(nodes.lazy())?,
                LinkSource::from_lazy(links.lazy())?,
            );
            let rows = matching(node("a"), [undirected("r", node("b"))]).named_path("p");
            let rows = rows.unwind(gql_relationships("p"), "e");
            let rows = gql_with!(rows; only
                fixed=gql_start_node("r"),other=gql_end_node("r"),
                src=gql_start_node("e"),dst=gql_end_node("e"),
                edge=gql_head(gql_relationships("p"))
            );
            let query = gql_return!(rows;
                fixed=gql_col("fixed","name"),other=gql_col("other","name"),
                src=gql_col("src","name"),dst=gql_col("dst","name"),
                source=gql_property_expr(gql_start_node_expr(gql_var("edge")),"name"),
                target=gql_property_expr(gql_end_node_expr(gql_var("edge")),"name")
            );
            let mut runner = Runner::new(Statement::new(query, sources), None).with_provenance();
            runner.run()?;
            let base = runner.base().unwrap();
            for key in ["fixed", "src", "source", "other", "dst", "target"] {
                let mut names = base
                    .dataframe()
                    .get_column(key)?
                    .str()?
                    .no_null_iter()
                    .map(str::to_owned)
                    .collect::<Vec<_>>();
                names.sort();
                let expected = if matches!(key, "fixed" | "src" | "source") {
                    ["alpha", "alpha", "beta"]
                } else {
                    ["beta"; 3]
                };
                assert_eq!(names, expected, "{key}");
            }
            assert!(GDSPlan::from_bytes(&base.path().plan().to_bytes()?)?
                .collect_frame()?
                .equals(base.dataframe()));
            Ok(())
        }

        #[test]
        fn missing_links_never_borrow_nodes_from_the_input_row() -> Result<()> {
            let missing = AstNode::OptionalLink {
                input: Box::new(walk()),
                source: "b".into(),
                target: "a".into(),
                variable: "absent".into(),
                kind: None,
            };
            let rows = gql_with!(missing; only
                src=gql_start_node("absent"),dst=gql_end_node("absent")
            );
            let runner = run(
                gql_return!(rows; id=gql_id("src"),labels=gql_labels("dst"),node=gql_var("src")),
            )?;
            for key in ["id", "labels", "node"] {
                assert_eq!(runner.results().unwrap().get_column(key)?.null_count(), 2);
            }
            let empty = matching(node("a"), []).named_path("p");
            let rows = gql_with!(empty;only e=gql_head(gql_relationships("p")));
            let rows = gql_with!(rows;only src=gql_start_node("e"),dst=gql_end_node("e"));
            let runner = run(
                gql_return!(rows; id=gql_id("src"),name=gql_col("dst","name"),node=gql_var("dst")),
            )?;
            for key in ["id", "name", "node"] {
                assert_eq!(runner.results().unwrap().get_column(key)?.null_count(), 3);
            }
            Ok(())
        }

        #[test]
        fn fixed_link_endpoints_follow_inherited_scope_and_reject_non_links() -> Result<()> {
            let local = AstNode::OuterRow.unwind(gql_nodes("p"), "visit");
            let rows = walk().with_collect(local, gql_field(gql_start_node("s"), "name"), "names");
            let runner = run(gql_return!(rows; names=gql_join(gql_var("names"),lit("/"))))?;
            assert_eq!(
                runner
                    .results()
                    .unwrap()
                    .get_column("names")?
                    .str()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                ["alpha/alpha/alpha"; 2]
            );
            let lookalike = gql_with!(walk();only e=gql_properties("s"));
            let selected = gql_with!(walk();only e=gql_head(gql_nodes("p")));
            let range = matching_range("p", node("a"), outgoing("r", node("b")), 1..=2);
            for query in [
                gql_return!(walk(); bad=gql_start_node("a")),
                gql_return!(selected; bad=gql_end_node("e")),
                gql_return!(lookalike; bad=gql_start_node("e")),
                gql_return!(range; bad=gql_end_node("r")),
            ] {
                assert!(BaseFrame::match_pattern(&query, &items()?.sources()).is_err());
            }
            Ok(())
        }

        #[test]
        fn reverse_ranges_keep_endpoint_nodes_after_selection_and_unwind() -> Result<()> {
            let step = || incoming("links", node("a")).with_type("USES");
            let start = || node("b").with_identity(lit("b"));
            for path in [
                matching_range("p", start(), step(), 1..=2),
                matching_range("p", start(), step(), 1..),
            ] {
                let chosen = gql_with!(path.clone();only e=gql_last(gql_var("links")));
                for input in [chosen, path.unwind(gql_relationships("p"), "e")] {
                    let rows = gql_with!(input; only src=cypher::start_node("e"), dst=cypher::end_node("e"));
                    let runner = run(gql_return!(rows;
                        source=gql_col("src","name"),target=gql_col("dst","name")
                    ))?;
                    for (key, value) in [("source", "alpha"), ("target", "beta")] {
                        assert_eq!(
                            runner
                                .results()
                                .unwrap()
                                .get_column(key)?
                                .str()?
                                .no_null_iter()
                                .collect::<Vec<_>>(),
                            [value; 2]
                        );
                    }
                }
            }
            Ok(())
        }
    }

    mod identity {
        use super::*;
        use gds::collections::{
            dataframe::{pl::NULL, record},
            dataset::dsl::functions::graph::{
                cypher, gql_end_node, gql_head, gql_last, gql_same_entity, gql_start_node,
            },
        };

        fn opposite() -> AstNode {
            matching(node("a"), [outgoing("r", node("b"))])
                .named_path("p")
                .then_match(node("b"), [incoming("s", node("a"))])
                .named_path("q")
        }

        #[test]
        fn reverse_walks_compare_link_identity_and_keep_both_witnesses() -> Result<()> {
            let x = gql_head(gql_relationships("p"));
            let y = gql_head(gql_relationships("q"));
            let rows = gql_with!(opposite(); x=x.clone(),y=y.clone());
            let runner = run(gql_return!(rows;
                r=gql_id("r"), s=gql_id("s"), fixed=gql_same_entity("r","s"),
                selected=cypher::equals(gql_var("x"),gql_var("y")),
                direct=cypher::equals(x,y), mixed=cypher::same_entity("r","y"),
                different=gql_same_entity("x","y").not(),
                src=cypher::equals(gql_start_node("r"),gql_start_node("s")),
                dst=cypher::equals(gql_end_node("r"),gql_end_node("s")),
                visit=cypher::equals(gql_head(gql_nodes("p")),gql_head(gql_nodes("q")))
            ))?;
            let frame = runner.results().unwrap();
            assert_eq!(frame.height(), 4);
            for (i, (r, s)) in [("3", "3"), ("3", "4"), ("4", "3"), ("4", "4")]
                .into_iter()
                .enumerate()
            {
                assert_eq!(frame.get_column("r")?.str()?.get(i), Some(r));
                assert_eq!(frame.get_column("s")?.str()?.get(i), Some(s));
                for (key, expected) in [
                    ("fixed", r == s),
                    ("selected", r == s),
                    ("direct", r == s),
                    ("mixed", r == s),
                    ("different", r != s),
                    ("src", true),
                    ("dst", true),
                    ("visit", false),
                ] {
                    assert_eq!(
                        frame.get_column(key)?.bool()?.get(i),
                        Some(expected),
                        "{key} on {r},{s}"
                    );
                }
                let trace = runner.trace_row(i)?;
                assert_eq!(trace["fixed"].bindings.len(), 2);
                assert_eq!(trace["selected"].bindings.len(), 4);
                assert_eq!(
                    runner.provenance()[i].binding("r").unwrap().path,
                    ["a", "b"]
                );
                assert_eq!(
                    runner.provenance()[i].binding("s").unwrap().path,
                    ["b", "a"]
                );
            }
            let matching = opposite().where_expr(cypher::same_entity("r", "s"));
            let filtered = run(gql_return!(matching; id=gql_id("r")))?;
            assert_eq!(
                filtered
                    .results()
                    .unwrap()
                    .get_column("id")?
                    .str()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                ["3", "4"]
            );
            Ok(())
        }

        #[test]
        fn entity_membership_and_simple_case_follow_the_same_comparison() -> Result<()> {
            let rows = gql_with!(opposite(); x=gql_head(gql_relationships("p")), y=gql_last(gql_relationships("q")));
            let runner = run(gql_return!(rows;
                member=cypher::in_list(gql_var("x"),gql_relationships("q")),
                nested=cypher::any(gql_relationships("p"),|x|cypher::any(gql_relationships("q"),|y|cypher::equals(x,y))),
                picked=cypher::case(gql_var("x")).when(gql_var("y"),lit("same")).otherwise(lit("other"))
            ))?;
            let frame = runner.results().unwrap();
            for name in ["member", "nested"] {
                assert_eq!(
                    frame
                        .get_column(name)?
                        .bool()?
                        .no_null_iter()
                        .collect::<Vec<_>>(),
                    [true, false, false, true]
                );
            }
            assert_eq!(
                frame
                    .get_column("picked")?
                    .str()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                ["same", "other", "other", "same"]
            );
            for i in 0..4 {
                assert_eq!(
                    runner.trace_row(i)?["picked"].case_path,
                    [Some(i == 0 || i == 3)]
                );
            }
            Ok(())
        }

        #[test]
        fn missing_entities_have_unknown_equality_and_inequality() -> Result<()> {
            let rows = AstNode::OptionalLink {
                input: Box::new(walk()),
                source: "b".into(),
                target: "a".into(),
                variable: "missing".into(),
                kind: None,
            };
            let rows =
                gql_with!(rows; empty=gql_start_node("missing"),real=gql_head(gql_nodes("p")));
            let runner = run(gql_return!(rows;
                both=gql_same_entity("missing","missing"),
                one=gql_same_entity("missing","r"),
                neq=cypher::equals(gql_var("empty"),gql_var("real")).not(),
                null=cypher::equals(gql_var("real"),lit(NULL))
            ))?;
            for name in ["both", "one", "neq", "null"] {
                assert_eq!(
                    runner.results().unwrap().get_column(name)?.null_count(),
                    2,
                    "{name}"
                );
            }
            Ok(())
        }

        #[test]
        fn identity_is_scoped_by_graph_and_effective_link_type() -> Result<()> {
            let nodes = tbl_def!((id:["a","a","b","b"]),(_graph:["one","two","one","two"]))?;
            let links = tbl_def!((id:["r","r","r"]),(source:["a","a","a"]),(target:["b","b","b"]),
                (_graph:["one","one","two"]),(kind:["raw","raw","raw"]),(_type:["USES","LIKES","USES"]))?;
            let sources = GraphSources::new(
                NodeSource::from_lazy(nodes.lazy())?,
                LinkSource::from_lazy(links.lazy())?,
            );
            let rows = matching(node("a"), [outgoing("r", node("b"))])
                .named_path("p")
                .then_match(node("c"), [outgoing("s", node("d"))])
                .named_path("q");
            let rows = gql_with!(rows; x=gql_head(gql_relationships("p")),y=gql_head(gql_relationships("q")));
            let grouped = gql_return!(rows.clone();
                ids=Reducer::CountDistinct.on(gql_id("x")),
                links=Reducer::CountDistinct.on(gql_var("x")),
                starts=Reducer::CountDistinct.on(gql_start_node("x"))
            );
            let grouped = BaseFrame::match_pattern(&grouped, &sources)?;
            for (key, n) in [("ids", 1), ("links", 3), ("starts", 2)] {
                assert_eq!(
                    grouped.dataframe().get_column(key)?.u32()?.get(0),
                    Some(n),
                    "{key}"
                );
            }
            let query = gql_return!(rows;
                nodes=gql_same_entity("a","c"),links=gql_same_entity("r","s"),
                selected=cypher::equals(gql_var("x"),gql_var("y")),
                starts=cypher::equals(gql_start_node("x"),gql_start_node("y")),
                visits=cypher::equals(gql_nodes("p"),gql_nodes("q")),
                steps=cypher::equals(gql_relationships("p"),gql_relationships("q")),
                paths=cypher::equals(gql_var("p"),gql_var("q"))
            );
            let mut runner = Runner::new(Statement::new(query, sources), None).with_provenance();
            runner.run()?;
            let base = runner.base().unwrap();
            assert_eq!(base.dataframe().height(), 9);
            for i in 0..9 {
                let same_graph = (i / 3 == 2) == (i % 3 == 2);
                for (name, expected) in [
                    ("nodes", same_graph),
                    ("links", i / 3 == i % 3),
                    ("selected", i / 3 == i % 3),
                    ("starts", same_graph),
                    ("visits", same_graph),
                    ("steps", i / 3 == i % 3),
                    ("paths", i / 3 == i % 3),
                ] {
                    assert_eq!(
                        base.dataframe().get_column(name)?.bool()?.get(i),
                        Some(expected),
                        "{name} at {i}"
                    );
                }
            }
            assert!(GDSPlan::from_bytes(&base.path().plan().to_bytes()?)?
                .collect_frame()?
                .equals(base.dataframe()));
            Ok(())
        }

        #[test]
        fn ordinary_records_stay_structural_and_cannot_claim_entity_identity() -> Result<()> {
            let fake = |name: &str| {
                record(vec![
                    lit("a").alias("id"),
                    lit(name.to_owned()).alias("name"),
                ])
            };
            let rows = gql_with!(walk();n=gql_head(gql_nodes("p")), e=gql_head(gql_relationships("p")), copy=fake("alpha"));
            let runner = run(gql_return!(rows.clone();
                same=cypher::equals(gql_var("copy"),fake("alpha")),
                changed=cypher::equals(gql_var("copy"),fake("beta"))
            ))?;
            for (key, expected) in [("same", true), ("changed", false)] {
                assert_eq!(
                    runner.results().unwrap().get_column(key)?.bool()?.get(0),
                    Some(expected)
                );
            }
            for bad in [
                gql_same_entity("r", "a"),
                gql_same_entity("copy", "n"),
                cypher::equals(gql_var("n"), gql_var("e")),
                cypher::equals(gql_var("n"), gql_var("copy")),
            ] {
                let query = gql_return!(rows.clone(); invalid=bad);
                assert!(BaseFrame::match_pattern(&query, &items()?.sources()).is_err());
            }
            Ok(())
        }
    }

    mod sequences {
        use super::*;
        use gds::collections::{
            dataframe::{pl::NULL, record},
            dataset::dsl::functions::graph::{
                cypher::{self, equals},
                gql_tail,
            },
        };

        fn pair(reverse: bool) -> AstNode {
            let p = matching(node("a"), [outgoing("r", node("b"))]).named_path("p");
            if reverse {
                p.then_match(node("b"), [incoming("s", node("a"))])
            } else {
                p.then_match(node("a"), [outgoing("s", node("b"))])
            }
            .named_path("q")
        }

        #[test]
        fn reversing_one_link_changes_the_path_but_preserves_its_link_list() -> Result<()> {
            for reverse in [false, true] {
                let walks = pair(reverse);
                let rows = gql_with!(walks.clone(); only
                    left=gql_var("p"),right=gql_var("q"),
                    edges=gql_relationships("p"),other=gql_relationships("q")
                );
                let runner = run(gql_return!(rows;
                    path=equals(gql_var("left"),gql_var("right")),
                    visits=equals(gql_nodes("left"),gql_nodes("right")),
                    links=equals(gql_var("edges"),gql_var("other")),
                    result=cypher::case(gql_var("left")).when(gql_var("right"),lit("same")).otherwise(lit("different"))
                ))?;
                let frame = runner.results().unwrap();
                assert_eq!(frame.height(), 4);
                for i in 0..4 {
                    let same_link = i == 0 || i == 3;
                    let same_path = same_link && !reverse;
                    for (name, value) in [
                        ("path", same_path),
                        ("visits", !reverse),
                        ("links", same_link),
                    ] {
                        assert_eq!(
                            frame.get_column(name)?.bool()?.get(i),
                            Some(value),
                            "{name} at row {i}"
                        );
                    }
                    let trace = runner.trace_row(i)?;
                    assert_eq!(trace["path"].bindings.len(), 4);
                    assert_eq!(trace["result"].case_path, [Some(same_path)]);
                }
                let filtered = walks.where_expr(equals(gql_var("p"), gql_var("q")));
                let matches = run(gql_return!(filtered; id=gql_id("r")))?;
                assert_eq!(
                    matches.results().unwrap().height(),
                    if reverse { 0 } else { 2 }
                );
            }
            Ok(())
        }

        #[test]
        fn repeated_visits_and_parallel_links_keep_order_and_multiplicity() -> Result<()> {
            let rows = walk()
                .then_match(
                    node("a"),
                    [outgoing("t", node("b")), incoming("u", node("a"))],
                )
                .named_path("q");
            let runner = run(gql_return!(rows;
                path=equals(gql_var("p"),gql_var("q")),
                visits=equals(gql_nodes("p"),gql_nodes("q")),
                links=equals(gql_relationships("p"),gql_relationships("q")),
                reversed=equals(gql_relationships("p"),cypher::reverse(gql_relationships("q"))),
                palindrome=equals(gql_nodes("p"),cypher::reverse(gql_nodes("p"))),
                shorter=equals(gql_nodes("p"),gql_tail(gql_nodes("p")))
            ))?;
            for (name, expected) in [
                ("path", [true, false, false, true]),
                ("visits", [true; 4]),
                ("links", [true, false, false, true]),
                ("reversed", [false, true, true, false]),
                ("palindrome", [true; 4]),
                ("shorter", [false; 4]),
            ] {
                assert_eq!(
                    runner
                        .results()
                        .unwrap()
                        .get_column(name)?
                        .bool()?
                        .no_null_iter()
                        .collect::<Vec<_>>(),
                    expected,
                    "{name}"
                );
            }
            Ok(())
        }

        #[test]
        fn zero_hop_paths_compare_their_only_node_even_with_empty_link_lists() -> Result<()> {
            let rows = matching(node("a"), [])
                .named_path("p")
                .then_match(node("c"), [])
                .named_path("q");
            let runner = run(gql_return!(rows;
                path=equals(gql_var("p"),gql_var("q")),
                links=equals(gql_relationships("p"),gql_relationships("q")),
                as_list=equals(gql_var("p"),gql_nodes("q")),
                other_way=equals(gql_nodes("p"),gql_var("q")),
                empty=equals(gql_var("p"),gql_relationships("p"))
            ))?;
            let frame = runner.results().unwrap();
            assert_eq!(frame.height(), 9);
            for i in 0..9 {
                let same_node = i / 3 == i % 3;
                for (name, expected) in [
                    ("path", same_node),
                    ("links", true),
                    ("as_list", same_node),
                    ("other_way", same_node),
                    ("empty", false),
                ] {
                    assert_eq!(
                        frame.get_column(name)?.bool()?.get(i),
                        Some(expected),
                        "{name} at row {i}"
                    );
                }
            }
            Ok(())
        }

        #[test]
        fn optional_misses_are_unknown_even_against_themselves() -> Result<()> {
            let rows = matching(node("a"), []).named_path("p").optional_path(
                "q",
                node("a"),
                [outgoing("r", node("b")).fixed()],
            );
            let runner = run(gql_return!(rows;
                path=equals(gql_var("q"),gql_var("q")),
                visits=equals(gql_nodes("q"),gql_nodes("q")),
                links=equals(gql_relationships("q"),gql_relationships("q")),
                distinct=equals(gql_var("p"),gql_var("q")).not(),
                as_list=equals(gql_var("q"),gql_nodes("q")),
                null=equals(gql_var("q"),lit(NULL))
            ))?;
            let frame = runner.results().unwrap();
            assert_eq!(frame.height(), 4);
            for name in ["path", "visits", "links", "distinct", "as_list"] {
                let hit = Some(name != "as_list");
                assert_eq!(
                    frame.get_column(name)?.bool()?.iter().collect::<Vec<_>>(),
                    [hit, hit, None, None],
                    "{name}"
                );
            }
            assert_eq!(frame.get_column("null")?.null_count(), 4);
            Ok(())
        }

        #[test]
        fn copying_the_public_fields_does_not_create_a_path() -> Result<()> {
            let fake = record(vec![
                gql_nodes("p").alias("nodes"),
                gql_relationships("p").alias("relationships"),
            ]);
            let rows = gql_with!(walk(); copy=fake);
            let query = gql_return!(rows; bad=equals(gql_var("p"),gql_var("copy")));
            assert!(BaseFrame::match_pattern(&query, &items()?.sources()).is_err());
            Ok(())
        }

        #[test]
        fn bounded_and_open_ranges_compare_the_same_five_walks() -> Result<()> {
            let rows = matching_range(
                "p",
                node("a").with_identity(lit("a")),
                undirected("r", node("b")),
                0..=2,
            )
            .optional_path("q", node("a"), [undirected("s", node("c")).hops(0..)]);
            let runner = run(gql_return!(rows;
                path=equals(gql_var("p"),gql_var("q")),
                visits=equals(gql_nodes("p"),gql_nodes("q")),
                links=equals(gql_var("r"),gql_var("s"))
            ))?;
            // One zero-hop, two one-hop and two two-hop walks from alpha.
            // Within each length the visits agree but the parallel Links differ.
            let frame = runner.results().unwrap();
            assert_eq!(frame.height(), 25);
            for (name, expected) in [("path", 5), ("visits", 9), ("links", 5)] {
                let values = frame.get_column(name)?;
                assert_eq!(values.null_count(), 0, "{name}");
                assert_eq!(
                    values.bool()?.no_null_iter().filter(|v| *v).count(),
                    expected,
                    "{name}"
                );
            }
            Ok(())
        }
    }

    mod distinct {
        use super::*;
        use gds::collections::dataset::dsl::functions::graph::{gql_head, gql_start_node};

        #[test]
        fn link_reducers_keep_first_traversals_and_trace_every_visit() -> Result<()> {
            let rows = walk().unwind(gql_relationships("p"), "e");
            let runner = run(gql_return!(rows;
                visits=gql_count(gql_var("e")),
                links=Reducer::CountDistinct.on(gql_var("e")),
                edges=Reducer::CollectDistinct.on(gql_var("e"))
            ))?;
            let frame = runner.results().unwrap();
            assert_eq!(frame.get_column("visits")?.u32()?.get(0), Some(4));
            assert_eq!(frame.get_column("links")?.u32()?.get(0), Some(2));
            let first = frame.get_column("edges")?.list()?.get_as_series(0).unwrap();
            let edges = first.struct_()?;
            assert_eq!(
                edges
                    .field_by_name("id")?
                    .str()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                ["3", "4"]
            );
            assert_eq!(
                edges
                    .field_by_name("startNode")?
                    .struct_()?
                    .field_by_name("id")?
                    .str()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                ["a", "b"]
            );
            let trace = runner.trace_row(0)?;
            for key in ["visits", "links", "edges"] {
                let inputs = trace[key].inputs.unwrap();
                assert_eq!(
                    inputs
                        .struct_()?
                        .field_by_name("id")?
                        .str()?
                        .no_null_iter()
                        .collect::<Vec<_>>(),
                    ["3", "4", "4", "3"]
                );
            }
            Ok(())
        }

        #[test]
        fn grouped_collections_can_be_unwound_as_entities_again() -> Result<()> {
            let rows = walk()
                .unwind(gql_relationships("p"), "e")
                .unwind(gql_nodes("p"), "n");
            let groups = gql_with!(rows; name=gql_id("n"), visits=gql_count_rows(),
                count=Reducer::CountDistinct.on(gql_var("e")),
                links=Reducer::CollectDistinct.on(gql_var("e")),
                nodes=Reducer::Collect.on(gql_var("n"))
            );
            let rows = groups.unwind(gql_var("links"), "edge");
            let rows =
                gql_with!(rows; start=gql_start_node("edge"),visit=gql_head(gql_var("nodes")));
            let runner = run(gql_return!(rows;
                name=gql_var("name"), n=gql_id("visit"), visits=gql_var("visits"),
                count=gql_var("count"), edge=gql_id("edge"), src=gql_id("start"), weight=gql_col("edge","weight")
            ))?;
            let frame = runner.results().unwrap();
            for (key, expected) in [
                ("name", ["a", "a", "b", "b"]),
                ("n", ["a", "a", "b", "b"]),
                ("edge", ["3", "4", "3", "4"]),
                ("src", ["a"; 4]),
            ] {
                assert_eq!(
                    frame
                        .get_column(key)?
                        .str()?
                        .no_null_iter()
                        .collect::<Vec<_>>(),
                    expected
                );
            }
            assert_eq!(
                frame
                    .get_column("count")?
                    .u32()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                [2; 4]
            );
            assert_eq!(
                frame
                    .get_column("visits")?
                    .u32()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                [8, 8, 4, 4]
            );
            assert_eq!(
                frame
                    .get_column("weight")?
                    .i64()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                [2, 4, 2, 4]
            );
            Ok(())
        }

        #[test]
        fn opposite_paths_share_their_link_list_but_keep_their_node_order() -> Result<()> {
            let rows = matching(node("a"), [undirected("r", node("b"))]).named_path("p");
            let runner = run(gql_return!(rows;
                paths=Reducer::CountDistinct.on(gql_var("p")),
                visits=Reducer::CountDistinct.on(gql_nodes("p")),
                steps=Reducer::CountDistinct.on(gql_relationships("p")),
                all_paths=Reducer::CollectDistinct.on(gql_var("p")),
                all_steps=Reducer::CollectDistinct.on(gql_relationships("p"))
            ))?;
            let frame = runner.results().unwrap();
            for (key, n) in [("paths", 4), ("visits", 2), ("steps", 2)] {
                assert_eq!(frame.get_column(key)?.u32()?.get(0), Some(n), "{key}");
            }
            for (key, n) in [("all_paths", 4), ("all_steps", 2)] {
                assert_eq!(
                    frame
                        .get_column(key)?
                        .list()?
                        .get_as_series(0)
                        .unwrap()
                        .len(),
                    n,
                    "{key}"
                );
            }
            Ok(())
        }

        #[test]
        fn optional_misses_and_zero_hop_lists_are_different_inputs() -> Result<()> {
            let rows = matching(node("a"), []).named_path("p").optional_path(
                "q",
                node("a"),
                [outgoing("r", node("b")).fixed()],
            );
            let step = gql_head(gql_relationships("q"));
            let unique = run(rows
                .clone()
                .returning_distinct([ExpressionItem::new(step.clone(), "edge")]))?;
            let edges = unique.results().unwrap().get_column("edge")?;
            assert_eq!((edges.len(), edges.null_count()), (3, 1));
            let absent = gql_head(gql_relationships("p"));
            let runner = run(gql_return!(rows;
                links=Reducer::CountDistinct.on(step.clone()),
                edges=Reducer::CollectDistinct.on(step),
                zero=Reducer::CountDistinct.on(absent.clone()),
                empty=Reducer::CollectDistinct.on(absent),
                lists=Reducer::CountDistinct.on(gql_relationships("p")),
                paths=Reducer::CountDistinct.on(gql_var("q")),
                starts=Reducer::CountDistinct.on(gql_head(gql_nodes("q")))
            ))?;
            let frame = runner.results().unwrap();
            for (key, n) in [
                ("links", 2),
                ("zero", 0),
                ("lists", 1),
                ("paths", 2),
                ("starts", 1),
            ] {
                assert_eq!(frame.get_column(key)?.u32()?.get(0), Some(n), "{key}");
            }
            for (key, n) in [("edges", 2), ("empty", 0)] {
                assert_eq!(
                    frame
                        .get_column(key)?
                        .list()?
                        .get_as_series(0)
                        .unwrap()
                        .len(),
                    n,
                    "{key}"
                );
            }
            assert_eq!(
                runner.trace_row(0)?["links"].inputs.unwrap().null_count(),
                2
            );
            Ok(())
        }

        #[test]
        fn distinct_projection_and_grouping_agree_with_the_reducers() -> Result<()> {
            let rows = walk().unwind(gql_relationships("p"), "e");
            let runner = run(rows.clone().returning_distinct([
                ExpressionItem::new(gql_var("e"), "edge"),
                ExpressionItem::new(gql_type("e"), "__fq_first_0"),
            ]))?;
            let frame = runner.results().unwrap();
            assert_eq!(frame.column_names(), ["edge", "__fq_first_0"]);
            assert_eq!(frame.height(), 2);
            for (i, starts) in [["a", "b"], ["b", "a"]].into_iter().enumerate() {
                let edges = runner.provenance()[i].inputs["edge"].struct_()?;
                assert_eq!(
                    edges
                        .field_by_name("startNode")?
                        .struct_()?
                        .field_by_name("id")?
                        .str()?
                        .no_null_iter()
                        .collect::<Vec<_>>(),
                    starts
                );
            }
            let grouped = gql_with!(rows.clone();edge=gql_var("e"), n=gql_count(gql_var("e")));
            let runner = run(gql_return!(grouped;id=gql_id("edge"),n=gql_var("n")))?;
            let frame = runner.results().unwrap();
            assert_eq!(
                frame
                    .get_column("n")?
                    .u32()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                [2, 2]
            );
            let unique = gql_with!(rows;distinct edge=gql_var("e"));
            let runner =
                run(gql_return!(unique;id=gql_id("edge"),weight=gql_col("edge","weight")))?;
            let frame = runner.results().unwrap();
            assert_eq!(
                frame
                    .get_column("id")?
                    .str()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                ["3", "4"]
            );
            assert_eq!(
                frame
                    .get_column("weight")?
                    .i64()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                [2, 4]
            );
            Ok(())
        }

        #[test]
        fn correlated_empty_groups_have_no_distinct_link() -> Result<()> {
            let rows = walk().unwind(gql_relationships("p"), "e");
            let groups = gql_with!(rows; count=Reducer::CountDistinct.on(gql_var("e")),
                edges=Reducer::CollectDistinct.on(gql_var("e")));
            let rows = matching(node("a"), []).with_collect(
                groups,
                gql_var("count") + gql_var("edges").list().len(),
                "total",
            );
            let runner = run(gql_return!(rows; total=gql_head(gql_var("total"))))?;
            let frame = runner.results().unwrap();
            assert_eq!(
                frame
                    .get_column("total")?
                    .u32()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                [4, 0, 0]
            );
            Ok(())
        }

        #[test]
        fn records_with_matching_ids_keep_structural_equality() -> Result<()> {
            use gds::collections::dataframe::record;
            let rows = walk().unwind(gql_relationships("p"), "e");
            let copy = record(vec![
                gql_id("e").alias("id"),
                gql_field(gql_field(gql_var("e"), "startNode"), "id").alias("start"),
            ]);
            let runner = run(gql_return!(rows;
                links=Reducer::CountDistinct.on(gql_var("e")),
                copies=Reducer::CountDistinct.on(copy)
            ))?;
            let frame = runner.results().unwrap();
            assert_eq!(frame.get_column("links")?.u32()?.get(0), Some(2));
            assert_eq!(frame.get_column("copies")?.u32()?.get(0), Some(4));
            Ok(())
        }
    }

    mod collected {
        use super::*;
        use gds::collections::dataset::dsl::functions::graph::{
            cypher, gql_head, gql_last, gql_length,
        };

        pub(super) fn paths(reducer: Reducer) -> AstNode {
            // The first UNWIND supplies two copies of each two-hop Path.
            let rows = walk().unwind(gql_relationships("p"), "step");
            gql_with!(rows; paths=reducer.on(gql_var("p")))
        }

        #[test]
        fn unwind_restores_each_path_with_its_ordered_nodes_and_links() -> Result<()> {
            for (reducer, first, last) in [
                (
                    Reducer::Collect,
                    vec!["3", "3", "4", "4"],
                    vec!["4", "4", "3", "3"],
                ),
                (Reducer::CollectDistinct, vec!["3", "4"], vec!["4", "3"]),
            ] {
                let rows = paths(reducer).unwind(gql_var("paths"), "route");
                let rows = gql_with!(rows; origin=gql_head(gql_nodes("route")),
                    first=gql_head(gql_relationships("route")), last=gql_last(gql_relationships("route")));
                let runner = run(
                    gql_return!(rows; hops=gql_length("route"),src=gql_id("origin"),
                        first=gql_id("first"),last=gql_id("last")
                    ),
                )?;
                let frame = runner.results().unwrap();
                assert_eq!(
                    frame
                        .get_column("hops")?
                        .i64()?
                        .no_null_iter()
                        .collect::<Vec<_>>(),
                    vec![2; first.len()]
                );
                for (key, ids) in [
                    ("src", vec!["a"; first.len()]),
                    ("first", first),
                    ("last", last),
                ] {
                    assert_eq!(
                        frame
                            .get_column(key)?
                            .str()?
                            .no_null_iter()
                            .collect::<Vec<_>>(),
                        ids
                    );
                }
            }
            Ok(())
        }

        #[test]
        fn a_second_unwind_reads_link_properties_and_keeps_both_positions() -> Result<()> {
            let rows = paths(Reducer::CollectDistinct)
                .unwind_indexed(gql_var("paths"), "route", "i")
                .unwind_indexed(gql_relationships("route"), "edge", "j");
            let runner = run(gql_return!(rows; id=gql_id("edge"),kind=gql_type("edge"),
                weight=gql_col("edge","weight"),i=gql_var("i"),j=gql_var("j")
            ))?;
            let frame = runner.results().unwrap();
            assert_eq!(
                frame
                    .get_column("id")?
                    .str()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                ["3", "4", "4", "3"]
            );
            assert_eq!(
                frame
                    .get_column("kind")?
                    .str()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                ["USES"; 4]
            );
            assert_eq!(
                frame
                    .get_column("weight")?
                    .i64()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                [2, 4, 4, 2]
            );
            for (index, trace) in runner.provenance().iter().enumerate() {
                assert_eq!(trace.inputs["paths"].len(), 4);
                let positions = trace
                    .occurrences
                    .iter()
                    .map(|item| (item.alias.as_str(), item.index))
                    .collect::<Vec<_>>();
                assert_eq!(
                    positions,
                    [("route", index as u32 / 2), ("edge", index as u32 % 2)]
                );
            }
            for (key, expected) in [("i", [0, 0, 1, 1]), ("j", [0, 1, 0, 1])] {
                assert_eq!(
                    frame
                        .get_column(key)?
                        .u32()?
                        .no_null_iter()
                        .collect::<Vec<_>>(),
                    expected
                );
            }
            Ok(())
        }

        #[test]
        fn selected_path_can_be_compared_with_members_of_the_collection() -> Result<()> {
            let rows = gql_with!(paths(Reducer::CollectDistinct); routes=cypher::reverse(gql_var("paths")));
            let rows = gql_with!(rows; route=gql_head(gql_var("routes")));
            let rows = gql_with!(rows; edge=gql_head(gql_relationships("route")));
            let runner = run(gql_return!(rows; first=gql_id("edge"),
                member=cypher::in_list(gql_var("route"),gql_var("paths")),
                same=cypher::equals(gql_var("routes"),gql_var("paths"))
            ))?;
            let frame = runner.results().unwrap();
            assert_eq!(frame.get_column("first")?.str()?.get(0), Some("4"));
            assert_eq!(frame.get_column("member")?.bool()?.get(0), Some(true));
            assert_eq!(frame.get_column("same")?.bool()?.get(0), Some(false));
            Ok(())
        }

        #[test]
        fn distinct_batches_preserve_both_levels_of_path_order() -> Result<()> {
            let rows = walk().unwind_indexed(gql_relationships("p"), "step", "position");
            let groups = gql_with!(rows; i=gql_var("position"),
                paths=Reducer::Collect.on(gql_var("p")));
            let batches = gql_with!(groups; n=Reducer::CountDistinct.on(gql_var("paths")),
                batches=Reducer::CollectDistinct.on(gql_var("paths")));
            let rows = batches
                .unwind(gql_var("batches"), "routes")
                .unwind(gql_var("routes"), "route");
            let rows = gql_with!(rows; edge=gql_head(gql_relationships("route")));
            let runner = run(gql_return!(rows; n=gql_var("n"), first=gql_id("edge")))?;
            let frame = runner.results().unwrap();
            assert_eq!(
                frame
                    .get_column("n")?
                    .u32()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                [1, 1]
            );
            assert_eq!(
                frame
                    .get_column("first")?
                    .str()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                ["3", "4"]
            );
            Ok(())
        }

        #[test]
        fn optional_misses_drop_out_and_zero_hop_paths_keep_their_node() -> Result<()> {
            let rows = matching(node("a"), []).named_path("p").optional_path(
                "q",
                node("a"),
                [outgoing("r", node("b")).fixed()],
            );
            let groups = gql_with!(rows; name=gql_col("a","name"),
                origins=Reducer::CollectDistinct.on(gql_var("p")),
                paths=Reducer::Collect.on(gql_var("q")));
            let rows = groups.unwind(gql_var("origins"), "origin");
            let rows = gql_with!(rows; start=gql_head(gql_nodes("origin")),route=gql_head(gql_var("paths")));
            let rows = gql_with!(rows; edge=gql_head(gql_relationships("route")));
            let runner = run(
                gql_return!(rows; name=gql_col("start","name"),hops=gql_length("origin"),
                    n=gql_var("paths").list().len(), first=gql_id("edge")
                ),
            )?;
            let frame = runner.results().unwrap();
            assert_eq!(
                frame
                    .get_column("name")?
                    .str()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                ["alpha", "beta", "gamma"]
            );
            assert_eq!(
                frame
                    .get_column("hops")?
                    .i64()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                [0; 3]
            );
            assert_eq!(
                frame
                    .get_column("n")?
                    .u32()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                [2, 0, 0]
            );
            assert_eq!(
                frame.get_column("first")?.str()?.iter().collect::<Vec<_>>(),
                [Some("3"), None, None]
            );
            Ok(())
        }

        #[test]
        fn collecting_lookalike_records_does_not_create_paths() -> Result<()> {
            use gds::collections::dataframe::record;
            let copy = record(vec![
                gql_nodes("p").alias("nodes"),
                gql_relationships("p").alias("relationships"),
            ]);
            let groups = gql_with!(walk(); copies=Reducer::Collect.on(copy));
            let rows = groups
                .unwind(gql_var("copies"), "route")
                .unwind(gql_nodes("route"), "n");
            let query = gql_return!(rows; id=gql_id("n"));
            assert!(BaseFrame::match_pattern(&query, &items()?.sources()).is_err());
            Ok(())
        }

        #[test]
        fn nested_link_lists_group_opposite_traversals_by_identity() -> Result<()> {
            let rows = matching(node("a"), [undirected("r", node("b"))]).named_path("p");
            let groups = gql_with!(rows; at=gql_id("a"),
                steps=Reducer::Collect.on(gql_relationships("p")));
            let batches = gql_with!(groups; batches=Reducer::CollectDistinct.on(gql_var("steps")));
            let rows = batches
                .unwind(gql_var("batches"), "routes")
                .unwind(gql_var("routes"), "links")
                .unwind(gql_var("links"), "edge");
            let runner = run(gql_return!(rows; id=gql_id("edge")))?;
            let ids = runner.results().unwrap().get_column("id")?;
            assert_eq!(ids.str()?.no_null_iter().collect::<Vec<_>>(), ["3", "4"]);
            Ok(())
        }

        #[test]
        fn a_local_path_can_leave_a_pattern_through_its_projected_list() -> Result<()> {
            let outer = matching(node("a"), []);
            let pattern = gql_pattern(node("a"), [outgoing("r", node("b"))])
                .project(gql_var("p"))
                .named_path("p");
            let branch = matching(node("a"), [outgoing("r", node("b"))]).named_path("p");
            for rows in [
                outer.clone().with_comprehension(pattern, "routes"),
                outer.with_collect(branch, gql_var("p"), "routes"),
            ] {
                let rows = gql_with!(rows; route=gql_head(gql_var("routes")));
                let rows = gql_with!(rows; dest=gql_last(gql_nodes("route")),edge=gql_head(gql_relationships("route")));
                let runner = run(
                    gql_return!(rows.clone(); target=gql_id("dest"),weight=gql_col("edge","weight"),
                        n=gql_var("routes").list().len()
                    ),
                )?;
                let frame = runner.results().unwrap();
                assert_eq!(
                    frame
                        .get_column("n")?
                        .u32()?
                        .no_null_iter()
                        .collect::<Vec<_>>(),
                    [2, 0, 0]
                );
                assert_eq!(
                    frame
                        .get_column("target")?
                        .str()?
                        .iter()
                        .collect::<Vec<_>>(),
                    [Some("b"), None, None]
                );
                assert_eq!(
                    frame
                        .get_column("weight")?
                        .i64()?
                        .iter()
                        .collect::<Vec<_>>(),
                    [Some(2), None, None]
                );
                let leak = gql_return!(rows; private=gql_var("p"));
                assert!(BaseFrame::match_pattern(&leak, &items()?.sources()).is_err());
            }
            Ok(())
        }
    }

    mod projections {
        use super::*;
        use gds::collections::dataset::dsl::functions::graph::{
            cypher, gql_filter, gql_head, gql_last, gql_length_expr, gql_map, gql_nodes_expr,
            gql_relationships_expr,
        };

        fn routes() -> AstNode {
            collected::paths(Reducer::CollectDistinct)
        }

        #[test]
        fn projected_links_retain_identity_properties_and_positions() -> Result<()> {
            let edges = gql_map(gql_var("paths"), |route| {
                gql_head(gql_relationships_expr(route))
            });
            let rows = gql_with!(routes(); only edges=edges);
            let rows = rows.unwind(gql_var("edges"), "e");
            let runner = run(
                gql_return!(rows; id=gql_id("e"),weight=gql_col("e","weight"),kind=gql_type("e")),
            )?;
            let frame = runner.results().unwrap();
            for (index, (id, weight)) in [("3", 2), ("4", 4)].into_iter().enumerate() {
                assert_eq!(frame.get_column("id")?.str()?.get(index), Some(id));
                assert_eq!(frame.get_column("weight")?.i64()?.get(index), Some(weight));
                assert_eq!(frame.get_column("kind")?.str()?.get(index), Some("USES"));
                assert_eq!(
                    runner.provenance()[index].occurrences[0].index,
                    index as u32
                );
            }
            Ok(())
        }

        #[test]
        fn filtered_paths_project_nodes_and_complete_link_lists() -> Result<()> {
            let two = gql_filter(gql_var("paths"), |p| gql_length_expr(p).eq(lit(2i64)));
            let rows = gql_with!(routes(); only kept=gql_map(two, |route| route));
            let rows = gql_with!(rows; starts=gql_map(gql_var("kept"), |p| gql_head(gql_nodes_expr(p))),
                steps=gql_map(gql_var("kept"),gql_relationships_expr));
            let rows = gql_with!(rows; origin=gql_last(gql_var("starts")));
            let rows = rows
                .unwind(gql_var("steps"), "links")
                .unwind(gql_var("links"), "edge");
            let runner = run(gql_return!(rows; src=gql_col("origin","name"), id=gql_id("edge")))?;
            let frame = runner.results().unwrap();
            assert_eq!(
                frame
                    .get_column("src")?
                    .str()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                ["alpha"; 4]
            );
            assert_eq!(
                frame
                    .get_column("id")?
                    .str()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                ["3", "4", "4", "3"]
            );
            Ok(())
        }

        #[test]
        fn a_return_hop_compares_by_identity_inside_the_projection() -> Result<()> {
            let rows = gql_with!(routes(); other=gql_last(gql_var("paths")));
            let rows = gql_with!(rows; edge=gql_last(gql_relationships("other")));
            let selected = gql_filter(gql_var("paths"), |route| {
                cypher::equals(gql_head(gql_relationships_expr(route)), gql_var("edge"))
            });
            let runner = run(gql_return!(rows; selected=selected.list().len()))?;
            assert_eq!(
                runner
                    .results()
                    .unwrap()
                    .get_column("selected")?
                    .u32()?
                    .get(0),
                Some(1)
            );
            Ok(())
        }

        #[test]
        fn nested_projections_distinguish_an_outer_path_from_an_inner_element() -> Result<()> {
            let repeated = gql_map(gql_var("paths"), |p| {
                gql_map(gql_nodes_expr(p.clone()), |_| {
                    gql_head(gql_relationships_expr(p))
                })
            });
            let matching = gql_map(gql_var("paths"), |p| {
                gql_filter(gql_relationships_expr(p.clone()), |r| {
                    cypher::equals(r, gql_head(gql_relationships_expr(p)))
                })
            });
            for (groups, expected) in [
                (repeated, vec!["3", "3", "3", "4", "4", "4"]),
                (matching, vec!["3", "4"]),
            ] {
                let rows = gql_with!(routes(); groups=groups);
                let rows = rows
                    .unwind(gql_var("groups"), "links")
                    .unwind(gql_var("links"), "e");
                let runner = run(gql_return!(rows; id=gql_id("e")))?;
                let ids = runner.results().unwrap().get_column("id")?;
                assert_eq!(ids.str()?.no_null_iter().collect::<Vec<_>>(), expected);
            }
            Ok(())
        }

        #[test]
        fn a_null_branch_keeps_the_link_kind_and_its_position() -> Result<()> {
            use gds::collections::dataset::dsl::functions::graph::gql_case;
            let edges = gql_map(gql_var("paths"), |p| {
                let edge = gql_head(gql_relationships_expr(p));
                let weight = gql_field(gql_field(edge.clone(), "properties"), "weight");
                gql_case(weight.gt(lit(2i64)), edge).end()
            });
            let rows = routes().unwind(edges, "e");
            let runner = run(gql_return!(rows;id=gql_id("e"),weight=gql_col("e","weight")))?;
            let frame = runner.results().unwrap();
            assert_eq!(
                frame.get_column("id")?.str()?.iter().collect::<Vec<_>>(),
                [None, Some("4")]
            );
            assert_eq!(
                frame
                    .get_column("weight")?
                    .i64()?
                    .iter()
                    .collect::<Vec<_>>(),
                [None, Some(4)]
            );
            Ok(())
        }

        #[test]
        fn rebuilding_a_path_as_a_record_does_not_grant_graph_operations() -> Result<()> {
            use gds::collections::dataframe::record;
            let copies = gql_map(gql_var("paths"), |p| {
                record(vec![
                    gql_nodes_expr(p.clone()).alias("nodes"),
                    gql_relationships_expr(p).alias("relationships"),
                ])
            });
            let rows = routes()
                .unwind(copies, "copy")
                .unwind(gql_relationships("copy"), "e");
            let runner = run(gql_return!(rows.clone(); id=gql_field(gql_var("e"),"id")))?;
            assert_eq!(runner.results().unwrap().height(), 4);
            let invalid = gql_return!(rows; id=gql_id("e"));
            assert!(BaseFrame::match_pattern(&invalid, &items()?.sources()).is_err());
            Ok(())
        }
    }

    mod entity_reads {
        use super::*;
        use gds::collections::dataset::dsl::functions::graph::{
            gql_element_id_expr, gql_filter, gql_head, gql_id_expr, gql_keys_expr, gql_labels_expr,
            gql_map, gql_nodes_expr, gql_properties_expr, gql_property_expr,
            gql_relationships_expr, gql_type_expr,
        };

        fn paths() -> AstNode {
            collected::paths(Reducer::CollectDistinct)
        }

        #[test]
        fn read_link_fields_directly_from_each_route() -> Result<()> {
            let edges = gql_map(gql_var("paths"), |p| gql_head(gql_relationships_expr(p)));
            let runner = run(gql_return!(paths();
                ids=gql_map(gql_var("paths"),|p|gql_id_expr(gql_head(gql_relationships_expr(p)))),
                eids=gql_map(edges.clone(),gql_element_id_expr),
                kinds=gql_map(edges.clone(),gql_type_expr),
                weights=gql_map(edges.clone(),|e|gql_property_expr(e,"weight")),
                keys=gql_map(edges,|e|gql_join(gql_keys_expr(e),lit(",")))
            ))?;
            let frame = runner.results().unwrap();
            assert_eq!(frame.height(), 1);
            for (key, expected) in [
                ("ids", ["3", "4"]),
                ("eids", ["3", "4"]),
                ("kinds", ["USES"; 2]),
                ("keys", ["weight"; 2]),
            ] {
                let values = frame.get_column(key)?.list()?.get_as_series(0).unwrap();
                assert_eq!(
                    values.str()?.no_null_iter().collect::<Vec<_>>(),
                    expected,
                    "{key}"
                );
            }
            let weights = frame
                .get_column("weights")?
                .list()?
                .get_as_series(0)
                .unwrap();
            assert_eq!(weights.i64()?.no_null_iter().collect::<Vec<_>>(), [2, 4]);
            assert_eq!(runner.provenance()[0].inputs["paths"].len(), 4);
            Ok(())
        }

        #[test]
        fn read_nodes_and_their_labels_without_unwinding() -> Result<()> {
            let runner = run(gql_return!(walk();
                names=gql_map(gql_nodes("p"),|n|gql_field(gql_properties_expr(n),"name")),
                labels=gql_map(gql_nodes("p"),|n|gql_head(gql_labels_expr(n))),
                keys=gql_map(gql_nodes("p"),|n|gql_join(gql_keys_expr(n),lit(","))),
                ids=gql_map(gql_nodes("p"),gql_id_expr)
            ))?;
            for (key, expected) in [
                ("names", ["alpha", "beta", "alpha"]),
                ("labels", ["Item"; 3]),
                ("keys", ["name"; 3]),
                ("ids", ["a", "b", "a"]),
            ] {
                let values = runner
                    .results()
                    .unwrap()
                    .get_column(key)?
                    .list()?
                    .get_as_series(0)
                    .unwrap();
                assert_eq!(
                    values.str()?.no_null_iter().collect::<Vec<_>>(),
                    expected,
                    "{key}"
                );
            }
            Ok(())
        }

        #[test]
        fn filter_local_links_and_read_an_outer_path_in_the_inner_body() -> Result<()> {
            let heavy = gql_map(gql_var("paths"), |p| {
                let links = gql_filter(gql_relationships_expr(p.clone()), |r| {
                    gql_property_expr(r, "weight").gt(lit(2i64))
                });
                gql_map(links, |r| gql_id_expr(r).alias("id"))
            });
            let origins = gql_map(gql_var("paths"), |p| {
                gql_map(gql_relationships_expr(p.clone()), |_| {
                    gql_id_expr(gql_head(gql_nodes_expr(p)))
                })
            });
            let runner = run(gql_return!(paths();heavy=heavy,origins=origins))?;
            for (key, expected) in [("heavy", vec!["4"]), ("origins", vec!["a", "a"])] {
                let values = runner
                    .results()
                    .unwrap()
                    .get_column(key)?
                    .list()?
                    .get_as_series(0)
                    .unwrap();
                assert_eq!(values.len(), 2);
                for i in 0..2 {
                    let list = values.list()?.get_as_series(i).unwrap();
                    assert_eq!(list.str()?.no_null_iter().collect::<Vec<_>>(), expected);
                }
            }
            Ok(())
        }

        #[test]
        fn empty_lists_still_validate_entity_origin_and_kind() -> Result<()> {
            use gds::collections::dataframe::record;
            let empty = matching(node("a"), []).named_path("p");
            let edges = gql_relationships("p");
            for expr in [
                gql_map(edges.clone(), gql_labels_expr),
                gql_map(gql_nodes("p"), gql_type_expr),
                gql_map(edges.clone(), |e| {
                    gql_id_expr(record(vec![gql_field(e, "id").alias("id")]))
                }),
                gql_id_expr(edges.clone()),
                gql_id_expr(gql_var("p")),
            ] {
                let query = gql_return!(empty.clone(); invalid=expr);
                assert!(BaseFrame::match_pattern(&query, &items()?.sources()).is_err());
            }
            let runner = run(
                gql_return!(empty; ids=gql_map(edges.clone(),gql_id_expr),missing=gql_type_expr(gql_head(edges))),
            )?;
            let frame = runner.results().unwrap();
            assert_eq!(frame.get_column("missing")?.null_count(), 3);
            assert!(frame
                .get_column("ids")?
                .list()?
                .get_as_series(0)
                .unwrap()
                .is_empty());
            Ok(())
        }

        #[test]
        fn nullable_links_keep_their_positions_during_conversion_and_key_lookup() -> Result<()> {
            use gds::collections::dataset::dsl::functions::graph::{gql_case, gql_to_integer};
            let edges = gql_map(gql_relationships("p"), |r| {
                gql_case(gql_property_expr(r.clone(), "weight").gt(lit(2i64)), r).end()
            });
            let rows = gql_with!(walk();edges=edges);
            let runner = run(gql_return!(rows;
                ids=gql_map(gql_var("edges"),|r|gql_to_integer(gql_id_expr(r))),
                weights=gql_map(gql_var("edges"),|r|gql_property_expr(r,"weight")),
                keys=gql_map(gql_var("edges"),|r|gql_head(gql_keys_expr(r)))
            ))?;
            let frame = runner.results().unwrap();
            for (i, values) in [[None, Some(4)], [Some(4), None]].into_iter().enumerate() {
                for key in ["ids", "weights"] {
                    let list = frame.get_column(key)?.list()?.get_as_series(i).unwrap();
                    assert_eq!(list.i64()?.iter().collect::<Vec<_>>(), values);
                }
                let keys = frame.get_column("keys")?.list()?.get_as_series(i).unwrap();
                assert_eq!(
                    keys.str()?.iter().collect::<Vec<_>>(),
                    values.map(|id| id.map(|_| "weight"))
                );
            }
            Ok(())
        }

        #[test]
        fn a_missing_property_and_a_missing_node_have_different_keys() -> Result<()> {
            use gds::collections::dataframe::pl::{NamedFrom, Series};
            let nodes = tbl_def!((id:["a","b"]),(label:["Item","Item"]))?;
            let mut nodes = nodes.dataframe().clone();
            nodes.with_column(Series::new("name".into(), [Some("alpha"), None]).into())?;
            let links = tbl_def!((id:["3"]),(source:["a"]),(target:["b"]),(kind:["USES"]))?;
            let graph = KnowledgeGraph::new(nodes.into(), links)?;
            let rows = matching(node("a"), [outgoing("r", node("b"))]).named_path("p");
            let query = gql_return!(rows; keys=gql_map(gql_nodes("p"),gql_keys_expr),
                names=gql_map(gql_nodes("p"),|n|gql_property_expr(n,"name")),
                missing=gql_keys_expr(gql_head(gql_filter(gql_nodes("p"),|_|lit(false))))
            );
            let mut runner =
                Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
            runner.run()?;
            let frame = runner.results().unwrap();
            let keys = frame.get_column("keys")?.list()?.get_as_series(0).unwrap();
            assert_eq!(
                keys.list()?.get_as_series(0).unwrap().str()?.get(0),
                Some("name")
            );
            assert!(keys.list()?.get_as_series(1).unwrap().is_empty());
            assert_eq!(frame.get_column("missing")?.null_count(), 1);
            let names = frame.get_column("names")?.list()?.get_as_series(0).unwrap();
            assert_eq!(
                names.str()?.iter().collect::<Vec<_>>(),
                [Some("alpha"), None]
            );
            let base = runner.base().unwrap();
            assert!(GDSPlan::from_bytes(&base.path().plan().to_bytes()?)?
                .collect_frame()?
                .equals(base.dataframe()));
            Ok(())
        }
    }

    mod endpoint_projections {
        use super::*;
        use gds::collections::dataset::dsl::functions::graph::{
            cypher, gql_end_node_expr, gql_head, gql_id_expr, gql_labels_expr, gql_last, gql_map,
            gql_property_expr, gql_relationships_expr, gql_start_node_expr,
        };

        #[test]
        fn return_hops_read_stored_source_and_target_inside_the_projection() -> Result<()> {
            let rows = collected::paths(Reducer::CollectDistinct);
            let last = |p| gql_last(gql_relationships_expr(p));
            let runner = run(gql_return!(rows;
                sources=gql_map(gql_var("paths"), |p| gql_id_expr(gql_start_node_expr(last(p)))),
                targets=gql_map(gql_var("paths"), |p| gql_property_expr(gql_end_node_expr(last(p)), "name")),
                visits=gql_map(gql_var("paths"), |p| gql_id_expr(gql_field(last(p), "startNode"))),
                labels=gql_map(gql_var("paths"), |p| gql_head(gql_labels_expr(gql_start_node_expr(last(p)))))
            ))?;
            let frame = runner.results().unwrap();
            for (name, expected) in [
                ("sources", "a"),
                ("targets", "beta"),
                ("visits", "b"),
                ("labels", "Item"),
            ] {
                let values = frame.get_column(name)?.list()?.get_as_series(0).unwrap();
                assert_eq!(
                    values.str()?.no_null_iter().collect::<Vec<_>>(),
                    [expected; 2],
                    "{name}"
                );
            }
            assert_eq!(runner.provenance()[0].inputs["paths"].len(), 4);
            Ok(())
        }

        #[test]
        fn projected_endpoint_nodes_support_unwind_equality_and_grouping() -> Result<()> {
            let rows = gql_with!(walk(); origins=gql_map(gql_relationships("p"),gql_start_node_expr),
                dest=gql_end_node_expr(gql_last(gql_relationships("p"))));
            let rows = rows.unwind(gql_var("origins"), "origin");
            let rows = rows.where_expr(cypher::equals(gql_var("origin"), gql_head(gql_nodes("p"))));
            let runner = run(
                gql_return!(rows; first=gql_col("origin","name"),last=gql_col("dest","name"),
                    origins=Reducer::CountDistinct.on(gql_var("origin")),visits=gql_count_rows()
                ),
            )?;
            let frame = runner.results().unwrap();
            assert_eq!(frame.height(), 1);
            assert_eq!(frame.get_column("first")?.str()?.get(0), Some("alpha"));
            assert_eq!(frame.get_column("last")?.str()?.get(0), Some("beta"));
            assert_eq!(frame.get_column("origins")?.u32()?.get(0), Some(1));
            assert_eq!(frame.get_column("visits")?.u32()?.get(0), Some(4));
            Ok(())
        }

        #[test]
        fn missing_links_yield_null_endpoints_and_copies_are_rejected() -> Result<()> {
            use gds::collections::dataframe::record;
            let rows = matching(node("a"), []).named_path("p");
            let edge = gql_head(gql_relationships("p"));
            let runner = run(gql_return!(rows.clone();
                src=gql_id_expr(gql_start_node_expr(edge.clone())),
                dst=gql_property_expr(gql_end_node_expr(edge.clone()),"name")
            ))?;
            for name in ["src", "dst"] {
                assert_eq!(runner.results().unwrap().get_column(name)?.null_count(), 3);
            }
            let copy = record(vec![
                gql_field(edge.clone(), "startNode").alias("startNode"),
                gql_field(edge, "endNode").alias("endNode"),
            ]);
            for bad in [
                gql_start_node_expr(gql_head(gql_nodes("p"))),
                gql_end_node_expr(copy.clone()),
                gql_id_expr(gql_field(copy, "startNode")),
                gql_start_node_expr(gql_relationships("p")),
            ] {
                let query = gql_return!(rows.clone(); invalid=bad);
                assert!(BaseFrame::match_pattern(&query, &items()?.sources()).is_err());
            }
            Ok(())
        }

        #[test]
        fn endpoint_comparison_distinguishes_the_forward_and_reverse_visits() -> Result<()> {
            let forward = gql_map(gql_relationships("p"), |e| {
                cypher::equals(gql_start_node_expr(e.clone()), gql_field(e, "startNode"))
            });
            let runner = run(gql_return!(walk(); forward=forward))?;
            let frame = runner.results().unwrap();
            for row in 0..2 {
                let values = frame
                    .get_column("forward")?
                    .list()?
                    .get_as_series(row)
                    .unwrap();
                assert_eq!(
                    values.bool()?.no_null_iter().collect::<Vec<_>>(),
                    [true, false]
                );
            }
            Ok(())
        }
    }

    mod weights {
        use super::*;
        use gds::collections::{
            dataframe::GDSExpr,
            dataset::dsl::functions::graph::{
                gql_map, gql_property_or_null_expr, gql_relationships_expr, gql_sum, gql_sum_where,
            },
        };

        fn weight(edge: GDSExpr) -> GDSExpr {
            gql_property_or_null_expr(edge, "weight")
        }

        fn totals(rows: AstNode) -> AstNode {
            gql_return!(rows;
                total=gql_map(gql_var("paths"), |p| gql_sum(gql_relationships_expr(p), weight)),
                heavy=gql_map(gql_var("paths"), |p| {
                    gql_sum_where(gql_relationships_expr(p), |e| weight(e).gt(lit(2i64)), weight)
                })
            )
        }

        fn check_totals(runner: &Runner, total: i64, heavy: i64) -> Result<()> {
            let frame = runner.results().unwrap();
            assert_eq!(frame.height(), 1);
            for (name, expected) in [("total", total), ("heavy", heavy)] {
                let list = frame.get_column(name)?.list()?.get_as_series(0).unwrap();
                assert_eq!(
                    list.i64()?.iter().collect::<Vec<_>>(),
                    [Some(expected); 2],
                    "{name}"
                );
            }
            assert_eq!(runner.provenance()[0].inputs["paths"].len(), 4);
            Ok(())
        }

        #[test]
        fn sum_each_distinct_path_after_repeated_visits() -> Result<()> {
            let runner = run(totals(collected::paths(Reducer::CollectDistinct)))?;
            check_totals(&runner, 6, 4)
        }

        #[test]
        fn zero_hops_and_filtering_out_every_link_both_sum_to_zero() -> Result<()> {
            let zero = matching(node("a"), []).named_path("p");
            let runner = run(gql_return!(zero; total=gql_sum(gql_relationships("p"), weight)))?;
            let frame = runner.results().unwrap();
            assert_eq!(
                frame.get_column("total")?.i64()?.iter().collect::<Vec<_>>(),
                [Some(0); 3]
            );

            let runner = run(
                gql_return!(walk(); total=gql_sum_where(gql_relationships("p"),
                |e|weight(e).gt(lit(9i64)),weight)),
            )?;
            let frame = runner.results().unwrap();
            assert_eq!(
                frame.get_column("total")?.i64()?.iter().collect::<Vec<_>>(),
                [Some(0); 2]
            );
            Ok(())
        }

        pub(super) fn with_weights(weights: Option<[Option<i64>; 2]>) -> Result<GraphSources> {
            use gds::collections::dataframe::pl::{NamedFrom, Series};
            let nodes = tbl_def!((id:["a","b"]),(label:["Item","Item"]))?;
            let links = tbl_def!(
                (id:["3","4"]), (source:["a","a"]),
                (target:["b","b"]), (kind:["USES","USES"]),
            )?;
            let mut links = links.dataframe().clone();
            if let Some(weights) = weights {
                links.with_column(Series::new("weight".into(), weights).into())?;
            }
            Ok(KnowledgeGraph::new(nodes, links.into())?.sources())
        }

        #[test]
        fn sparse_weights_contribute_only_present_values_in_either_order() -> Result<()> {
            for (weights, expected) in [([None, Some(4)], 4), ([None, None], 0)] {
                let query = totals(collected::paths(Reducer::CollectDistinct));
                check_totals(
                    &run_with(query, with_weights(Some(weights))?)?,
                    expected,
                    expected,
                )?;
            }
            Ok(())
        }

        #[test]
        fn paths_without_a_weight_column() -> Result<()> {
            let query = totals(collected::paths(Reducer::CollectDistinct));
            check_totals(&run_with(query, with_weights(None)?)?, 0, 0)?;
            let zero = matching(node("a"), []).named_path("p");
            let query = gql_return!(zero; weights=gql_map(gql_relationships("p"),weight));
            let runner = run_with(query, with_weights(None)?)?;
            let values = runner.results().unwrap().get_column("weights")?;
            assert!(values.list()?.get_as_series(0).unwrap().is_empty());
            Ok(())
        }

        #[test]
        fn flow_sum_distinguishes_a_skipped_optional_path_from_zero_hops() -> Result<()> {
            use gds::collections::dataset::dsl::functions::graph::gql_case;
            let rows = matching(node("a"), []).named_path("zero").optional_path(
                "p",
                node("a"),
                [outgoing("r", node("b")).fixed()],
            );
            let links = gql_relationships("p");
            let runner = run(gql_return!(rows;
                total=gql_case(links.clone().is_not_null(),gql_sum(links,weight)).end(),
                empty=gql_sum(gql_relationships("zero"),weight)
            ))?;
            let frame = runner.results().unwrap();
            assert_eq!(
                frame.get_column("total")?.i64()?.iter().collect::<Vec<_>>(),
                [Some(2), Some(4), None, None]
            );
            assert_eq!(
                frame.get_column("empty")?.i64()?.iter().collect::<Vec<_>>(),
                [Some(0); 4]
            );
            Ok(())
        }

        #[test]
        fn optional_misses_need_an_explicit_empty_route_for_a_zero_total() -> Result<()> {
            use gds::collections::dataframe::coalesce;
            let rows = matching(node("a"), []).named_path("zero").optional_path(
                "p",
                node("a"),
                [outgoing("r", node("b")).fixed()],
            );
            let direct = gql_return!(rows.clone(); total=gql_sum(gql_relationships("p"),weight));
            let error = BaseFrame::match_pattern(&direct, &items()?.sources())
                .err()
                .expect("a missing Path has a null list");
            assert!(
                error.to_string().contains("invalid null list for sum"),
                "{error}"
            );
            let links = coalesce(&[gql_relationships("p"), gql_relationships("zero")]);
            let runner = run(gql_return!(rows; total=gql_sum(links,weight)))?;
            let frame = runner.results().unwrap();
            assert_eq!(
                frame.get_column("total")?.i64()?.iter().collect::<Vec<_>>(),
                [Some(2), Some(4), Some(0), Some(0)]
            );
            Ok(())
        }

        #[test]
        fn nullable_properties_preserve_positions_and_respect_entity_boundaries() -> Result<()> {
            use gds::collections::{
                dataframe::record, dataset::dsl::functions::graph::gql_property_expr,
            };
            let runner = run(gql_return!(walk();
                hidden=gql_map(gql_relationships("p"),|e|gql_property_or_null_expr(e,"startNode")),
                missing=gql_map(gql_nodes("p"),|n|gql_property_or_null_expr(n,"weight")),
                names=gql_map(gql_nodes("p"),|n|gql_property_or_null_expr(n,"name"))
            ))?;
            let frame = runner.results().unwrap();
            for (name, len) in [("hidden", 2), ("missing", 3)] {
                let values = frame.get_column(name)?.list()?.get_as_series(0).unwrap();
                assert_eq!((values.len(), values.null_count()), (len, len));
            }
            let names = frame.get_column("names")?.list()?.get_as_series(0).unwrap();
            assert_eq!(
                names.str()?.no_null_iter().collect::<Vec<_>>(),
                ["alpha", "beta", "alpha"]
            );
            for invalid in [
                gql_map(gql_nodes("p"), |n| gql_property_expr(n, "weight")),
                gql_map(gql_relationships("p"), |e| {
                    weight(record(vec![gql_field(e, "id").alias("id")]))
                }),
            ] {
                assert!(BaseFrame::match_pattern(
                    &gql_return!(walk(); bad=invalid),
                    &items()?.sources()
                )
                .is_err());
            }
            Ok(())
        }
    }

    mod quantifiers {
        use super::*;
        use gds::collections::{
            dataframe::GDSExpr,
            dataset::dsl::functions::graph::{
                cypher, gql_all, gql_any, gql_filter, gql_head, gql_id_expr, gql_map, gql_none,
                gql_property_or_null_expr, gql_relationships_expr, gql_single,
            },
        };

        fn heavy(edge: GDSExpr) -> GDSExpr {
            gql_property_or_null_expr(edge, "weight").gt(lit(2i64))
        }

        #[test]
        fn flow_predicates_stop_at_the_first_visited_node() -> Result<()> {
            use gds::collections::dataset::dsl::functions::graph::{gql_case, gql_to_integer};
            let query = gql_return!(walk();
                hit=gql_any(gql_nodes("p"), |n| {
                    let key=gql_id_expr(n);
                    let text=gql_case(key.eq(lit("a")),lit("1")).otherwise(lit("bad"));
                    gql_to_integer(text).gt(lit(0i64))
                })
            );
            let runner = run(query)?;
            assert_eq!(
                runner
                    .results()
                    .unwrap()
                    .get_column("hit")?
                    .bool()?
                    .iter()
                    .collect::<Vec<_>>(),
                [Some(true); 2]
            );
            Ok(())
        }

        #[test]
        fn each_distinct_path_has_one_heavy_link_in_either_order() -> Result<()> {
            let rows = collected::paths(Reducer::CollectDistinct);
            let runner = run(gql_return!(rows;
                some=gql_map(gql_var("paths"), |p| gql_any(gql_relationships_expr(p), heavy)),
                every=gql_map(gql_var("paths"), |p| gql_all(gql_relationships_expr(p), heavy)),
                none=gql_map(gql_var("paths"), |p| gql_none(gql_relationships_expr(p), heavy)),
                one=gql_map(gql_var("paths"), |p| gql_single(gql_relationships_expr(p), heavy))
            ))?;
            let frame = runner.results().unwrap();
            assert_eq!(frame.height(), 1);
            for (name, expected) in [
                ("some", true),
                ("every", false),
                ("none", false),
                ("one", true),
            ] {
                let values = frame.get_column(name)?.list()?.get_as_series(0).unwrap();
                assert_eq!(
                    values.bool()?.iter().collect::<Vec<_>>(),
                    [Some(expected); 2],
                    "{name}"
                );
            }
            assert_eq!(runner.provenance()[0].inputs["paths"].len(), 4);
            Ok(())
        }

        fn predicates(rows: AstNode) -> AstNode {
            let links = gql_relationships("p");
            gql_return!(rows;
                some=gql_any(links.clone(), heavy),
                every=gql_all(links.clone(), heavy),
                none=gql_none(links.clone(), heavy),
                one=gql_single(links.clone(), heavy),
                cy_some=cypher::any(links.clone(), heavy),
                cy_every=cypher::all(links.clone(), heavy),
                cy_none=cypher::none(links.clone(), heavy),
                cy_one=cypher::single(links, heavy)
            )
        }

        type Answers = [Option<bool>; 4];
        const T: Option<bool> = Some(true);
        const F: Option<bool> = Some(false);
        const U: Option<bool> = None;

        fn check(runner: &Runner, row: usize, flow: Answers, cypher: Answers) -> Result<()> {
            let frame = runner.results().unwrap();
            assert!(row < frame.height());
            for (prefix, expected) in [("", flow), ("cy_", cypher)] {
                for (name, value) in ["some", "every", "none", "one"].into_iter().zip(expected) {
                    let key = format!("{prefix}{name}");
                    assert_eq!(
                        frame.get_column(&key)?.bool()?.get(row),
                        value,
                        "{key} on row {row}"
                    );
                }
            }
            Ok(())
        }

        #[test]
        fn missing_weights_are_nonmatches_or_unknowns_until_decided() -> Result<()> {
            // any, all, none, single
            for (weights, flow, cypher) in [
                (Some([None, Some(4)]), [T, F, F, T], [T, U, F, U]),
                (Some([None, Some(2)]), [F, F, T, F], [U, F, U, U]),
                (None, [F, F, T, F], [U; 4]),
                (Some([Some(4), Some(4)]), [T, T, F, F], [T, T, F, F]),
            ] {
                let runner = run_with(predicates(walk()), weights::with_weights(weights)?)?;
                assert_eq!(runner.results().unwrap().height(), 2);
                for i in 0..2 {
                    check(&runner, i, flow, cypher)?;
                }
            }
            Ok(())
        }

        #[test]
        fn empty_routes_and_optional_misses_have_distinct_truth_values() -> Result<()> {
            let empty = [F, T, T, F];
            let zero = matching(node("a"), []).named_path("p");
            let runner = run(predicates(zero))?;
            assert_eq!(runner.results().unwrap().height(), 3);
            for i in 0..3 {
                check(&runner, i, empty, empty)?;
            }
            let rows = matching(node("a"), []).optional_path(
                "p",
                node("a"),
                [outgoing("r", node("b")).fixed()],
            );
            let runner = run(predicates(rows))?;
            assert_eq!(runner.results().unwrap().height(), 4);
            check(&runner, 0, [F, F, T, F], [F, F, T, F])?;
            check(&runner, 1, [T, T, F, T], [T, T, F, T])?;
            for i in 2..4 {
                check(&runner, i, empty, [U; 4])?;
            }
            Ok(())
        }

        #[test]
        fn single_in_where_accepts_only_true_and_counts_visits() -> Result<()> {
            let rows = |test| gql_return!(walk().where_expr(test); path=gql_var("p"));
            for (test, count) in [
                (gql_single(gql_relationships("p"), heavy), 2),
                (cypher::single(gql_relationships("p"), heavy), 0),
            ] {
                let runner = run_with(rows(test), weights::with_weights(Some([None, Some(4)]))?)?;
                assert_eq!(runner.results().unwrap().height(), count);
            }
            for (name, count) in [("alpha", 0), ("beta", 2)] {
                let once = gql_single(gql_nodes("p"), |n| {
                    gql_property_or_null_expr(n, "name").eq(lit(name))
                });
                assert_eq!(run(rows(once))?.results().unwrap().height(), count);
            }
            Ok(())
        }

        #[test]
        fn quantifying_links_within_paths_differs_from_counting_qualifying_paths() -> Result<()> {
            let rows = collected::paths(Reducer::CollectDistinct);
            let paths = gql_var("paths");
            let runner = run(gql_return!(rows;
                covered=gql_all(paths.clone(), |p| gql_single(gql_relationships_expr(p),heavy)),
                unique_path=gql_single(paths, |p| gql_any(gql_relationships_expr(p),heavy))
            ))?;
            let frame = runner.results().unwrap();
            assert_eq!(frame.get_column("covered")?.bool()?.get(0), T);
            assert_eq!(frame.get_column("unique_path")?.bool()?.get(0), F);
            Ok(())
        }

        #[test]
        fn an_inner_predicate_compares_each_link_to_its_own_first_hop() -> Result<()> {
            let paths = gql_var("paths");
            let first = |p| gql_head(gql_relationships_expr(p));
            let beats_first = |p: GDSExpr| {
                let threshold = gql_property_or_null_expr(first(p.clone()), "weight");
                gql_single(gql_relationships_expr(p), |e| {
                    gql_property_or_null_expr(e, "weight").gt(threshold)
                })
            };
            let selected = gql_filter(paths.clone(), beats_first);
            let rows = collected::paths(Reducer::CollectDistinct);
            let runner = run(gql_return!(rows;
                beats=gql_map(paths,beats_first),
                first=gql_map(selected,|p|gql_id_expr(first(p)))
            ))?;
            let frame = runner.results().unwrap();
            let beats = frame.get_column("beats")?.list()?.get_as_series(0).unwrap();
            assert_eq!(beats.bool()?.iter().collect::<Vec<_>>(), [T, F]);
            let ids = frame.get_column("first")?.list()?.get_as_series(0).unwrap();
            assert_eq!(ids.str()?.iter().collect::<Vec<_>>(), [Some("3")]);
            Ok(())
        }
    }

    #[test]
    fn path_predicate_sums_feed_all_six_group_reducers() -> Result<()> {
        use gds::collections::dataset::dsl::functions::graph::{
            gql_head, gql_property_expr, gql_sum, gql_sum_where,
        };

        let links = gql_relationships("p");
        let weight = |e| gql_property_expr(e, "weight");
        let first = weight(gql_head(links.clone()));
        let costs = [
            (gql_sum(links.clone(), weight), [6, 6]),
            (
                gql_sum_where(links.clone(), |e| weight(e).gt(lit(2i64)), weight),
                [4, 4],
            ),
            (
                gql_sum_where(links, |e| weight(e).gt(first), weight),
                [4, 0],
            ),
        ];
        for (cost, expected) in costs {
            // The inner sum reduces a list. Only the outer sum groups rows.
            let direct = run(gql_return!(walk(); total=Reducer::Sum.on(cost.clone())))?;
            let rows = gql_with!(walk(); cost=cost);
            let runner = run(gql_return!(rows;
                paths=gql_count(gql_var("cost")),
                total=Reducer::Sum.on(gql_var("cost")),
                mean=Reducer::Avg.on(gql_var("cost")),
                low=Reducer::Min.on(gql_var("cost")),
                high=Reducer::Max.on(gql_var("cost")),
                costs=Reducer::Collect.on(gql_var("cost"))
            ))?;
            let frame = runner.results().unwrap();
            let total = expected[0] + expected[1];
            assert_eq!(frame.height(), 1);
            assert_eq!(frame.get_column("paths")?.u32()?.get(0), Some(2));
            assert_eq!(frame.get_column("total")?.i64()?.get(0), Some(total));
            assert!(frame
                .column("total")?
                .equals(&direct.results().unwrap().column("total")?));
            assert_eq!(
                frame.get_column("mean")?.f64()?.get(0),
                Some(total as f64 / 2.0)
            );
            assert_eq!(
                frame.get_column("low")?.i64()?.get(0),
                expected.iter().min().copied()
            );
            assert_eq!(
                frame.get_column("high")?.i64()?.get(0),
                expected.iter().max().copied()
            );
            let list = frame.get_column("costs")?.list()?.get_as_series(0).unwrap();
            assert_eq!(list.i64()?.iter().collect::<Vec<_>>(), expected.map(Some));
            let trace = runner.trace_row(0)?;
            let inputs = trace["total"].inputs.unwrap().i64()?;
            assert_eq!(inputs.iter().collect::<Vec<_>>(), expected.map(Some));
        }
        Ok(())
    }

    #[test]
    fn flow_comprehension_preserves_selected_links_across_with_and_unwind() -> Result<()> {
        use gds::collections::dataset::dsl::functions::graph::gql_comprehension;
        let heavy = gql_comprehension(
            gql_relationships("p"),
            |e| gql_field(e, "weight").gt(lit(2i64)),
            |e| e,
        );
        let rows = gql_with!(walk(); only heavy=heavy).unwind(gql_var("heavy"), "e");
        let runner =
            run(gql_return!(rows; id=gql_id("e"),kind=gql_type("e"),weight=gql_col("e","weight")))?;
        let frame = runner.results().unwrap();
        assert_eq!(
            frame.get_column("id")?.str()?.iter().collect::<Vec<_>>(),
            [Some("4"); 2]
        );
        assert_eq!(
            frame.get_column("kind")?.str()?.iter().collect::<Vec<_>>(),
            [Some("USES"); 2]
        );
        assert_eq!(
            frame
                .get_column("weight")?
                .i64()?
                .iter()
                .collect::<Vec<_>>(),
            [Some(4); 2]
        );
        Ok(())
    }

    mod operator_review {
        use super::*;
        use gds::collections::dataset::dsl::functions::graph::{
            cypher, gql_and, gql_end_node, gql_entity, gql_equals, gql_modulo, gql_same_entity,
            gql_start_node, gql_to_string,
        };

        #[test]
        fn renamed_entities_keep_graph_identity_properties_and_stored_direction() -> Result<()> {
            let rows = gql_with!(walk();only item=gql_entity("a"), edge=gql_entity("s"), other=gql_entity("r"));
            let query = gql_return!(rows.clone();
                name=gql_col("item","name"),edge_id=gql_id("edge"),kind=gql_type("edge"),
                weight=gql_col("edge","weight"),same=gql_same_entity("edge","other"),
                other_equal=gql_equals(gql_var("edge"),gql_var("other")),
                source=gql_field(gql_start_node("edge"),"name"),
                target=gql_field(gql_end_node("edge"),"name"),
                is_source=cypher::equals(gql_var("item"),gql_start_node("edge"))
            );
            let runner = run(query)?;
            let frame = runner.results().unwrap();
            for (name, want) in [
                ("name", ["alpha"; 2]),
                ("edge_id", ["4", "3"]),
                ("kind", ["USES"; 2]),
                ("source", ["alpha"; 2]),
                ("target", ["beta"; 2]),
            ] {
                assert_eq!(
                    frame
                        .get_column(name)?
                        .str()?
                        .no_null_iter()
                        .collect::<Vec<_>>(),
                    want,
                    "{name}"
                );
            }
            for (name, want) in [("same", false), ("other_equal", false), ("is_source", true)] {
                assert_eq!(
                    frame.get_column(name)?.bool()?.iter().collect::<Vec<_>>(),
                    [Some(want); 2],
                    "{name}"
                );
            }
            assert_eq!(
                frame
                    .get_column("weight")?
                    .i64()?
                    .iter()
                    .collect::<Vec<_>>(),
                [Some(4), Some(2)]
            );
            let trace = runner.trace_row(0)?;
            assert_eq!(trace["weight"].bindings[0].reference.alias, "s");
            assert_eq!(trace["name"].bindings[0].reference.alias, "a");
            assert!(run(gql_return!(rows; old=gql_id("s"))).is_err());
            Ok(())
        }

        #[test]
        fn optional_alias_is_a_null_entity_on_a_miss() -> Result<()> {
            let rows = matching(node("a"), []).optional_path(
                "p",
                node("a"),
                [outgoing("r", node("b")).fixed()],
            );
            let projected = gql_with!(rows;only item=gql_entity("b"),edge=gql_entity("r"));
            let runner = run(gql_return!(projected;
                id=gql_id("item"),kind=gql_type("edge"),
                flow=gql_equals(gql_var("edge"),gql_var("edge")),
                c9=cypher::equals(gql_var("edge"),gql_var("edge"))
            ))?;
            let frame = runner.results().unwrap();
            assert_eq!(
                frame.get_column("id")?.str()?.iter().collect::<Vec<_>>(),
                [Some("b"), Some("b"), None, None]
            );
            assert_eq!(frame.get_column("kind")?.null_count(), 2);
            assert_eq!(
                frame.get_column("flow")?.bool()?.iter().collect::<Vec<_>>(),
                [Some(true); 4]
            );
            assert_eq!(
                frame.get_column("c9")?.bool()?.iter().collect::<Vec<_>>(),
                [Some(true), Some(true), None, None]
            );
            Ok(())
        }

        #[test]
        fn nested_count_and_collect_keep_the_outer_threshold_and_local_aliases() -> Result<()> {
            let outer = gql_with!(matching(node("a"),[]); threshold=lit(2i64), degree=lit(99i64));
            let back = matching(node("b"), [incoming("s", node("src"))]).where_expr(gql_and(
                cypher::gt(gql_col("s", "weight"), gql_var("threshold")),
                gql_modulo(gql_col("s", "weight"), lit(2i64)).eq(lit(0.0f64)),
            ));
            let first = matching(node("a"), [outgoing("r", node("b"))]).with_count(back, "degree");
            let rows = outer.with_collect(first, gql_var("degree"), "counts");
            let runner = run(
                gql_return!(rows.clone(); counts=gql_to_string(gql_var("counts")),original=gql_var("degree")),
            )?;
            let frame = runner.results().unwrap();
            assert_eq!(
                frame
                    .get_column("counts")?
                    .str()?
                    .iter()
                    .collect::<Vec<_>>(),
                [Some("[1,1]"), Some("[]"), Some("[]")]
            );
            assert_eq!(frame.get_column("original")?.get(0)?.to_string(), "99");
            assert_eq!(runner.provenance()[0].subqueries[0].witnesses.len(), 2);
            assert!(run(gql_return!(rows; escaped=gql_id("src"))).is_err());
            Ok(())
        }
    }
}
