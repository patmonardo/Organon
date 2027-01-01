//! When does a computed middle warrant the judgment "this is Judgment"?
//! cargo run --locked -p gds --example dataset_bf_ground
use gds::collections::dataframe::{col, lit, when};
use gds::collections::dataset::{
    base_frame::api::{gql_return, matching, node, outgoing, BaseFrame, GraphSources},
    core::{idea::OCULUS, taxonomy::Taxonomy, ConceptDriver, Grounded},
    corpus::Corpus,
    feature::FeatureFrames,
    language::{Structure, StructureError},
    meta_frame::{MetaFrame, MetaFrameMaterialization},
    parse_featstruct,
    plan::RefusalReason,
    Feature, JudgmentInput, MeaningSchema, ModelSpec, Plan, Rows, Table,
};
use std::collections::{BTreeMap, BTreeSet};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> Result<()> {
    let graph = OCULUS.concept_graph()?;
    let input = observations(&graph.sources())?;
    // Each actual question in the Oculus is a document, keyed by its moment.
    let documents = Rows::of_base("oculus", "questions", &input);
    let corpus = Corpus::from_keyed_texts(documents.text_pairs("fileid", "text")?)?;
    let meta = model()?;
    let stage = meta.process(&input)?;
    let center = examine(&stage, &corpus)?;

    // Keep the same Model, Plan and dependency graph in both experiments.
    // Withhold one column, then supply a contrary observation at the center.
    let partial = BaseFrame::of(input.dataframe().drop(&["before"], true)?);
    missing_condition(&meta.process(&partial)?)?;
    let changed = when(col("fileid").eq(lit(center.clone())))
        .then(lit("Concept"))
        .otherwise(col("moment"))
        .alias("moment");
    let contrary = BaseFrame::collect_link(input.node().with_properties(vec![changed]))?;
    disagreement(&meta.process(&contrary)?, &corpus, &center)
}

// Each axis in the complete declaration consists of directed lines of three.
// A null neighbor means an endpoint. An absent column means we never supplied
// that direction of observation.
fn observations(graph: &GraphSources) -> Result<BaseFrame> {
    let query = gql_return!(matching(node("m").with_label("Moment"), []);
        m.id as id, m.name as moment, m.coordinate as coordinate, m.question as text);
    let nodes = BaseFrame::match_pattern(&query, graph)?;
    let rows = Rows::of_base("oculus", "moments", &nodes);
    let ids = rows.text("id")?;
    let mut table = Table::new("moments")
        .text("fileid", &ids)
        .text("text", rows.text("text")?)
        .text("moment", rows.text("moment")?)
        .text("coordinate", rows.text("coordinate")?);
    for axis in ["MOMENT_AXIS", "FRAME_AXIS", "COMPONENT_AXIS"] {
        let pattern = matching(node("a"), [outgoing("r", node("b")).with_type(axis)]);
        let links =
            BaseFrame::match_pattern(&gql_return!(pattern; a.id as source, b.id as target), graph)?;
        let mut before = BTreeMap::new();
        let mut after = BTreeMap::new();
        for (a, b) in Rows::of_base("oculus", axis, &links).text_pairs("source", "target")? {
            assert!(before.insert(b.clone(), a.clone()).is_none());
            assert!(after.insert(a, b).is_none());
        }
        if axis == "MOMENT_AXIS" {
            table = table
                .opt_text(
                    "before",
                    ids.iter().map(|id| before.get(id).cloned()).collect(),
                )
                .opt_text(
                    "after",
                    ids.iter().map(|id| after.get(id).cloned()).collect(),
                );
        } else {
            table = table.bool(
                axis,
                ids.iter()
                    .map(|id| before.contains_key(id) && after.contains_key(id))
                    .collect(),
            );
        }
    }
    Ok(table.build_base()?)
}

fn model() -> Result<MetaFrame> {
    let taxonomy = Taxonomy::from_edges(
        ["Concept", "Judgment", "Syllogism"].map(|name| (name.into(), "Moment".into())),
    )?;
    let form = MeaningSchema::new()
        .with_taxonomy(taxonomy)
        .sort("moment", "Moment");
    let mark = parse_featstruct("[moment=Judgment]").map_err(|e| e.message().to_owned())?;

    // The expression sees only the two relations. The Form reads the
    // independent declaration. Author the consequence first so that Plan
    // has to discover the order from the Features themselves.
    let row = |name, expression| {
        JudgmentInput::contingent(Feature::additive(name, expression)).of_each_row()
    };
    let center = row(
        "is_center",
        col("is_judgment")
            .and(col("FRAME_AXIS"))
            .and(col("COMPONENT_AXIS")),
    );
    let middle = Feature::additive("is_judgment", col("has_before").and(col("has_after")));
    let proposals = vec![
        center,
        JudgmentInput::required(middle, mark).of_each_row(),
        row("has_before", col("before").is_not_null()),
        row("has_after", col("after").is_not_null()),
    ];
    Ok(MetaFrame::build(
        ModelSpec::features("moments"),
        None,
        proposals,
        Plan::from_var("moments"),
    )?
    .with_schema(form))
}

