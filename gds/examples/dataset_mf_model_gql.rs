//! Kernel lesson in conceptual validity. Can GQL follow the complex types
//! inside Model Form both in RAM and after a .frame round trip?
//! cargo run -p gds --example dataset_mf_model_gql
//! cargo run -p gds --example dataset_mf_model_gql -- --fixture
use gds::collections::dataframe::{col, lit, pl::DataFrame, GDSDataFrame};
use gds::collections::dataset::{
    base_frame::gql_ir::AstNode,
    core::{
        folder::FrameFolder,
        frame::ConceptDriver,
        taxonomy::Taxonomy,
    },
    dsl::functions::graph::{incoming, matching, node, outgoing},
    model::{
        appropriateness::MeaningSchema, ModelFrames, ModelId, ModelKind, ModelSpec, ModelView,
    },
    path::{component::Path, pattern::Pattern, walk::PathWalk},
    plan::{EvalMode, Plan, PlanEnv},
    BaseFrame, Dataset,
};
use gds::{gql_return, meta_frame, tbl_def};
use std::{env, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args_os().skip(1);
    let output = match args.next().as_deref().and_then(|flag| flag.to_str()) {
        Some("--fixture") if args.len() == 0 => {
            let dot = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("fixtures/collections/dataset/dataset_model_gql");
            if !dot.join(".frame/frame.parquet").is_file() {
                return Err(format!("missing Model fixture at {}", dot.display()).into());
            }
            let folder = FrameFolder::open(&dot)?;
            folder.verify()?;
            follow_form(|query| Ok(folder.query_concept::<ModelFrames>("mf", 0, "form", query, None)?))?;
            inspect_saved_walk(&folder, 0)?;
            return Ok(());
        }
        Some("--save") if args.len() == 1 => PathBuf::from(args.next().expect("output directory")),
        None if args.len() == 0 => {
            env::temp_dir().join(format!("organon-model-form-{}", uuid::Uuid::new_v4()))
        }
        _ => return Err("usage: dataset_mf_model_gql [--fixture | --save <new-directory>]".into()),
    };
    fs::create_dir(&output)?;
    run(output)
}

fn run(dot: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    println!("1. A Model identifies a faculty and declares its input and output views.");
    println!("Its optional Form licenses attributes and meanings; Features supply operations.");
    println!("Here the Features count token characters and decide whether the count exceeds 7.\n");
    let source = Dataset::new(tbl_def!((token: ["concept", "judgment"]))?);
    let sorts = Taxonomy::from_edges(
        [("noun", "word"), ("proper_noun", "noun")]
            .map(|(child, parent)| (child.into(), parent.into())),
    )?;
    let form = MeaningSchema::new()
        .with_taxonomy(sorts)
        .sort("category", "noun")
        .atoms("token", ["concept", "judgment"])
        .number("chars")
        .flag("long")
        .node("expected", MeaningSchema::new().number("chars"))
        .agree("chars", "expected.chars");
    let meta = meta_frame! {
        model: ModelSpec {
            id: ModelId("example.token-analysis".into()), kind: ModelKind::FeatureModel,
            input: ModelView::Tokens, output: ModelView::Features,
            description: Some("Character counts and their licensed meanings".into()),
        },
        features: {
            "chars" => col("token").str().len_chars(),
            "long" => col("chars").gt(lit(7u32)),
        },
        plan: Plan::from_dataset(source),
    }?
    .with_schema(form);
    let mut stage = meta.materialize(&PlanEnv::new(), EvalMode::Fit)?;
    println!(
        "The Plan's actual result:\n{}",
        stage.appearance().table().dataframe()
    );

    println!("\n2. Model's adapter takes its own snapshot of this stage.");
    let component = ModelFrames::from_materialization(&stage);
    let frames = component.frames()?;
    for (name, base) in frames.bases() {
        println!("  {name}: {} row(s), in a BaseFrame", base.row_count());
    }
    println!("\nThese retain the spec, Form, seed, empirical seed evidence and resulting essence.");
    println!("The form graph below projects the spec and Form; the seed and evidence stay in their Frames.");

    println!("\n3. See the Form as Objects (Nodes) connected by Links.");
    let graph = ModelFrames::graph_sources(&frames, "form")?.collect_graph()?;
    println!(
        "Nodes:\n{}",
        graph
            .nodes()
            .select_columns(&["id", "label", "name", "kind"])?
            .dataframe()
    );
    println!(
        "Links:\n{}",
        graph
            .links()
            .select_columns(&["source", "kind", "target"])?
            .dataframe()
    );
    println!("Model and nested attributes own attributes through HAS_ATTRIBUTE.");
    println!("ALLOWS connects an attribute to each permitted atomic meaning or declared sort.");
    println!(
        "Number and flag attributes express open domains through kind, without enumerating values."
    );
    println!("A declared agreement is a Relation Object with left/right path properties.");

    println!("\n4. Query the existing Model through the shared Frame API.");
    println!("MATCH (m:Model) RETURN m.name, m.kind, m.input, m.output\n");
    let query = gql_return!(matching(node("m").with_label("Model"), []);
        m.name as model, m.kind as kind, m.input as input, m.output as output);
    println!(
        "{}",
        frames
            .query::<ModelFrames>("form", query, None)?
            .dataframe()
            .dataframe()
    );
    println!("\nMATCH (a:Attribute)-[:ALLOWS]->(v:Meaning) RETURN a.name, v.value\n");
    let query = gql_return!(matching(node("a").with_label("Attribute"), [
        outgoing("r", node("v").with_label("Meaning")).with_type("ALLOWS"),
    ]); a.name as attribute, v.value as permitted_meaning);
    println!(
        "{}",
        frames
            .query::<ModelFrames>("form", query, None)?
            .dataframe()
            .dataframe()
    );
    println!("\nMATCH (r:Relation) RETURN r.kind, r.left, r.right\n");
    let query = gql_return!(matching(node("r").with_label("Relation"), []);
        r.kind as constraint, r.left as left, r.right as right);
    println!(
        "{}",
        frames
            .query::<ModelFrames>("form", query, None)?
            .dataframe()
            .dataframe()
    );
    println!(
        "This reads a declared constraint; it does not prove that an observation satisfies it."
    );
    println!("expected.chars is optional here and no value was supplied for it.\n");

    println!("5. Reconstruct Model's Object container from the same Frames.");
    let restored = ModelFrames::from_frames(&frames)?.into_single()?;
    println!("Restored Model: {}", restored.spec.id.0);
    println!("Restored Form: {:?}", restored.schema);
    println!("The adapter validates its persisted representation. GQL has not modified it.");
    println!("The graph projection creates in-memory query tables; no new files are written.");
    println!("core/folder now calls this same Model adapter when it saves a stage.");
    println!("\n6. Follow references between the complex declarations.");
    let live = follow_form(|query| Ok(frames.query::<ModelFrames>("form", query, None)?))?;
    let model = stage.persistent_model();
    let mark = format!("{}/form", model.spec.id.0);
    let mut matcher = Path::from_graph(model.form_sources()?);
    let empty = BaseFrame::of(GDSDataFrame::new(DataFrame::empty()));
    let mut relation = empty.node().clone();
    relation.set_label("Relation");
    let mut operand = empty.link().clone();
    operand.set_type("RIGHT_OPERAND");
    let mut attribute = empty.node().clone();
    attribute.set_identity(Some(lit("attribute:expected.chars")));
    let mut pattern = Pattern::new();
    pattern.add_element(relation)?;
    pattern.add_element(operand)?;
    pattern.add_element(attribute)?;
    matcher.add_pattern(pattern);
    assert!(matcher.next_match()?);
    let walk = PathWalk::from_match("right-operand", &mark, &matcher.pattern_values()[0], None)?;
    assert!(!matcher.next_match()?);
    stage.add_path_walk(walk.clone())?;

    println!("\n7. Save the stage and ask the same questions of the reopened Model.");
    let slot = FrameFolder::open(&dot)?.write_stage(&stage)?;
    let folder = FrameFolder::open(&dot)?;
    folder.verify()?;
    let reopened = follow_form(|query| {
        Ok(folder.query_concept::<ModelFrames>("mf", slot, "form", query, None)?)
    })?;
    assert_eq!(live, reopened);
    println!("Same query results after reopening: true");
    assert_eq!(
        folder.read_base(slot)?.path().walks()["right-operand"],
        walk
    );
    inspect_saved_walk(&folder, slot)
}

