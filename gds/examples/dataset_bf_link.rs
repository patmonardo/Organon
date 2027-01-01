//! One determination, from a Link through a Language Module and back to the Oculus.
//! cargo run --locked -p gds --example dataset_bf_link
use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::{
    base_frame::api::{
        gql_col, gql_return, matching, node, outgoing, BaseFrame, KnowledgeGraph, Link,
    },
    core::{frame::ConceptDriver, idea::OCULUS, taxonomy::Taxonomy},
    corpus::Corpus,
    directory,
    language::{Language, Structure},
    link::object::LinkColumn,
    logic_frame::LogicFrame,
    meta_frame::{MetaFrame, MetaFrameMaterialization},
    parse_featstruct, Dataset, Feature, JudgmentInput, MeaningSchema, ModelSpec, Plan, Rows,
};
use std::{collections::BTreeMap, error::Error};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn main() -> Result<()> {
    let live = declarations()?;
    let graph = OCULUS.concept_graph()?;
    let first = crossing(&graph, "link")?;
    let next = crossing(&graph, "feature")?;
    assert_eq!((first.row_count(), next.row_count()), (3, 3));

    let marked = determine(&first)?;
    let reopened = Link::from_frames(&marked.link().frames()?)?;
    let feature = reopened.as_feature()?;
    assert_eq!(feature.read_columns(), ["moment"]);
    let stage = judge(&next, feature)?;
    trace(&graph, &marked, &stage)?;
    let (predicate, witness) = inspect(&next, stage)?;
    center(&live, &graph, &predicate, &witness)
}

// The live Directory describes the tables the three Drivers declare.
// No stage has yet supplied a value for any of these fields.
fn declarations() -> Result<BaseFrame> {
    let live = directory::live(&directory::build()?)?;
    for (owner, field) in [
        ("BaseFrame/link/properties", "id"),
        ("MetaFrame/feature/features", "status"),
        ("LogicFrame/language/structure_values", "witness"),
    ] {
        let types = directory::field_types(&live, field)?;
        let table = types.filter(col("path").eq(lit(format!("/schemas/{owner}"))))?;
        let rows = Rows::of_base("directory", "field_types", &table);
        let types = rows.text("dtype")?;
        assert_eq!(types, ["str"]);
        println!("{owner}.{field}  {}", types[0]);
    }
    Ok(live)
}

// Read one crossing of the Frame axis. Each relationship carries the
// source moment. The other endpoint is an independent check on the result.
fn crossing(graph: &KnowledgeGraph, component: &str) -> Result<BaseFrame> {
    let path = matching(
        node("a")
            .with_label("Moment")
            .with_property("component", lit(component.to_owned())),
        [outgoing("r", node("b").with_label("Moment")).with_type("FRAME_AXIS")],
    );
    let query = gql_return!(path; r.id as id, a.id as source, b.id as target,
        r.kind as kind, a.name as moment, b.name as destination,
        r.id as fileid, a.name as text);
    Ok(BaseFrame::match_pattern(&query, &graph.sources())?)
}

// Author the expression once. Its Path determines the first three rows.
fn determine(first: &BaseFrame) -> Result<BaseFrame> {
    let link = first
        .node()
        .with_properties(vec![col("moment").eq(lit("Judgment")).alias("is_judgment")]);
    let marked = BaseFrame::collect_link(link)?;
    assert!(marked
        .path()
        .collect()?
        .dataframe()
        .equals(marked.dataframe()));
    let first_rows = Rows::of_base("link", "first", &marked);
    for (target, answer) in first_rows
        .text("target")?
        .iter()
        .zip(first_rows.bool("is_judgment")?)
    {
        assert_eq!(answer, target == "mf/feature/moment/Judgment");
    }
    Ok(marked)
}

