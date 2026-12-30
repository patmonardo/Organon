//! Language's optional Structure tables. Their absence denotes a module-only Language.

use super::frames::{refused, LanguageFrames};
use crate::collections::dataframe::pl::DataType;
use crate::collections::dataset::{
    core::{ConceptDriver, ConceptFrames, FrameError, FrameSchema, Table},
    feature::FeatStructFrames,
    language::{CorpusSelection, FeatureJudgment, Structure},
};
use std::collections::BTreeMap;

pub(super) const STRUCTURES: &str = "structures";
pub(super) const VALUES: &str = "structure_values";
const NODES: &str = "structure_nodes";
const EDGES: &str = "structure_edges";
pub(super) const ORIGINS: &str = "module_structures";

pub(super) fn schemas() -> Vec<FrameSchema> {
    let strings = |name: &str, columns: &[&str]| {
        FrameSchema::closed(
            name,
            columns.iter().map(|column| (*column, DataType::String)),
        )
    };
    let mut schemas = vec![
        strings(
            STRUCTURES,
            &["id", "model", "feature", "stage_end", "data_type"],
        ),
        strings(VALUES, &["structure_id", "document", "witness", "value"]),
        strings(ORIGINS, &["module", "structure_id"]),
    ];
    schemas.extend(FeatStructFrames::schemas(NODES, EDGES));
    schemas
}

pub(super) fn write(language: &LanguageFrames) -> Result<ConceptFrames, FrameError> {
    let c = LanguageFrames::COMPONENT;
    let structures = language.structures();
    if structures.is_empty() {
        return Ok(ConceptFrames::new());
    }

    let (nodes, edges) = FeatStructFrames::from_structs(
        structures
            .iter()
            .filter_map(|(id, s)| Some((id.as_str(), s.featstruct()?))),
    )
    .to_bases()?;
    let column = |field: fn(&FeatureJudgment) -> &String| {
        structures
            .values()
            .map(|s| s.feature_judgment().map(field).cloned())
            .collect()
    };
    let headers = Table::new(c)
        .text("id", structures.keys())
        .opt_text("model", column(|j| &j.model))
        .opt_text("feature", column(|j| &j.feature))
        .opt_text("stage_end", column(|j| &j.stage_end))
        .opt_text("data_type", column(|j| &j.data_type))
        .build()?;

    let mut owners = Vec::new();
    let mut documents = Vec::new();
    let mut witnesses = Vec::new();
    let mut values = Vec::new();
    for (id, structure) in structures {
        if let (Some(judgment), Some(selection)) =
            (structure.feature_judgment(), structure.selection())
        {
            if !selection.documents().keys().eq(judgment.values.keys())
                || !selection.layers().is_empty()
                || judgment.inference.is_some()
            {
                return Err(refused(format!(
                    "expected a direct, document-aligned Structure `{id}`"
                )));
            }
            for (doc, witness) in selection.documents() {
                owners.push(id);
                documents.push(doc);
                witnesses.push(witness);
                values.push(judgment.values[doc].clone());
            }
        }
    }
    let domain = Table::new(c)
        .text("structure_id", owners)
        .text("document", documents)
        .text("witness", witnesses)
        .opt_text("value", values)
        .build()?;
    let (modules, ids): (Vec<_>, Vec<_>) = language
        .modules()
        .iter()
        .filter_map(|module| Some((module.id(), module.structure()?.id())))
        .unzip();
    let origins = Table::new(c)
        .text("module", modules)
        .text("structure_id", ids)
        .build()?;
    Ok(ConceptFrames::new()
        .with(STRUCTURES, headers)
        .with(VALUES, domain)
        .with_base(NODES, nodes)
        .with_base(EDGES, edges)
        .with(ORIGINS, origins))
}

type Structures = BTreeMap<String, Structure>;

/// Restore the full domains before restricting any of them to a module.
pub(super) fn read(frames: &ConceptFrames) -> Result<(Structures, Structures), FrameError> {
    let c = LanguageFrames::COMPONENT;
    if [STRUCTURES, VALUES, NODES, EDGES, ORIGINS]
        .iter()
        .all(|name| frames.get(name).is_none())
    {
        return Ok(Default::default());
    }

    let headers = frames.rows(c, STRUCTURES)?;
    let ids = headers.distinct("id")?;
    let models = headers.opt_text("model")?;
    let features = headers.opt_text("feature")?;
    let stages = headers.opt_text("stage_end")?;
    let types = headers.opt_text("data_type")?;
    let marks = FeatStructFrames::read_named(frames, c, NODES, EDGES)?;

    let rows = frames.rows(c, VALUES)?;
    let mut domains = BTreeMap::new();
    for (((id, doc), witness), value) in rows
        .text("structure_id")?
        .into_iter()
        .zip(rows.text("document")?)
        .zip(rows.text("witness")?)
        .zip(rows.opt_text("value")?)
    {
        let (documents, values) = domains
            .entry(id.clone())
            .or_insert_with(|| (BTreeMap::new(), BTreeMap::new()));
        if documents.insert(doc.clone(), witness).is_some() {
            return Err(refused(format!(
                "duplicate Document `{doc}` in Structure `{id}`"
            )));
        }
        values.insert(doc, value);
    }

    let mut structures = Structures::new();
    for (i, id) in ids.into_iter().enumerate() {
        let mark = marks.get(&id).map_err(refused)?;
        let structure = match (&models[i], &features[i], &stages[i], &types[i]) {
            (None, None, None, None) => {
                Structure::new(mark.ok_or_else(|| refused("empty Structure"))?)
            }
            (Some(model), Some(feature), Some(stage), Some(data_type)) => {
                let (documents, values) = domains.remove(&id).unwrap_or_default();
                let judgment = FeatureJudgment {
                    model: model.clone(),
                    feature: feature.clone(),
                    stage_end: stage.clone(),
                    data_type: data_type.clone(),
                    values,
                    inference: None,
                };
                Structure::from_realized_feature(
                    mark,
                    judgment,
                    CorpusSelection::from_documents(documents),
                )
            }
            _ => return Err(refused(format!("incomplete judgment for Structure `{id}`"))),
        };
        if structure.id() != id {
            return Err(refused(format!(
                "Structure `{id}` differs from its saved content"
            )));
        }
        structures.insert(id, structure);
    }
    if !domains.is_empty()
        || marks
            .featstruct_ids()
            .iter()
            .any(|id| !structures.contains_key(id))
    {
        return Err(refused("unclaimed Structure values or FeatStruct"));
    }

    let links = frames.rows(c, ORIGINS)?;
    let mut origins = Structures::new();
    for (module, id) in links
        .distinct("module")?
        .into_iter()
        .zip(links.text("structure_id")?)
    {
        let origin = structures
            .get(&id)
            .ok_or_else(|| refused(format!("unknown Structure `{id}`")))?;
        origins.insert(module, origin.clone());
    }
    Ok((structures, origins))
}
