//! The Model as frames: its Concept driver for the `mf` Frame.
//!
//! The Persistent Model of a stage (its spec, its Form, the essence it began from and the essence its doing evidenced) is written as
//! DataFrames and rebuilt from them, with no other format:
//!
//! | frame | what it is |
//! |---|---|
//! | `model` | one row: `id`, `kind`, `input`, `output`, `description`, `has_schema` |
//! | `form_attributes` | the Form's attributes, flattened: `path` (dotted), `kind` (`atoms`, `number`, `flag`, `sort`, `node`), `value` |
//! | `form_relations` | the Form's doings: `scope` (the node that owns it), `position`, `kind` (`agree`), `left`, `right` |
//! | `form_sorts` | the Form's type hierarchy, as the edge table `Taxonomy::to_frame` writes |
//! | `structure_nodes`, `structure_edges` | the `seed` and `essence` feature structures, as a node and an edge table keyed by `struct_id` |
//!
//! Reading back is checking. A kind or view that is not one, an attribute whose parent is not a node, a relation in a scope that does not
//! exist, form rows without a schema, a feature structure that is not a tree, or a `struct_id` other than `seed` and `essence` is refused with a
//! ground ([`FrameError::Refused`]).

use std::collections::{BTreeMap, BTreeSet};

use crate::collections::dataframe::pl::{DataFrame, DataType, NamedFrom, Series};
use crate::collections::dataframe::GDSDataFrame;
use crate::collections::dataset::core::frame::{
    bools, strings, u64s, ConceptDriver, ConceptFrames, FrameError, FrameSchema,
};
use crate::collections::dataset::feature::featstruct::FeatStruct;
use crate::collections::dataset::feature::FeatStructFrames;
use crate::collections::dataset::language::taxonomy::Taxonomy;
use crate::collections::dataset::model::appropriateness::{Meaning, MeaningSchema, Relation};
use crate::collections::dataset::model::{ModelId, ModelKind, ModelSpec, ModelView};

const MODEL: &str = "model";
const FORM_ATTRIBUTES: &str = "form_attributes";
const FORM_RELATIONS: &str = "form_relations";
const FORM_SORTS: &str = "form_sorts";
const STRUCTURE_NODES: &str = "structure_nodes";
const STRUCTURE_EDGES: &str = "structure_edges";

const SEED: &str = "seed";
const ESSENCE: &str = "essence";

/// What the `mf` Frame's Model Concept holds at a stage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelFrames {
    pub spec: ModelSpec,
    /// The Form: which meanings the faculty can disclose.
    pub schema: Option<MeaningSchema>,
    /// The essence the stage began with.
    pub seed: Option<FeatStruct>,
    /// The essence its doing evidenced.
    pub essence: Option<FeatStruct>,
}

fn refused(ground: impl Into<String>) -> FrameError {
    FrameError::Refused {
        concept: ModelFrames::CONCEPT.to_string(),
        ground: ground.into(),
    }
}

// ---- the spec's kind and view, as names ---------------------------------------------------------------------

fn kind_name(kind: &ModelKind) -> String {
    match kind {
        ModelKind::Tagger => "tagger".to_string(),
        ModelKind::Parser => "parser".to_string(),
        ModelKind::Segmenter => "segmenter".to_string(),
        ModelKind::LanguageModel => "language_model".to_string(),
        ModelKind::Semantic => "semantic".to_string(),
        ModelKind::FeatureModel => "feature_model".to_string(),
        ModelKind::Composite => "composite".to_string(),
        ModelKind::Custom(name) => format!("custom:{name}"),
    }
}

fn parse_kind(text: &str) -> Result<ModelKind, FrameError> {
    Ok(match text {
        "tagger" => ModelKind::Tagger,
        "parser" => ModelKind::Parser,
        "segmenter" => ModelKind::Segmenter,
        "language_model" => ModelKind::LanguageModel,
        "semantic" => ModelKind::Semantic,
        "feature_model" => ModelKind::FeatureModel,
        "composite" => ModelKind::Composite,
        other => match other.strip_prefix("custom:") {
            Some(name) if !name.is_empty() => ModelKind::Custom(name.to_string()),
            _ => return Err(refused(format!("`{other}` is not a kind of Model"))),
        },
    })
}

fn view_name(view: &ModelView) -> String {
    match view {
        ModelView::Tokens => "tokens".to_string(),
        ModelView::Tags => "tags".to_string(),
        ModelView::Parses => "parses".to_string(),
        ModelView::Trees => "trees".to_string(),
        ModelView::Features => "features".to_string(),
        ModelView::Graph => "graph".to_string(),
        ModelView::Mixed(views) => {
            let inner: Vec<String> = views.iter().map(view_name).collect();
            format!("mixed({})", inner.join(","))
        }
    }
}