// Apply the same rule in batches and through a Model over the next Links.
fn judge(next: &BaseFrame, feature: Feature) -> Result<MetaFrameMaterialization> {
    let links = LinkColumn::from_dataframe(next.dataframe().clone())?;
    let stream = links.property_stream(2).with_feature(&feature);
    let mut observed = Vec::new();
    for batch in stream.iter() {
        let batch = batch?;
        let ids = batch.column("id")?.str()?;
        let marks = batch.column("is_judgment")?.bool()?;
        for (id, mark) in ids.iter().zip(marks.iter()) {
            observed.push((id.ok_or("missing Link id")?.to_owned(), mark));
        }
    }

    // A Form supplies the claim to check. It was never inferred from the
    // expression or from the frequency of positive rows.
    let taxonomy = Taxonomy::from_edges(
        ["Concept", "Judgment", "Syllogism"].map(|m| (m.into(), "Moment".into())),
    )?;
    let form = MeaningSchema::new()
        .with_taxonomy(taxonomy)
        .sort("moment", "Moment");
    let mark = parse_featstruct("[moment=Judgment]").map_err(|e| e.message().to_owned())?;
    let proposal = JudgmentInput::required(feature, mark).of_each_row();
    let stage = MetaFrame::build(
        ModelSpec::features("moments"),
        None,
        vec![proposal],
        Plan::from_var("links"),
    )?
    .with_schema(form)
    .process(next)?;
    let reflection = stage.reflect_feature("is_judgment")?;
    let rows = Rows::of("link", "second", stage.appearance().table());
    assert_eq!(observed.len(), rows.len());
    for (i, (id, destination)) in rows
        .text_pairs("id", "destination")?
        .into_iter()
        .enumerate()
    {
        let answer = reflection.singular(i)?;
        assert_eq!(observed[i], (id, answer));
        assert_eq!(answer, Some(destination == "Judgment"));
    }
    Ok(stage)
}

// Query the subgraph containing both sets of marked Links.
fn trace(
    graph: &KnowledgeGraph,
    marked: &BaseFrame,
    stage: &MetaFrameMaterialization,
) -> Result<()> {
    let links = marked.dataframe().vstack(stage.appearance().table())?;
    let marked_graph = KnowledgeGraph::new(graph.nodes().clone(), links)?;
    let path = matching(
        node("a"),
        [
            outgoing("r", node("b")).with_type("FRAME_AXIS"),
            outgoing("s", node("c")).with_type("FRAME_AXIS"),
        ],
    )
    .where_expr(gql_col("r", "is_judgment").and(gql_col("s", "is_judgment")));
    let query = gql_return!(path; a.id as first, b.id as middle, c.id as last);
    let result = BaseFrame::match_pattern(&query, &marked_graph.sources())?;
    let path = Rows::of_base("link", "path", &result);
    path.one()?;
    let route = [
        path.text("first")?[0].clone(),
        path.text("middle")?[0].clone(),
        path.text("last")?[0].clone(),
    ];
    assert_eq!(
        route,
        [
            "bf/link/moment/Judgment",
            "mf/feature/moment/Judgment",
            "lf/language/moment/Judgment"
        ]
    );
    println!("{}", route.join(" -> "));
    Ok(())
}

// Ask the actual MetaFrame which Feature was admitted. Use its answer to
// inspect Language's witnesses in the LogicFrame containing that same stage.
fn inspect(input: &BaseFrame, stage: MetaFrameMaterialization) -> Result<(Feature, String)> {
    let query = gql_return!(matching(node("mf").with_label("MetaFrame"), [
        outgoing("r", node("f").with_label("Feature")).with_type("HAS_FEATURE"),
    ]); f.name as feature, f.status as status);
    let features = BaseFrame::match_pattern(&query, &stage.stage_sources()?)?;
    let admitted = features.filter(col("status").eq(lit("admitted")))?;
    let names = Rows::of_base("link", "admitted", &admitted).text("feature")?;
    assert_eq!(names, ["is_judgment"]);

    // Each relationship is one document. Its moment name is the text.
    let rows = Rows::of_base("link", "documents", input);
    let corpus = Corpus::from_keyed_texts(rows.text_pairs("fileid", "text")?)?
        .revise(&Dataset::new(input.dataframe().clone()))?;
    let structure = Structure::from_feature(&corpus, &stage, &names[0])?;
    let module = structure.module("moments").ok_or("missing witnesses")?;
    let form = stage.meta_frame().schema().ok_or("missing Form")?.clone();
    let frame =
        LogicFrame::from_materialization(corpus, stage, Language::from_modules(vec![module]))?;
    let query = gql_return!(matching(node("m").with_label("LanguageModule"), [
        outgoing("r", node("j")).with_type("HAS_JUDGMENT"),
        outgoing("s", node("v")).with_type("HAS_VALUE"),
        outgoing("t", node("w")).with_type("HAS_WITNESS"),
    ]); j.feature as feature, v.value as answer, v.document as document, w.key as witness);
    let values = BaseFrame::match_pattern(&query, &frame.stage_sources()?)?;
    let answers = Rows::of_base("link", "answers", &values);
    assert_eq!(answers.len(), 3);
    assert_eq!(answers.text("document")?, answers.text("witness")?);
    let positive = values.filter(
        col("feature")
            .eq(lit(names[0].clone()))
            .and(col("answer").eq(lit("true"))),
    )?;
    let ids = Rows::of_base("link", "positive", &positive).text("document")?;
    assert_eq!(ids, ["mf/feature/moment/Judgment/FRAME_AXIS"]);
    println!(
        "MetaFrame admitted {}. LogicFrame witnessed {}.",
        names[0], ids[0]
    );
    // Recover the mark from the module itself. Check its three witnesses
    // against the Form before using it to judge previously unseen moments.
    let [module] = frame.language().modules() else {
        return Err("expected one moment module".into());
    };
    let origin = module.structure().ok_or("missing module origin")?;
    let predicate = origin.as_feature(frame.corpus(), &form, "marked")?;
    Ok((predicate.feature, ids[0].clone()))
}

