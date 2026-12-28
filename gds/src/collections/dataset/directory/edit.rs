//! Edit application declarations in the saved graph. Other Components and
//! numbered history stay in their own files.
use super::{Declarations, application_path, from_tables};
use crate::collections::dataset::core::{
    FrameError, FrameFolder, FrameFolderError, FrameSchema, Rows,
};
use std::collections::BTreeSet;

/// Add a new application schema to an existing Directory.
pub fn register(folder: &FrameFolder, schema: FrameSchema) -> Result<(), FrameFolderError> {
    edit(folder, schema, false)
}

/// Replace the fields of an existing application schema at the same path.
pub fn revise(folder: &FrameFolder, schema: FrameSchema) -> Result<(), FrameFolderError> {
    edit(folder, schema, true)
}

fn edit(folder: &FrameFolder, schema: FrameSchema, replace: bool) -> Result<(), FrameFolderError> {
    let path = application_path(&schema)?;
    let refuse = |reason: &str| FrameError::refused("Directory", format!("{path}: {reason}"));
    if matches!(schema.name(), "Directory" | "Schema" | "Field") {
        return Err(refuse("built-in declaration").into());
    }
    let base = folder.load_base()?;
    let node = Rows::of_base("Directory", "node", &base);
    let link = Rows::of(
        "Directory",
        "link",
        base.link()
            .column()
            .ok_or_else(|| refuse("missing Link properties"))?
            .dataframe(),
    );
    let bound = base
        .path()
        .graph_sources()
        .ok_or_else(|| refuse("missing graph"))?
        .collect_graph()
        .map_err(|e| refuse(&e.to_string()))?;
    if !bound.nodes().equals(node.frame())
        || !bound.links().equals(link.frame())
        || !base.path().patterns().patterns().is_empty()
        || !base.path().walks().is_empty()
        || base.path().optional_match()
    {
        return Err(refuse("expected the Directory Path over these Node and Link tables").into());
    }

    let ids = node.text("id")?;
    let labels = node.text("label")?;
    let forms = node.opt_text("form")?;
    if !(0..ids.len()).any(|i| ids[i] == "/schemas" && labels[i] == "Directory") {
        return Err(refuse("missing /schemas Directory").into());
    }
    match (replace, ids.iter().position(|id| id == &path)) {
        (false, Some(_)) => return Err(refuse("already registered").into()),
        (true, None) => return Err(refuse("unknown schema").into()),
        (true, Some(i)) if labels[i] != "Schema" || forms[i].as_deref() != Some("object") => {
            return Err(refuse("expected an application schema").into());
        }
        _ => {}
    }

    let sources = link.text("source")?;
    let kinds = link.text("kind")?;
    let targets = link.text("target")?;
    let declares =
        |i: usize| sources[i] == "/schemas" && kinds[i] == "DECLARES" && targets[i] == path;
    if replace && (0..link.len()).filter(|&i| declares(i)).count() != 1 {
        return Err(refuse("expected one declaration").into());
    }
    let has_field = |i: usize| sources[i] == path && kinds[i] == "HAS_FIELD";
    let fields: BTreeSet<_> = (0..link.len())
        .filter(|&i| has_field(i))
        .map(|i| &targets[i])
        .collect();
    let prefix = format!("{path}/");
    for field in &fields {
        if !field.starts_with(&prefix)
            || !ids
                .iter()
                .zip(&labels)
                .any(|(id, label)| id == *field && label == "Field")
        {
            return Err(refuse("unexpected field ownership").into());
        }
    }
    let mut delta = Declarations::default();
    for (i, id) in ids.iter().enumerate() {
        if labels[i] == "Schema" && forms[i].as_deref() != Some("object") {
            delta.types.insert(id.clone());
        }
    }
    delta.object("/schemas", &schema, false);
    let (new_nodes, new_links) = delta.tables()?;

    // Retain shared types and unrelated rows. KnowledgeGraph rejects dangling
    // external references or duplicate identities before the first write.
    let keep_nodes = (0..node.len()).filter(|&i| ids[i] != path && !fields.contains(&ids[i]));
    let keep_links = (0..link.len()).filter(|&i| {
        !(declares(i) || has_field(i) || (fields.contains(&sources[i]) && kinds[i] == "OF_TYPE"))
    });
    let nodes = node
        .frame()
        .gather(keep_nodes.map(|i| i as _).collect())?
        .vstack(&new_nodes)?;
    let links = link
        .frame()
        .gather(keep_links.map(|i| i as _).collect())?
        .vstack(&new_links)?;
    let updated = from_tables(nodes, links)?;
    folder.store_base(&updated)
}
