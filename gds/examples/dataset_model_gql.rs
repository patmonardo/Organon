//! Kernel lesson in conceptual validity. Can GQL follow the complex types
//! inside Model Form both in RAM and after a .frame round trip?
//! cargo run -p gds --example dataset_model_gql
use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::{
    core::{
        folder::FrameFolder,
        frame::{ConceptDriver, ConceptFrames},
        taxonomy::Taxonomy,
    },
    dsl::functions::graph::{incoming, matching, node, outgoing},
    model::{
        appropriateness::MeaningSchema, ModelFrames, ModelId, ModelKind, ModelSpec, ModelView,
    },
    plan::{EvalMode, Plan, PlanEnv},
    Dataset,
};
use gds::{gql_return, meta_frame, tbl_def};

fn main() -> Result<(), Box<dyn std::error::Error>> {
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
    let stage = meta.materialize(&PlanEnv::new(), EvalMode::Fit)?;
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
    let restored = ModelFrames::from_frames(&frames)?;
    println!("Restored Model: {}", restored.spec.id.0);
    println!("Restored Form: {:?}", restored.schema);
    println!("The adapter validates its persisted representation. GQL has not modified it.");
    println!("The graph projection creates in-memory query tables; no new files are written.");
    println!("core/folder now calls this same Model adapter when it saves a stage.");
    println!("\n6. Follow references between the complex declarations.");
    let live = follow_form(&frames)?;
    println!("\n7. Save the stage and ask the same questions of the reopened Model.");
    let dot = std::env::temp_dir().join(format!("organon-model-form-{}", uuid::Uuid::new_v4()));
    let slot = FrameFolder::open(&dot)?.write_stage(&stage)?;
    let folder = FrameFolder::open(&dot)?;
    folder.verify()?;
    let saved = folder.concept_frames::<ModelFrames>("mf", slot)?;
    let reopened = follow_form(&saved)?;
    println!("Same query results after reopening: {}", live == reopened);
    println!("Inspect the saved Model tables under {}", dot.display());
    Ok(())
}

fn follow_form(frames: &ConceptFrames) -> Result<[String; 2], Box<dyn std::error::Error>> {
    let query = gql_return!(matching(node("child").with_label("Sort"), [
        outgoing("parent", node("sort").with_label("Sort")).with_type("SUBTYPE_OF"),
        incoming("licensed", node("a").with_label("Attribute")).with_type("LICENSES_SORT"),
    ]); a.name as attribute, sort.name as licensed_sort, child.name as direct_subsort);
    let sorts = frames.query::<ModelFrames>("form", query, None)?;
    println!(
        "Which direct subsort lies below the sort licensed for category?\n{}",
        sorts.dataframe().dataframe()
    );
    let query = gql_return!(matching(node("r").with_label("Relation"), [
        outgoing("right", node("a").with_label("Attribute")).with_type("RIGHT_OPERAND"),
        incoming("owner", node("parent").with_label("Attribute")).with_type("HAS_ATTRIBUTE"),
    ]); r.kind as relation, parent.name as nested_form, a.name as operand);
    let operands = frames.query::<ModelFrames>("form", query, None)?;
    println!(
        "Which nested Form owns the right operand of the agreement?\n{}",
        operands.dataframe().dataframe()
    );
    Ok([sorts.fingerprint(), operands.fingerprint()])
}