// A center lies between two neighbors on every axis. Find it from the
// directed Links alone, then ask what the returned Feature says about it.
fn center(
    live: &BaseFrame,
    graph: &KnowledgeGraph,
    predicate: &Feature,
    witness: &str,
) -> Result<()> {
    let sources = graph.sources();
    let moments = gql_return!(matching(node("m").with_label("Moment"), []);
        m.id as id, m.coordinate as coordinate, m.name as moment);
    let marked = Link::match_pattern(&moments, &sources)?.with_feature(predicate)?;
    let axes = ["FRAME_AXIS", "COMPONENT_AXIS", "MOMENT_AXIS"];
    let virtual_graph = directory::graph_sources(
        live,
        ("/schemas/BaseFrame/node/properties", marked.graph_nodes()?),
        (
            "/schemas/BaseFrame/link/properties",
            sources.links.of_types(&axes),
        ),
    )?;

    // Read the predicate for every moment, including the eight corners
    // that cannot appear as the middle of any line.
    let query = gql_return!(matching(node("n"), []); n.id as id, n.marked as marked);
    let all = BaseFrame::match_pattern(&query, &virtual_graph)?;
    let moments = Rows::of_base("oculus", "moments", &all);
    assert_eq!(moments.len(), 27);

    // A turn between two different axes does not establish a middle.
    let straight = matching(
        node("a"),
        [outgoing("r", node("b")), outgoing("s", node("c"))],
    )
    .where_expr(gql_col("r", "kind").eq(gql_col("s", "kind")));
    let query = gql_return!(straight; a.id as first, b.id as middle, c.id as last,
        b.coordinate as coordinate, r.kind as axis, s.id as edge);
    let lines = BaseFrame::match_pattern(&query, &virtual_graph)?;
    let rows = Rows::of_base("oculus", "lines", &lines);
    let mut middles = BTreeMap::<String, BTreeMap<String, usize>>::new();
    for (i, (middle, axis)) in rows.text_pairs("middle", "axis")?.into_iter().enumerate() {
        assert!(middles.entry(middle).or_default().insert(axis, i).is_none());
    }
    // Two independent readings of Judgment. The Module knows the sort.
    // The graph knows only which moments have neighbors on both sides.
    let marks = moments.bool("marked")?;
    for (id, marked) in moments.text("id")?.iter().zip(&marks) {
        let between = middles
            .get(id)
            .is_some_and(|m| m.contains_key("MOMENT_AXIS"));
        assert_eq!(*marked, between, "disagreement at {id}");
    }
    let judgments = marks.iter().filter(|&&mark| mark).count();
    assert_eq!(judgments, 9);
    let mut centers = middles
        .iter()
        .filter(|(_, lines)| lines.len() == axes.len());
    let (middle, through) = centers.next().ok_or("no common middle")?;
    assert!(centers.next().is_none());
    let frame_row = through["FRAME_AXIS"];
    let coordinate = &rows.text("coordinate")?[frame_row];
    assert_eq!(coordinate, "UUU");
    assert_eq!(rows.text("edge")?[frame_row], witness);
    let endpoints = rows.text_pairs("first", "last")?;
    println!(
        "{} moments, {judgments} Judgments, one common middle at {coordinate}.",
        moments.len()
    );
    for axis in axes {
        let (first, last) = &endpoints[through[axis]];
        println!("{axis:14} {first} -> {middle} -> {last}");
    }
    Ok(())
}