fn examine(stage: &MetaFrameMaterialization, corpus: &Corpus) -> Result<String> {
    // The same Feature occurs as reader and provider. DEPENDS_ON points
    // from the reader to its provider, opposite the order of production.
    let frames = FeatureFrames::from_materialization(stage).frames()?;
    let pattern = matching(
        node("result"),
        [
            outgoing("r", node("middle")).with_type("DEPENDS_ON"),
            outgoing("s", node("input")).with_type("DEPENDS_ON"),
        ],
    );
    let query = gql_return!(pattern; input.name as provider, middle.name as feature, result.name as consumer);
    let paths = frames.query::<FeatureFrames>("dependencies", query, None)?;
    let rows = Rows::of_base("feature", "dependencies", &paths);
    let features = rows.text("feature")?;
    let consumers = rows.text("consumer")?;
    assert_eq!(features, ["is_judgment"; 2]);
    assert_eq!(consumers, ["is_center"; 2]);
    let providers: BTreeSet<_> = rows.text("provider")?.into_iter().collect();
    assert_eq!(
        providers,
        BTreeSet::from(["has_before".to_string(), "has_after".to_string()])
    );
    println!(
        "{} -> {} -> {}",
        providers.into_iter().collect::<Vec<_>>().join(" + "),
        features[0],
        consumers[0]
    );

    let reflection = stage.reflect_feature(&features[0])?;
    let warrant = reflection.ground();
    let structure = Structure::from_feature(corpus, stage, &warrant.judgment.feature)?;
    let witnessed = structure.feature_judgment().ok_or("missing judgment")?;
    let rows = Rows::of("moments", "appearance", stage.appearance().table());
    let centers = rows.bool("is_center")?;
    let mut judgments = 0;
    let mut found = Vec::new();
    for (i, (id, coordinate)) in rows
        .text_pairs("fileid", "coordinate")?
        .into_iter()
        .enumerate()
    {
        let answer = reflection.singular(i)?.ok_or("untested moment")?;
        assert_eq!(witnessed.values[&id], Some(answer.to_string()));
        judgments += usize::from(answer);
        if centers[i] {
            assert!(answer);
            found.push((id, coordinate));
        }
    }
    assert_eq!((rows.len(), judgments, found.len()), (27, 9, 1));
    let (id, coordinate) = found.pop().unwrap();
    assert_eq!(coordinate, "UUU");
    println!(
        "Complete graph    {judgments} Judgments among {} moments. Center {coordinate} ({id}).",
        rows.len()
    );
    Ok(id)
}

fn missing_condition(stage: &MetaFrameMaterialization) -> Result<()> {
    let admission = stage.admission();
    assert!(admission.is_admitted("has_after"));
    for (name, reason) in [
        ("has_before", RefusalReason::Unrealizable),
        ("is_judgment", RefusalReason::DependsOnRefused),
        ("is_center", RefusalReason::DependsOnRefused),
    ] {
        let refusal = admission
            .refused()
            .iter()
            .find(|r| r.feature == name)
            .ok_or("missing refusal")?;
        assert_eq!(refusal.reason, reason);
        assert!(stage.appearance().table().get_column(name).is_err());
        println!("Missing column    {name}  {}", reason.as_str());
    }
    Ok(())
}

fn disagreement(stage: &MetaFrameMaterialization, corpus: &Corpus, center: &str) -> Result<()> {
    let warrant = stage.judgment_warrant("is_judgment")?;
    let evaluation = warrant.judgment.evaluation.as_ref().map_err(Clone::clone)?;
    let [dispute] = evaluation.disagreements.as_slice() else {
        return Err("expected exactly one disagreement".into());
    };
    let rows = Rows::of("moments", "counterexample", stage.appearance().table());
    assert_eq!(rows.text("fileid")?[dispute.row], center);
    assert!(rows.bool("is_center")?[dispute.row]);
    assert!(dispute.column_says && !dispute.form_says);
    assert!(matches!(
        Structure::from_feature(corpus, stage, "is_judgment"),
        Err(StructureError::Reflection(_, ground)) if ground == dispute.ground
    ));
    println!("Relabeled center  {}", dispute.ground);
    println!("The center still computes. Language refuses the disputed judgment.");
    Ok(())
}
