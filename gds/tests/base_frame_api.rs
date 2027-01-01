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