fn inspect_saved_walk(folder: &FrameFolder, slot: usize) -> Result<(), Box<dyn std::error::Error>> {
    let base = folder.read_base(slot)?;
    let saved_walk = &base.path().walks()["right-operand"];
    let model = folder.read_model(slot)?;
    let mark = format!("{}/form", model.spec.id.0);
    let graph = model.form_sources()?.collect_graph()?;
    saved_walk.validate_in(&mark, &graph)?;
    let frames = folder.concept_frames::<Path>("bf", slot)?;
    let properties = frames.query::<Path>(
        "walks",
        gql_return!(matching(node("p").with_label("Path"), []);
            p.id as path, p.mark as mark, p.length as length),
        None,
    )?;
    println!(
        "\nbf/path/{slot:04}.properties.parquet queried through the walks view\n{}",
        properties.dataframe().dataframe()
    );
    let steps = frames.get("steps").ok_or("missing saved Path steps")?;
    println!("bf/path/{slot:04}.steps.parquet\n{}", steps.dataframe());
    println!("Resolve the saved Links against the Model Form:");
    for id in saved_walk
        .steps()
        .iter()
        .filter_map(|step| step.incoming_link_id.as_deref())
    {
        let link = graph.link(id)?.ok_or("missing Model Form Link")?;
        let kind = graph
            .links()
            .dataframe()
            .column("kind")?
            .str()?
            .get(link.row())
            .ok_or("missing Model Form Link kind")?;
        println!("  {} -[{kind}]-> {}", link.source(), link.target());
    }
    println!("Verified Dataset: {}", folder.path().display());
    Ok(())
}

fn follow_form(
    query_form: impl Fn(AstNode) -> Result<BaseFrame, Box<dyn std::error::Error>>,
) -> Result<[String; 2], Box<dyn std::error::Error>> {
    let query = gql_return!(matching(node("child").with_label("Sort"), [
        outgoing("parent", node("sort").with_label("Sort")).with_type("SUBTYPE_OF"),
        incoming("licensed", node("a").with_label("Attribute")).with_type("LICENSES_SORT"),
    ]); a.name as attribute, sort.name as licensed_sort, child.name as direct_subsort);
    let sorts = query_form(query)?;
    println!(
        "Which direct subsort lies below the sort licensed for category?\n{}",
        sorts.dataframe().dataframe()
    );
    let query = gql_return!(matching(node("r").with_label("Relation"), [
        outgoing("right", node("a").with_label("Attribute")).with_type("RIGHT_OPERAND"),
        incoming("owner", node("parent").with_label("Attribute")).with_type("HAS_ATTRIBUTE"),
    ]); r.kind as relation, parent.name as nested_form, a.name as operand);
    let operands = query_form(query)?;
    println!(
        "Which nested Form owns the right operand of the agreement?\n{}",
        operands.dataframe().dataframe()
    );
    Ok([sorts.fingerprint(), operands.fingerprint()])
}
