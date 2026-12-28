//! Kernel curation of Directory declarations. Read one graph on stdin.
//! The judgment concerns name binding. Execution of a Widget is a different observation.
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use gds::collections::dataframe::{col, lit, table::TableBuilder, when};
use gds::collections::dataset::{
    base_frame::api::{matching, node, outgoing, KnowledgeGraph, Statement},
    core::{Dataset, FrameFolder, FrameObject},
    corpus::Corpus,
    language::Language,
    logic::Logic,
    logic_frame::LogicFrame,
    model::{ModelId, ModelKind, ModelSpec, ModelView},
    oculus::OculusHandle,
    plan::{EvalMode, Plan, PlanEnv},
};
use gds::{gql_return, meta_frame};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Deserialize, Serialize)]
struct Entry {
    id: String,
    label: String,
    key: String,
    detail: String,
    href: String,
}

#[derive(Deserialize, Serialize)]
struct Link {
    id: String,
    source: String,
    target: String,
    kind: String,
    declared: String,
    event: String,
}

#[derive(Deserialize)]
struct Directory {
    nodes: Vec<Entry>,
    links: Vec<Link>,
}

fn curate(directory: Directory, save: Option<&Path>) -> Result<Value> {
    let Directory { nodes, links } = directory;
    let entries: BTreeMap<_, _> = nodes.iter().map(|n| (n.id.as_str(), n)).collect();
    let root = entries.get("/").ok_or("missing Directory root")?;
    if root.label != "Directory" || nodes.len() < 2 || entries.len() != nodes.len() {
        return Err("invalid Directory".into());
    }
    let mut owned = BTreeSet::new();
    let mut documents = Vec::new();
    for link in &links {
        let from = entries.get(link.source.as_str()).ok_or("missing source")?;
        let to = entries
            .get(link.target.as_str())
            .ok_or("missing destination")?;
        let valid = match link.kind.as_str() {
            "CONTAINS" => {
                let compatible = match to.label.as_str() {
                    // Only Directory entries can nest recursively. Each step
                    // adds one path segment, so a detached cycle cannot own itself.
                    "Directory" | "Application" => {
                        from.label == "Directory"
                            && (to.label != "Application" || from.id != root.id)
                            && to.id.rsplit_once('/').is_some_and(|(parent, name)| {
                                !name.is_empty() && parent == from.id.trim_end_matches('/')
                            })
                    }
                    "Frame" => from.id == "/collections" && from.label == "Directory",
                    "Operation" => matches!(from.label.as_str(), "Frame" | "Component"),
                    "Component" => matches!(from.label.as_str(), "Frame" | "Plugin"),
                    "Plugin" => from.label == "Application",
                    "Method" => matches!(from.label.as_str(), "Application" | "Plugin"),
                    "Widget" | "Action" | "MVC" => from.label == "Plugin",
                    _ => false,
                };
                compatible && owned.insert(&to.id)
            }
            "RELATED" => from.label == "Widget" && to.label == "Method",
            "HANDLES" => from.label == "Widget" && to.label == "Action",
            "LOCAL" => from.label == "Widget" && from.id == to.id,
            _ => false,
        };
        if !valid {
            return Err(format!("invalid relation {}", link.id).into());
        }
        // Keep the declaration and both resolved endpoints as a single Corpus witness.
        documents.push(serde_json::to_string(&(from, link, to))?);
    }
    if owned.len() + 1 != nodes.len() {
        return Err("every entry below the Directory root needs exactly one owner".into());
    }
    let corpus = Corpus::from_texts(&documents)?;
    let fileids: Vec<_> = corpus
        .document_texts()?
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    let field = |get: fn(&Entry) -> &str| nodes.iter().map(get).collect::<Vec<_>>();
    let edge = |get: fn(&Link) -> &str| links.iter().map(get).collect::<Vec<_>>();
    let names = TableBuilder::new()
        .with_str_column("id", &field(|n| &n.id))
        .with_str_column("label", &field(|n| &n.label))
        .with_str_column("key", &field(|n| &n.key))
        .with_str_column("detail", &field(|n| &n.detail))
        .with_str_column("href", &field(|n| &n.href))
        .build()?;
    let relations = TableBuilder::new()
        .with_str_column("id", &edge(|r| &r.id))
        .with_str_column("source", &edge(|r| &r.source))
        .with_str_column("target", &edge(|r| &r.target))
        .with_str_column("kind", &edge(|r| &r.kind))
        .with_str_column("declared", &edge(|r| &r.declared))
        .with_str_column("event", &edge(|r| &r.event))
        .with_string_column("fileid", &fileids)
        .with_string_column("text", &documents)
        .build()?;
    let mut dataset = Dataset::named("pinakes", names);
    dataset.insert_artifact("links", relations, Default::default());
    let graph = KnowledgeGraph::new(
        dataset.table().clone(),
        dataset.artifact("links").unwrap().table().clone(),
    )?;
    let eye = OculusHandle::new();
    let query = gql_return!(matching(node("s"), [outgoing("r", node("t"))]);
        s.id as origin, s.key as sender, r.id as binding, r.kind as relation,
        r.declared as declared, r.event as event, t.id as destination, t.key as receiver,
        r.fileid as fileid, r.text as text);
    let base = eye.gql(&Statement::new(query, graph.sources()), None, None)?;
    if base.row_count() != links.len() {
        return Err("GQL lost a binding".into());
    }
    let corpus = corpus.revise(&Dataset::new(base.dataframe().clone()))?;
    let meta = meta_frame! {
        model: ModelSpec {
            id: ModelId("pinakes".into()), kind: ModelKind::FeatureModel,
            input: ModelView::Graph, output: ModelView::Features, description: None,
        },
        features: {
            "resolved" => when(col("relation").eq(lit("CONTAINS")))
                .then(col("sender")).otherwise(col("receiver")),
            "agrees" => col("resolved").eq(col("declared")),
        },
        plan: Plan::from_base(base.clone()).named("resolve-names"),
    }?;
    let stage = eye.sml(&meta, &PlanEnv::new(), EvalMode::Fit)?;
    let appearance = stage.base();
    if !appearance
        .path()
        .collect()?
        .dataframe()
        .equals(appearance.dataframe())
    {
        return Err("Pinakes Path replay differed".into());
    }
    let mut logic = LogicFrame::from_materialization(corpus, stage.clone(), Language::new())?;
    let structure = logic.structure_from_feature("agrees")?;
    if !logic
        .admit_modules(vec![structure
            .module("pinakes")
            .ok_or("no name judgment")?])?
        .is_empty()
    {
        return Err("Logic refused the name judgment".into());
    }
    let interpretation = structure.interpret_unary("Agrees")?;
    let sentence = "all x.Agrees(x)";
    let all = Logic::satisfies_unary(&interpretation, sentence)?;
    let table = appearance.dataframe().dataframe();
    let column = |name: &str| table.column(name)?.str();
    let mut rows = Vec::new();
    for i in 0..appearance.row_count() {
        let value = |name: &str| -> Result<&str> {
            Ok(column(name)?.get(i).ok_or("missing binding value")?)
        };
        let id = value("fileid")?;
        let agrees = interpretation.judgment().values[id]
            .as_deref()
            .ok_or("undetermined name")?
            .parse::<bool>()?;
        rows.push(json!({
            "id":value("binding")?, "source":value("origin")?, "target":value("destination")?,
            "resolved":value("resolved")?, "agrees":agrees, "document":id,
            "witness":interpretation.selection().documents()[id],
        }));
    }
    let saved = if let Some(path) = save {
        let folder = FrameFolder::open(path)?;
        let index = folder.write_logic_frame(&logic)?;
        folder.verify()?;
        folder.read_lf(index)?;
        Some(index)
    } else {
        None
    };
    dataset.insert_frame("bindings", FrameObject::Base(base.into()))?;
    dataset.insert_frame("resolution", FrameObject::Meta(stage.into()))?;
    dataset.insert_frame("judgment", FrameObject::Logic(logic.into()))?;
    Ok(json!({
        "dataset":dataset.name(), "nodes":dataset.row_count(), "artifacts":dataset.artifacts().keys().collect::<Vec<_>>(),
        "sentence":sentence, "all":all, "rows":rows, "saved":saved,
        "stage":interpretation.judgment().stage_end, "replayed":true,
    }))
}

fn main() -> Result<()> {
    let directory = serde_json::from_reader(std::io::stdin().lock())?;
    let folder = std::env::args_os().nth(1);
    let result = curate(directory, folder.as_deref().map(Path::new))?;
    println!("{}", serde_json::to_string(&result)?);
    Ok(())
}
