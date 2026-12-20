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
