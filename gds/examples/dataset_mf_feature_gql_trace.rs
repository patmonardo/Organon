//! Which Features read the character count? Trace a MetaFrame through nested GQL.
//! Kernel. Check the returned dependencies against the realized Feature graph.
//! cargo run -p gds --example dataset_mf_feature_gql_trace
use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::{
    base_frame::{
        compute::{BindingOperation, Runner},
        gql_ir::AstNode,
        source_provider::{SourceArguments, SourceValue},
        statement::Statement,
        statement_source::StatementSourceProvider,
        virtual_statement::VirtualStatement,
    },
    core::frame::ConceptDriver,
    dsl::functions::graph::{gql_arg, gql_col, matching, node, outgoing},
    feature::{Feature, FeatureFrames},
    meta_frame::MetaFrame,
    model::{ModelId, ModelKind, ModelSpec, ModelView},
    plan::{EvalMode, JudgmentInput, Plan, PlanEnv},
    Dataset,
};
use gds::{gql_return, tbl_def};
use std::sync::{Arc, Mutex};

fn definition(statement: Statement) -> Arc<Mutex<VirtualStatement>> {
    let mut definition = VirtualStatement::default();
    definition.set_statement(Some(statement));
    Arc::new(Mutex::new(definition))
}

fn load(name: &str) -> AstNode {
    AstNode::LoadBinding {
        name: name.into(),
        variable: "row".into(),
    }
}

fn arguments(exclude: &str) -> SourceArguments {
    [("exclude".into(), SourceValue::String(exclude.into()))].into()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = Dataset::new(tbl_def!((text: ["café", "judgment", "language"]))?);
    let meta = MetaFrame::build(
        ModelSpec {
            id: ModelId("example.feature-trace".into()),
            kind: ModelKind::FeatureModel,
            input: ModelView::Tokens,
            output: ModelView::Features,
            description: None,
        },
        None,
        vec![
            JudgmentInput::contingent(Feature::additive("chars", col("text").str().len_chars())),
            JudgmentInput::contingent(Feature::additive("long", col("chars").gt(lit(7u32)))),
            JudgmentInput::contingent(Feature::additive("short", col("chars").lt(lit(5u32)))),
        ],
        Plan::from_dataset(input).named("word-lengths"),
    )?;
    let stage = meta.materialize(&PlanEnv::new(), EvalMode::Fit)?;
    let table = stage.appearance().table();
    println!("Realized MetaFrame\n{}", table.dataframe());
    println!("Character counts\n{:?}", table.get_column("chars")?);

    let frames = FeatureFrames::from_materialization(&stage).frames()?;
    let sources = frames.graph_sources::<FeatureFrames>("dependencies")?;

    // Each execution derives two LET tables from the Feature Component.
    let features = gql_return!(matching(node("f").with_label("Feature"), []);
        f.id as id, f.name as name, f.status as status);
    let edges = gql_return!(matching(node("a"), [outgoing("r", node("b")).with_type("DEPENDS_ON")]);
        r.id as id, r.source as source, r.target as target, r.kind as kind);
    let operations = [
        BindingOperation::bind("features", Statement::new(features, sources.clone())),
        BindingOperation::bind("dependencies", Statement::new(edges, sources.clone())),
    ];

    // The providers read the run's LET values. Only the Link query uses the argument.
    let features =
        gql_return!(load("features"); row.id as id, row.name as name, row.status as decision);
    let selected =
        load("dependencies").where_expr(gql_col("row", "source").neq(gql_arg("exclude")));
    let edges = gql_return!(selected; row.id as id, row.source as source, row.target as target, row.kind as kind);
    let nodes = StatementSourceProvider::for_node(
        definition(Statement::new(features, sources.clone())),
        Some("Feature".into()),
    );
    let links = StatementSourceProvider::for_link(
        definition(Statement::new(edges, sources.clone())),
        Some("DEPENDS_ON".into()),
    );

    let reads = matching(
        node("reader").with_label("Feature"),
        [
            outgoing("r", node("input").with_property("name", lit("chars")))
                .with_type("DEPENDS_ON"),
        ],
    );
    let query = gql_return!(reads; reader.name as reader, r.kind as relation,
        input.name as input, reader.decision as decision);
    let statement = Statement::new(query, sources)
        .with_node_provider(Arc::new(nodes))
        .with_link_provider(Arc::new(links));
    // chars provides the input and never reads itself, so both readers appear.
    let mut runner = Runner::program(operations, statement, Some(arguments("chars")));
    println!("Which Features read the character count?");
    let mut readers = Vec::new();
    let count = runner.run_with_row_sink(|row| {
        println!("{}", row.dataframe());
        readers.push(row.get_column("reader")?.str()?.get(0).unwrap().to_owned());
        Ok(())
    })?;
    readers.sort();
    assert_eq!(readers, ["long", "short"]);
    assert!(runner.results().is_none());
    let stats = runner.source_stats();
    println!(
        "{count} dependency rows from {} provider scans",
        stats.scans
    );
    let replay = runner.plan().unwrap().lazy().collect()?;
    println!("Replay over the captured provider tables\n{replay}");
    assert_eq!(replay.height(), count);

    // A separate collected run retains the evidence behind every RETURN cell.
    println!("\nRuntime provenance for the decision and relationship columns");
    let mut traced = runner.with_provenance();
    traced.run()?;
    assert_eq!(traced.provenance().len(), count);
    assert_eq!(traced.source_stats().scans, 2);
    for (i, cells) in traced.lineage()?.rows.iter().enumerate() {
        let decision = &cells["decision"].bindings[0];
        let origin = decision.trace_source()?.expect("inner Feature query");
        let loaded = &origin.bindings[0];
        let original = loaded.trace_source()?.expect("Feature LET query");
        let status = &original.bindings[0];
        let feature = status.binding;
        let relation = &cells["relation"].bindings[0];
        let dependency = relation.trace_source()?.expect("inner Link query");
        let link_origin = dependency.bindings[0]
            .trace_source()?
            .expect("dependency LET query");
        let edge = link_origin.bindings[0].binding;
        assert_eq!(feature.id, decision.binding.id);
        assert_eq!(edge.id, relation.binding.id);
        println!(
            "Row {i} reads {}.{} through {} from {}.{}",
            decision.reference.alias,
            decision.reference.property,
            loaded.binding.data_source.as_deref().unwrap(),
            status.reference.alias,
            status.reference.property
        );
        println!(
            "{}",
            feature
                .record
                .select_columns(&["id", "status"])?
                .dataframe()
        );
        println!("The inner Link query supplied this dependency");
        println!(
            "{}",
            edge.record
                .select_columns(&["id", "source", "kind", "target"])?
                .dataframe()
        );
    }
    println!("\nRepeat the same pipeline with a new exclusion on each run");
    for (exclude, expected) in [("short", "long"), ("long", "short")] {
        traced.set_args(Some(arguments(exclude)));
        traced.run()?;
        let result = traced.results().unwrap();
        println!("Excluding {exclude}\n{}", result.dataframe());
        assert_eq!(result.row_count(), 1);
        assert_eq!(result.get_column("reader")?.str()?.get(0), Some(expected));
        let link = &traced.provenance()[0].links[0];
        assert_eq!(link.path, [expected, "chars"]);
        let source = &link.source.as_ref().unwrap().data_sources[0];
        assert_eq!(source.data_source.as_deref(), Some("let://dependencies"));
        assert_eq!(source.source.as_ref().unwrap().links[0].id, link.id);
    }
    Ok(())
}