/// Split `a,mixed(b,c),d` at the commas that are not inside parentheses.
fn split_top_level(text: &str) -> Result<Vec<&str>, FrameError> {
    let (mut depth, mut start, mut parts) = (0usize, 0usize, Vec::new());
    for (i, c) in text.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth = depth
                    .checked_sub(1)
                    .ok_or_else(|| refused(format!("`{text}` closes a parenthesis it did not open")))?
            }
            ',' if depth == 0 => {
                parts.push(&text[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    if depth != 0 {
        return Err(refused(format!("`{text}` leaves a parenthesis open")));
    }
    parts.push(&text[start..]);
    Ok(parts)
}

fn parse_view(text: &str) -> Result<ModelView, FrameError> {
    if let Some(inner) = text.strip_prefix("mixed(").and_then(|rest| rest.strip_suffix(')')) {
        let views = if inner.is_empty() {
            Vec::new()
        } else {
            split_top_level(inner)?
                .into_iter()
                .map(parse_view)
                .collect::<Result<_, _>>()?
        };
        return Ok(ModelView::Mixed(views));
    }
    Ok(match text {
        "tokens" => ModelView::Tokens,
        "tags" => ModelView::Tags,
        "parses" => ModelView::Parses,
        "trees" => ModelView::Trees,
        "features" => ModelView::Features,
        "graph" => ModelView::Graph,
        other => return Err(refused(format!("`{other}` is not a view of a Model"))),
    })
}

// ---- the Form, flattened -------------------------------------------------------------------------------------

#[derive(Default)]
struct FormRows {
    attributes: Vec<(String, &'static str, Option<String>)>,
    relations: Vec<(String, u64, &'static str, String, String)>,
}

fn flatten(schema: &MeaningSchema, prefix: &str, rows: &mut FormRows) -> Result<(), FrameError> {
    for (position, relation) in schema.relations().iter().enumerate() {
        let Relation::Agree { left, right } = relation;
        rows.relations
            .push((prefix.to_string(), position as u64, "agree", left.clone(), right.clone()));
    }
    for (name, meaning) in schema.entries() {
        if name.is_empty() || name.contains('.') {
            return Err(refused(format!(
                "attribute `{name}` cannot be stored: a name is not empty and has no `.` (paths are dotted)"
            )));
        }
        let path = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{prefix}.{name}")
        };
        match meaning {
            Meaning::Atoms(atoms) if atoms.is_empty() => rows.attributes.push((path, "atoms", None)),
            Meaning::Atoms(atoms) => {
                for atom in atoms {
                    rows.attributes.push((path.clone(), "atoms", Some(atom.clone())));
                }
            }
            Meaning::Number => rows.attributes.push((path, "number", None)),
            Meaning::Flag => rows.attributes.push((path, "flag", None)),
            Meaning::Sort(sort) => rows.attributes.push((path, "sort", Some(sort.clone()))),
            Meaning::Node(inner) => {
                if inner.taxonomy().is_some() {
                    return Err(refused(format!(
                        "the node `{path}` carries its own type hierarchy: only the root holds one"
                    )));
                }
                rows.attributes.push((path.clone(), "node", None));
                flatten(inner, &path, rows)?;
            }
        }
    }
    Ok(())
}

/// The schema at `prefix`, built from the rows whose parent path is `prefix`.
fn build(
    prefix: &str,
    attributes: &BTreeMap<String, (&str, BTreeSet<String>, Option<String>)>,
    relations: &mut BTreeMap<String, Vec<(u64, String, String)>>,
    consumed: &mut BTreeSet<String>,
) -> Result<MeaningSchema, FrameError> {
    let parent_of = |path: &str| path.rsplit_once('.').map_or("", |(parent, _)| parent).to_string();
    let mut entries = BTreeMap::new();
    for (path, (kind, atoms, sort)) in attributes {
        if parent_of(path) != prefix {
            continue;
        }
        consumed.insert(path.clone());
        let name = path.rsplit_once('.').map_or(path.as_str(), |(_, last)| last).to_string();
        let meaning = match *kind {
            "atoms" => Meaning::Atoms(atoms.clone()),
            "number" => Meaning::Number,
            "flag" => Meaning::Flag,
            "sort" => Meaning::Sort(
                sort.clone()
                    .ok_or_else(|| refused(format!("`{path}` is a sort with no sort")))?,
            ),
            "node" => Meaning::Node(build(path, attributes, relations, consumed)?),
            other => return Err(refused(format!("`{path}`: `{other}` is not a kind of attribute"))),
        };
        entries.insert(name, meaning);
    }
    let mut owned = relations.remove(prefix).unwrap_or_default();
    owned.sort_by_key(|(position, _, _)| *position);
    let relations = owned
        .into_iter()
        .map(|(_, left, right)| Relation::Agree { left, right })
        .collect();
    Ok(MeaningSchema::from_parts(entries, relations, None))
}

impl ConceptDriver for ModelFrames {
    const CONCEPT: &'static str = "model";

    fn schemas() -> Vec<FrameSchema> {
        let text = || DataType::String;
        let mut schemas = vec![
            FrameSchema::closed(
                MODEL,
                [
                    ("id", text()),
                    ("kind", text()),
                    ("input", text()),
                    ("output", text()),
                    ("description", text()),
                    ("has_schema", DataType::Boolean),
                ],
            ),
            FrameSchema::closed(
                FORM_ATTRIBUTES,
                [("path", text()), ("kind", text()), ("value", text())],
            ),
            FrameSchema::closed(
                FORM_RELATIONS,
                [
                    ("scope", text()),
                    ("position", DataType::UInt64),
                    ("kind", text()),
                    ("left", text()),
                    ("right", text()),
                ],
            ),
            FrameSchema::closed(FORM_SORTS, [("node", text()), ("above", text())]),
        ];
        schemas.extend(FeatStructFrames::schemas(STRUCTURE_NODES, STRUCTURE_EDGES));
        schemas
    }

    fn to_frames(&self) -> Result<ConceptFrames, FrameError> {
        let single = |values: Vec<Option<String>>, name: &str| Series::new(name.into(), values).into();
        let spec = &self.spec;
        let model = DataFrame::new(
            1,
            vec![
                single(vec![Some(spec.id.0.clone())], "id"),
                single(vec![Some(kind_name(&spec.kind))], "kind"),
                single(vec![Some(view_name(&spec.input))], "input"),
                single(vec![Some(view_name(&spec.output))], "output"),
                single(vec![spec.description.clone()], "description"),
                Series::new("has_schema".into(), vec![Some(self.schema.is_some())]).into(),
            ],
        )?;

        let mut rows = FormRows::default();
        let mut sorts = GDSDataFrame::new(DataFrame::new(
            0,
            vec![
                single(vec![], "node"),
                single(vec![], "above"),
            ],
        )?);
        if let Some(schema) = &self.schema {
            flatten(schema, "", &mut rows)?;
            if let Some(taxonomy) = schema.taxonomy() {
                sorts = taxonomy.to_frame().map_err(|e| refused(e.to_string()))?;
            }
        }
        let attributes = DataFrame::new(
            rows.attributes.len(),
            vec![
                single(rows.attributes.iter().map(|r| Some(r.0.clone())).collect(), "path"),
                single(rows.attributes.iter().map(|r| Some(r.1.to_string())).collect(), "kind"),
                single(rows.attributes.iter().map(|r| r.2.clone()).collect(), "value"),
            ],
        )?;
        let relations = DataFrame::new(
            rows.relations.len(),
            vec![
                single(rows.relations.iter().map(|r| Some(r.0.clone())).collect(), "scope"),
                Series::new("position".into(), rows.relations.iter().map(|r| r.1).collect::<Vec<u64>>()).into(),
                single(rows.relations.iter().map(|r| Some(r.2.to_string())).collect(), "kind"),
                single(rows.relations.iter().map(|r| Some(r.3.clone())).collect(), "left"),
                single(rows.relations.iter().map(|r| Some(r.4.clone())).collect(), "right"),
            ],
        )?;

        let structures: Vec<(&str, &FeatStruct)> = [(SEED, &self.seed), (ESSENCE, &self.essence)]
            .into_iter()
            .filter_map(|(id, value)| value.as_ref().map(|v| (id, v)))
            .collect();
        let (nodes, edges) = FeatStructFrames::from_structs(structures).to_dataframes()?;

        let frames = ConceptFrames::new()
            .with(MODEL, GDSDataFrame::new(model))
            .with(FORM_ATTRIBUTES, GDSDataFrame::new(attributes))
            .with(FORM_RELATIONS, GDSDataFrame::new(relations))
            .with(FORM_SORTS, sorts)
            .with(STRUCTURE_NODES, nodes)
            .with(STRUCTURE_EDGES, edges);
        Self::check(&frames)?;
        Ok(frames)
    }

    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError> {
        Self::check(frames)?;
        let get = |name: &str| frames.get(name).expect("checked");

        // The spec: exactly one row.
        let model = get(MODEL);
        if model.row_count() != 1 {
            return Err(refused(format!("`{MODEL}` has {} rows, not one", model.row_count())));
        }
        let text = |column: &str| -> Result<String, FrameError> {
            strings(model, column)?
                .remove(0)
                .ok_or_else(|| refused(format!("`{column}` is null in `{MODEL}`")))
        };
        let spec = ModelSpec {
            id: ModelId(text("id")?),
            kind: parse_kind(&text("kind")?)?,
            input: parse_view(&text("input")?)?,
            output: parse_view(&text("output")?)?,
            description: strings(model, "description")?.remove(0),
        };
        let has_schema = bools(model, "has_schema")?
            .remove(0)
            .ok_or_else(|| refused("`has_schema` is null"))?;

        // The Form.
        let (attribute_frame, relation_frame, sort_frame) =
            (get(FORM_ATTRIBUTES), get(FORM_RELATIONS), get(FORM_SORTS));
        let schema = if has_schema {
            let (paths, kinds, values) = (
                strings(attribute_frame, "path")?,
                strings(attribute_frame, "kind")?,
                strings(attribute_frame, "value")?,
            );
            let mut attributes: BTreeMap<String, (&str, BTreeSet<String>, Option<String>)> = BTreeMap::new();
            for row in 0..paths.len() {
                let path = paths[row].clone().ok_or_else(|| refused("`path` is null"))?;
                let kind = kinds[row].clone().ok_or_else(|| refused("`kind` is null"))?;
                let kind: &'static str = ["atoms", "number", "flag", "sort", "node"]
                    .into_iter()
                    .find(|known| *known == kind)
                    .ok_or_else(|| refused(format!("`{path}`: `{kind}` is not a kind of attribute")))?;
                let entry = attributes.entry(path.clone()).or_insert((kind, BTreeSet::new(), None));
                if entry.0 != kind {
                    return Err(refused(format!("`{path}` is given as both `{}` and `{kind}`", entry.0)));
                }
                match (kind, values[row].as_deref()) {
                    ("atoms", Some(atom)) => {
                        entry.1.insert(atom.to_string());
                    }
                    ("sort", Some(sort)) => {
                        if entry.2.replace(sort.to_string()).is_some() {
                            return Err(refused(format!("`{path}` is a sort given twice")));
                        }
                    }
                    // A row with no value: an empty set of atoms, a number, a flag, a node (and a sort with none, refused below).
                    (_, None) => {}
                    (kind, Some(value)) => {
                        return Err(refused(format!("`{path}` is a `{kind}` but carries the value `{value}`")))
                    }
                }
            }
            let mut relations: BTreeMap<String, Vec<(u64, String, String)>> = BTreeMap::new();
            let (scopes, positions, rel_kinds) = (
                strings(relation_frame, "scope")?,
                u64s(relation_frame, "position")?,
                strings(relation_frame, "kind")?,
            );
            let (lefts, rights) = (strings(relation_frame, "left")?, strings(relation_frame, "right")?);
            for row in 0..scopes.len() {
                if rel_kinds[row].as_deref() != Some("agree") {
                    return Err(refused(format!("`{:?}` is not a kind of relation", rel_kinds[row])));
                }
                let fields = (
                    scopes[row].clone(),
                    positions[row],
                    lefts[row].clone(),
                    rights[row].clone(),
                );
                let (Some(scope), Some(position), Some(left), Some(right)) = fields else {
                    return Err(refused("a relation row has a null"));
                };
                relations.entry(scope).or_default().push((position, left, right));
            }
            let mut consumed = BTreeSet::new();
            let mut schema = build("", &attributes, &mut relations, &mut consumed)?;
            if let Some(orphan) = attributes.keys().find(|path| !consumed.contains(*path)) {
                return Err(refused(format!("attribute `{orphan}` has no node above it")));
            }
            if let Some(scope) = relations.keys().next() {
                return Err(refused(format!("a relation is scoped to `{scope}`, which is not a node of the Form")));
            }
            if sort_frame.row_count() > 0 {
                let taxonomy = Taxonomy::from_frame(sort_frame).map_err(|e| refused(e.to_string()))?;
                schema = MeaningSchema::from_parts(
                    schema.entries().clone(),
                    schema.relations().to_vec(),
                    Some(taxonomy),
                );
            }
            Some(schema)
        } else {
            for (name, frame) in [
                (FORM_ATTRIBUTES, attribute_frame),
                (FORM_RELATIONS, relation_frame),
                (FORM_SORTS, sort_frame),
            ] {
                if frame.row_count() > 0 {
                    return Err(refused(format!("`{name}` has rows, but the Model has no Form")));
                }
            }
            None
        };

        // The essences.
        let structures = FeatStructFrames::from_dataframes(get(STRUCTURE_NODES), get(STRUCTURE_EDGES))?;
        if let Some(other) = structures.struct_ids().into_iter().find(|id| id != SEED && id != ESSENCE) {
            return Err(refused(format!("a feature structure `{other}` is neither `{SEED}` nor `{ESSENCE}`")));
        }
        let read = |id: &str| structures.get(id).map_err(|ground| refused(format!("`{id}`: {ground}")));
        Ok(Self {
            spec,
            schema,
            seed: read(SEED)?,
            essence: read(ESSENCE)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataset::feature::featstruct::{FeatDict, FeatValue};

    fn s(text: &str) -> String {
        text.to_string()
    }

    fn form() -> MeaningSchema {
        let tagset = Taxonomy::from_edges(
            [("N", "word"), ("V", "word"), ("NN", "N"), ("VBZ", "V")].map(|(a, b)| (s(a), s(b))),
        )
        .expect("tagset");
        MeaningSchema::new()
            .with_taxonomy(tagset)
            .atoms("num", ["sg", "pl"])
            .atoms("empty", Vec::<String>::new())
            .number("count")
            .flag("proper")
            .sort("pos", "word")
            .node(
                "subj",
                MeaningSchema::new().atoms("num", ["sg", "pl"]).node(
                    "agr",
                    MeaningSchema::new().flag("strong").agree("strong", "strong"),
                ),
            )
            .agree("num", "subj.num")
            .agree("subj.num", "num")
    }

    fn essence(value: &str) -> FeatStruct {
        let mut dict = FeatDict::new();
        dict.insert("num".to_string(), FeatValue::text(value));
        FeatStruct::Dict(dict)
    }

    fn model() -> ModelFrames {
        ModelFrames {
            spec: ModelSpec {
                id: ModelId(s("model:curation")),
                kind: ModelKind::Custom(s("my kind")),
                input: ModelView::Mixed(vec![
                    ModelView::Tokens,
                    ModelView::Mixed(vec![ModelView::Tags, ModelView::Graph]),
                ]),
                output: ModelView::Features,
                description: Some(s("a model, with a description")),
            },
            schema: Some(form()),
            seed: Some(essence("sg")),
            essence: Some(essence("pl")),
        }
    }

    fn with(frames: &ConceptFrames, name: &str, replacement: GDSDataFrame) -> ConceptFrames {
        let mut out = ConceptFrames::new();
        for (existing, frame) in frames.iter() {
            out = out.with(existing, if existing == name { replacement.clone() } else { frame.clone() });
        }
        out
    }

    #[test]
    fn a_model_its_form_and_its_essences_round_trip_through_frames() {
        let before = model();
        let frames = before.to_frames().expect("frames");
        assert_eq!(
            frames.names().collect::<Vec<_>>(),
            ["model", "form_attributes", "form_relations", "form_sorts", "structure_nodes", "structure_edges"]
        );
        let after = ModelFrames::from_frames(&frames).expect("read back");
        assert_eq!(after, before);
        assert_eq!(after.fingerprint().unwrap(), before.fingerprint().unwrap());
    }

    #[test]
    fn a_model_with_no_form_and_no_essence_is_still_frames() {
        let bare = ModelFrames {
            spec: ModelSpec {
                id: ModelId(s("m")),
                kind: ModelKind::FeatureModel,
                input: ModelView::Features,
                output: ModelView::Mixed(vec![]),
                description: None,
            },
            schema: None,
            seed: None,
            essence: None,
        };
        let frames = bare.to_frames().expect("frames");
        assert_eq!(frames.get("form_attributes").unwrap().row_count(), 0);
        assert_eq!(ModelFrames::from_frames(&frames).expect("back"), bare);
        // A Form with nothing in it is not the same as no Form.
        let empty_form = ModelFrames {
            schema: Some(MeaningSchema::new()),
            ..bare.clone()
        };
        assert_eq!(
            ModelFrames::from_frames(&empty_form.to_frames().unwrap()).unwrap().schema,
            Some(MeaningSchema::new())
        );
        assert_ne!(empty_form.fingerprint().unwrap(), bare.fingerprint().unwrap());
    }

    #[test]
    fn the_fingerprint_follows_the_spec_the_form_and_the_essence() {
        let base = model().fingerprint().unwrap();
        let mut other = model();
        other.essence = Some(essence("sg"));
        assert_ne!(other.fingerprint().unwrap(), base);
        let mut other = model();
        other.schema = Some(form().flag("extra"));
        assert_ne!(other.fingerprint().unwrap(), base);
        let mut other = model();
        other.spec.id = ModelId(s("model:other"));
        assert_ne!(other.fingerprint().unwrap(), base);
    }

    #[test]
    fn frames_that_say_something_the_model_refuses_are_refused_with_their_ground() {
        let frames = model().to_frames().expect("frames");
        let refusal = |frames: &ConceptFrames| match ModelFrames::from_frames(frames) {
            Err(FrameError::Refused { ground, .. }) => ground,
            other => panic!("expected a refusal, got {other:?}"),
        };

        // A kind that is not one.
        let row = |frame: &GDSDataFrame, column: &str, value: &str| {
            frame
                .with_columns(&[crate::collections::dataframe::lit(value).alias(column)])
                .unwrap()
        };
        let broken = with(&frames, "model", row(frames.get("model").unwrap(), "kind", "oracle"));
        assert!(refusal(&broken).contains("`oracle` is not a kind of Model"));
        let broken = with(&frames, "model", row(frames.get("model").unwrap(), "input", "mixed(tokens"));
        assert!(refusal(&broken).contains("`mixed(tokens` is not a view of a Model"));

        // An attribute whose node was lost.
        let attributes = frames.get("form_attributes").unwrap();
        let without_node = attributes
            .filter(
                crate::collections::dataframe::col("path")
                    .neq(crate::collections::dataframe::lit("subj")),
            )
            .unwrap();
        let broken = with(&frames, "form_attributes", without_node);
        assert!(refusal(&broken).contains("has no node above it"));

        // A relation scoped to a node that does not exist.
        let relations = frames.get("form_relations").unwrap();
        let moved = relations
            .with_columns(&[crate::collections::dataframe::lit("ghost").alias("scope")])
            .unwrap();
        let broken = with(&frames, "form_relations", moved);
        assert!(refusal(&broken).contains("ghost"));

        // Form rows for a Model that says it has no Form.
        let flagged = frames
            .get("model")
            .unwrap()
            .with_columns(&[crate::collections::dataframe::lit(false).alias("has_schema")])
            .unwrap();
        let broken = with(&frames, "model", flagged);
        assert!(refusal(&broken).contains("has rows, but the Model has no Form"));

        // A feature structure that is neither the seed nor the essence.
        let nodes = frames.get("structure_nodes").unwrap();
        let renamed = nodes
            .with_columns(&[crate::collections::dataframe::lit("mark").alias("struct_id")])
            .unwrap();
        let edges = frames.get("structure_edges").unwrap();
        let renamed_edges = edges
            .with_columns(&[crate::collections::dataframe::lit("mark").alias("struct_id")])
            .unwrap();
        let broken = with(&with(&frames, "structure_nodes", renamed), "structure_edges", renamed_edges);
        assert!(refusal(&broken).contains("neither `seed` nor `essence`"));
    }
}

// ---------------------------------------------------------------------------
// The Box 3 image
// ---------------------------------------------------------------------------

use crate::collections::dataset::lab::compile::{
    OntologyDataFrameImage, OntologyDataFrameImageTables, OntologyImageConstraintRow,
    OntologyImageFeatureRow, OntologyImageModelRow, OntologyImageProvenanceRow,
    OntologyImageQueryRow, OntologyRuntimeMode,
};

/// The image a stage realized (Box 3): the ontology image tables of its Model and Features, as frames.
///
/// | frame | what it is |
/// |---|---|
/// | `image` | one row: `image_id`, `engine` |
/// | `image_models`, `image_model_ontologies` | the Model rows, and the ontology ids each carries (one row per id) |
/// | `image_features`, `image_feature_ontologies` | the Feature rows (`model_id` null for none), and their ontology ids |
/// | `image_constraints`, `image_queries` | `ontology_id`, `constraint_id` or `query_id`, `language`, `text` |
/// | `image_provenance` | `source`, `specification_id`, `runtime_mode`, `substrate`, `generated_at_unix_ms` |
///
/// Reading back is checking: a runtime mode that is not one, ontology ids for a Model or Feature that is not there, and an `image` that is not
/// one row are refused with a ground.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageFrames(pub OntologyDataFrameImage);

const IMAGE: &str = "image";
const IMAGE_MODELS: &str = "image_models";
const IMAGE_MODEL_ONTOLOGIES: &str = "image_model_ontologies";
const IMAGE_FEATURES: &str = "image_features";
const IMAGE_FEATURE_ONTOLOGIES: &str = "image_feature_ontologies";
const IMAGE_CONSTRAINTS: &str = "image_constraints";
const IMAGE_QUERIES: &str = "image_queries";
const IMAGE_PROVENANCE: &str = "image_provenance";

const RUNTIME_MODE: &str = "transcendental-logic";

fn image_refused(ground: impl Into<String>) -> FrameError {
    FrameError::Refused {
        concept: ImageFrames::CONCEPT.to_string(),
        ground: ground.into(),
    }
}

fn texts(name: &str, values: Vec<Option<String>>) -> crate::collections::dataframe::pl::Column {
    Series::new(name.into(), values).into()
}

fn all(values: impl IntoIterator<Item = String>) -> Vec<Option<String>> {
    values.into_iter().map(Some).collect()
}

impl ConceptDriver for ImageFrames {
    const CONCEPT: &'static str = "image";

    fn schemas() -> Vec<FrameSchema> {
        let text = || DataType::String;
        vec![
            FrameSchema::closed(IMAGE, [("image_id", text()), ("engine", text())]),
            FrameSchema::closed(
                IMAGE_MODELS,
                [("model_id", text()), ("label", text()), ("kind", text())],
            ),
            FrameSchema::closed(IMAGE_MODEL_ONTOLOGIES, [("model_id", text()), ("ontology_id", text())]),
            FrameSchema::closed(
                IMAGE_FEATURES,
                [
                    ("feature_id", text()),
                    ("model_id", text()),
                    ("label", text()),
                    ("kind", text()),
                ],
            ),
            FrameSchema::closed(IMAGE_FEATURE_ONTOLOGIES, [("feature_id", text()), ("ontology_id", text())]),
            FrameSchema::closed(
                IMAGE_CONSTRAINTS,
                [
                    ("ontology_id", text()),
                    ("constraint_id", text()),
                    ("language", text()),
                    ("text", text()),
                ],
            ),
            FrameSchema::closed(
                IMAGE_QUERIES,
                [
                    ("ontology_id", text()),
                    ("query_id", text()),
                    ("language", text()),
                    ("text", text()),
                ],
            ),
            FrameSchema::closed(
                IMAGE_PROVENANCE,
                [
                    ("source", text()),
                    ("specification_id", text()),
                    ("runtime_mode", text()),
                    ("substrate", text()),
                    ("generated_at_unix_ms", DataType::UInt64),
                ],
            ),
        ]
    }

    fn to_frames(&self) -> Result<ConceptFrames, FrameError> {
        let image = &self.0;
        let t = &image.tables;
        let frame = |columns: Vec<crate::collections::dataframe::pl::Column>, height: usize| -> Result<GDSDataFrame, FrameError> {
            Ok(GDSDataFrame::new(DataFrame::new(height, columns)?))
        };
        let (mut mo_model, mut mo_id) = (vec![], vec![]);
        for row in &t.models {
            for id in &row.ontology_ids {
                mo_model.push(row.model_id.clone());
                mo_id.push(id.clone());
            }
        }
        let (mut fo_feature, mut fo_id) = (vec![], vec![]);
        for row in &t.features {
            for id in &row.ontology_ids {
                fo_feature.push(row.feature_id.clone());
                fo_id.push(id.clone());
            }
        }
        let frames = ConceptFrames::new()
            .with(
                IMAGE,
                frame(
                    vec![
                        texts("image_id", vec![Some(image.image_id.clone())]),
                        texts("engine", vec![Some(image.engine.clone())]),
                    ],
                    1,
                )?,
            )
            .with(
                IMAGE_MODELS,
                frame(
                    vec![
                        texts("model_id", all(t.models.iter().map(|r| r.model_id.clone()))),
                        texts("label", all(t.models.iter().map(|r| r.label.clone()))),
                        texts("kind", all(t.models.iter().map(|r| r.kind.clone()))),
                    ],
                    t.models.len(),
                )?,
            )
            .with(
                IMAGE_MODEL_ONTOLOGIES,
                frame(
                    vec![texts("model_id", all(mo_model.clone())), texts("ontology_id", all(mo_id))],
                    mo_model.len(),
                )?,
            )
            .with(
                IMAGE_FEATURES,
                frame(
                    vec![
                        texts("feature_id", all(t.features.iter().map(|r| r.feature_id.clone()))),
                        texts("model_id", t.features.iter().map(|r| r.model_id.clone()).collect()),
                        texts("label", all(t.features.iter().map(|r| r.label.clone()))),
                        texts("kind", all(t.features.iter().map(|r| r.kind.clone()))),
                    ],
                    t.features.len(),
                )?,
            )
            .with(
                IMAGE_FEATURE_ONTOLOGIES,
                frame(
                    vec![texts("feature_id", all(fo_feature.clone())), texts("ontology_id", all(fo_id))],
                    fo_feature.len(),
                )?,
            )
            .with(
                IMAGE_CONSTRAINTS,
                frame(
                    vec![
                        texts("ontology_id", all(t.constraints.iter().map(|r| r.ontology_id.clone()))),
                        texts("constraint_id", all(t.constraints.iter().map(|r| r.constraint_id.clone()))),
                        texts("language", all(t.constraints.iter().map(|r| r.language.clone()))),
                        texts("text", all(t.constraints.iter().map(|r| r.text.clone()))),
                    ],
                    t.constraints.len(),
                )?,
            )
            .with(
                IMAGE_QUERIES,
                frame(
                    vec![
                        texts("ontology_id", all(t.queries.iter().map(|r| r.ontology_id.clone()))),
                        texts("query_id", all(t.queries.iter().map(|r| r.query_id.clone()))),
                        texts("language", all(t.queries.iter().map(|r| r.language.clone()))),
                        texts("text", all(t.queries.iter().map(|r| r.text.clone()))),
                    ],
                    t.queries.len(),
                )?,
            )
            .with(
                IMAGE_PROVENANCE,
                frame(
                    vec![
                        texts("source", all(t.provenance.iter().map(|r| r.source.clone()))),
                        texts("specification_id", all(t.provenance.iter().map(|r| r.specification_id.clone()))),
                        texts("runtime_mode", all(t.provenance.iter().map(|_| RUNTIME_MODE.to_string()))),
                        texts("substrate", all(t.provenance.iter().map(|r| r.substrate.clone()))),
                        Series::new(
                            "generated_at_unix_ms".into(),
                            t.provenance.iter().map(|r| r.generated_at_unix_ms).collect::<Vec<u64>>(),
                        )
                        .into(),
                    ],
                    t.provenance.len(),
                )?,
            );
        Self::check(&frames)?;
        Ok(frames)
    }

    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError> {
        Self::check(frames)?;
        let get = |name: &str| frames.get(name).expect("checked");
        let need = |value: Option<String>, what: &str| value.ok_or_else(|| image_refused(format!("a null {what}")));
        let column = |frame: &str, name: &str| -> Result<Vec<String>, FrameError> {
            strings(get(frame), name)?
                .into_iter()
                .map(|v| need(v, name))
                .collect()
        };

        let head = get(IMAGE);
        if head.row_count() != 1 {
            return Err(image_refused(format!("`{IMAGE}` has {} rows, not one", head.row_count())));
        }
        let (image_id, engine) = (column(IMAGE, "image_id")?.remove(0), column(IMAGE, "engine")?.remove(0));

        // Ontology ids, grouped by the owner, for each owner that must be there.
        let group = |frame: &str, owner: &str| -> Result<BTreeMap<String, Vec<String>>, FrameError> {
            let mut grouped: BTreeMap<String, Vec<String>> = BTreeMap::new();
            for (who, id) in column(frame, owner)?.into_iter().zip(column(frame, "ontology_id")?) {
                grouped.entry(who).or_default().push(id);
            }
            Ok(grouped)
        };
        let mut model_ids = group(IMAGE_MODEL_ONTOLOGIES, "model_id")?;
        let mut feature_ids = group(IMAGE_FEATURE_ONTOLOGIES, "feature_id")?;

        let models = column(IMAGE_MODELS, "model_id")?
            .into_iter()
            .zip(column(IMAGE_MODELS, "label")?)
            .zip(column(IMAGE_MODELS, "kind")?)
            .map(|((model_id, label), kind)| OntologyImageModelRow {
                ontology_ids: model_ids.remove(&model_id).unwrap_or_default(),
                model_id,
                label,
                kind,
            })
            .collect();
        if let Some(stray) = model_ids.keys().next() {
            return Err(image_refused(format!("`{IMAGE_MODEL_ONTOLOGIES}` has ids for `{stray}`, which is not a Model of the image")));
        }
        let feature_frame = get(IMAGE_FEATURES);
        let feature_models = strings(feature_frame, "model_id")?;
        let features = column(IMAGE_FEATURES, "feature_id")?
            .into_iter()
            .zip(feature_models)
            .zip(column(IMAGE_FEATURES, "label")?)
            .zip(column(IMAGE_FEATURES, "kind")?)
            .map(|(((feature_id, model_id), label), kind)| OntologyImageFeatureRow {
                ontology_ids: feature_ids.remove(&feature_id).unwrap_or_default(),
                feature_id,
                model_id,
                label,
                kind,
            })
            .collect();
        if let Some(stray) = feature_ids.keys().next() {
            return Err(image_refused(format!("`{IMAGE_FEATURE_ONTOLOGIES}` has ids for `{stray}`, which is not a Feature of the image")));
        }
        let constraints = column(IMAGE_CONSTRAINTS, "ontology_id")?
            .into_iter()
            .zip(column(IMAGE_CONSTRAINTS, "constraint_id")?)
            .zip(column(IMAGE_CONSTRAINTS, "language")?)
            .zip(column(IMAGE_CONSTRAINTS, "text")?)
            .map(|(((ontology_id, constraint_id), language), text)| OntologyImageConstraintRow {
                ontology_id,
                constraint_id,
                language,
                text,
            })
            .collect();
        let queries = column(IMAGE_QUERIES, "ontology_id")?
            .into_iter()
            .zip(column(IMAGE_QUERIES, "query_id")?)
            .zip(column(IMAGE_QUERIES, "language")?)
            .zip(column(IMAGE_QUERIES, "text")?)
            .map(|(((ontology_id, query_id), language), text)| OntologyImageQueryRow {
                ontology_id,
                query_id,
                language,
                text,
            })
            .collect();
        let provenance_frame = get(IMAGE_PROVENANCE);
        let stamps = u64s(provenance_frame, "generated_at_unix_ms")?;
        let mut provenance = Vec::new();
        for (row, (((source, specification_id), mode), substrate)) in column(IMAGE_PROVENANCE, "source")?
            .into_iter()
            .zip(column(IMAGE_PROVENANCE, "specification_id")?)
            .zip(column(IMAGE_PROVENANCE, "runtime_mode")?)
            .zip(column(IMAGE_PROVENANCE, "substrate")?)
            .enumerate()
        {
            if mode != RUNTIME_MODE {
                return Err(image_refused(format!("`{mode}` is not a runtime mode")));
            }
            provenance.push(OntologyImageProvenanceRow {
                source,
                specification_id,
                runtime_mode: OntologyRuntimeMode::TranscendentalLogic,
                substrate,
                generated_at_unix_ms: stamps[row].ok_or_else(|| image_refused("a null timestamp"))?,
            });
        }
        Ok(Self(OntologyDataFrameImage {
            image_id,
            engine,
            tables: OntologyDataFrameImageTables {
                models,
                features,
                constraints,
                queries,
                provenance,
            },
        }))
    }
}

#[cfg(test)]
mod image_tests {
    use super::*;

    fn image() -> ImageFrames {
        ImageFrames(OntologyDataFrameImage {
            image_id: "image:curation".to_string(),
            engine: "gds".to_string(),
            tables: OntologyDataFrameImageTables {
                models: vec![OntologyImageModelRow {
                    model_id: "model:curation".to_string(),
                    label: "curation".to_string(),
                    kind: "feature-model".to_string(),
                    ontology_ids: vec!["o1".to_string(), "o2".to_string()],
                }],
                features: vec![
                    OntologyImageFeatureRow {
                        feature_id: "f:chars".to_string(),
                        model_id: Some("model:curation".to_string()),
                        label: "chars".to_string(),
                        kind: "additive".to_string(),
                        ontology_ids: vec![],
                    },
                    OntologyImageFeatureRow {
                        feature_id: "f:long".to_string(),
                        model_id: None,
                        label: "long".to_string(),
                        kind: "additive".to_string(),
                        ontology_ids: vec!["o2".to_string()],
                    },
                ],
                constraints: vec![OntologyImageConstraintRow {
                    ontology_id: "o1".to_string(),
                    constraint_id: "c1".to_string(),
                    language: "featstruct".to_string(),
                    text: "[num='sg']".to_string(),
                }],
                queries: vec![],
                provenance: vec![OntologyImageProvenanceRow {
                    source: "stage 0".to_string(),
                    specification_id: "spec".to_string(),
                    runtime_mode: OntologyRuntimeMode::TranscendentalLogic,
                    substrate: "polars".to_string(),
                    generated_at_unix_ms: 1_700_000_000_000,
                }],
            },
        })
    }

    #[test]
    fn an_image_round_trips_through_eight_frames_and_refuses_what_is_not_an_image() {
        let before = image();
        let frames = before.to_frames().expect("frames");
        assert_eq!(frames.names().count(), 8);
        assert_eq!(ImageFrames::from_frames(&frames).expect("back"), before);
        assert_eq!(ImageFrames::from_frames(&frames).unwrap().fingerprint().unwrap(), before.fingerprint().unwrap());

        // Ontology ids for a Model that is not in the image.
        let mut other = ConceptFrames::new();
        for (name, frame) in frames.iter() {
            let frame = if name == "image_model_ontologies" {
                frame
                    .with_columns(&[crate::collections::dataframe::lit("model:ghost").alias("model_id")])
                    .unwrap()
            } else {
                frame.clone()
            };
            other = other.with(name, frame);
        }
        match ImageFrames::from_frames(&other) {
            Err(FrameError::Refused { ground, .. }) => assert!(ground.contains("model:ghost"), "{ground}"),
            other => panic!("expected a refusal, got {other:?}"),
        }
    }
}
