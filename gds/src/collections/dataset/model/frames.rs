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

use crate::collections::dataframe::pl::DataType;
use crate::collections::dataset::core::frame::{ConceptDriver, ConceptFrames, FrameError, FrameSchema};
use crate::collections::dataset::core::table::{Rows, Table};
use crate::collections::dataset::lab::compile::{
    OntologyDataFrameImage, OntologyDataFrameImageTables, OntologyImageConstraintRow,
    OntologyImageFeatureRow, OntologyImageModelRow, OntologyImageProvenanceRow,
    OntologyImageQueryRow, OntologyRuntimeMode,
};
use crate::collections::dataset::feature::featstruct::FeatStruct;
use crate::collections::dataset::feature::FeatStructFrames;
use crate::collections::dataset::language::taxonomy::Taxonomy;
use crate::collections::dataset::model::appropriateness::{Meaning, MeaningSchema, Relation};
use crate::collections::dataset::model::prep::SeedForce;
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
    /// What the seed asserts of the rows ([`SeedForce`]): kept, so a restored Model means what it meant.
    pub seed_force: SeedForce,
    /// The essence its doing evidenced.
    pub essence: Option<FeatStruct>,
}

fn refused(ground: impl Into<String>) -> FrameError {
    FrameError::refused(ModelFrames::CONCEPT, ground)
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
                    ("seed_force", text()),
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
        let c = Self::CONCEPT;
        let spec = &self.spec;
        let mut rows = FormRows::default();
        let mut sorts = (Vec::<String>::new(), Vec::<Option<String>>::new());
        if let Some(schema) = &self.schema {
            flatten(schema, "", &mut rows)?;
            if let Some(taxonomy) = schema.taxonomy() {
                let tagset = taxonomy.to_frame().map_err(|e| refused(e.to_string()))?;
                sorts = (
                    Rows::of(c, FORM_SORTS, &tagset).text("node")?,
                    Rows::of(c, FORM_SORTS, &tagset).opt_text("above")?,
                );
            }
        }
        let structures: Vec<(&str, &FeatStruct)> = [(SEED, &self.seed), (ESSENCE, &self.essence)]
            .into_iter()
            .filter_map(|(id, value)| value.as_ref().map(|v| (id, v)))
            .collect();
        let (nodes, edges) = FeatStructFrames::from_structs(structures).to_dataframes()?;

        Ok(ConceptFrames::new()
            .with(
                MODEL,
                Table::new(c)
                    .text("id", [spec.id.0.clone()])
                    .text("kind", [kind_name(&spec.kind)])
                    .text("input", [view_name(&spec.input)])
                    .text("output", [view_name(&spec.output)])
                    .opt_text("description", vec![spec.description.clone()])
                    .bool("has_schema", vec![self.schema.is_some()])
                    .text("seed_force", [self.seed_force.as_str().to_string()])
                    .build()?,
            )
            .with(
                FORM_ATTRIBUTES,
                Table::new(c)
                    .text("path", rows.attributes.iter().map(|r| r.0.clone()))
                    .text("kind", rows.attributes.iter().map(|r| r.1))
                    .opt_text("value", rows.attributes.iter().map(|r| r.2.clone()).collect())
                    .build()?,
            )
            .with(
                FORM_RELATIONS,
                Table::new(c)
                    .text("scope", rows.relations.iter().map(|r| r.0.clone()))
                    .u64("position", rows.relations.iter().map(|r| r.1).collect())
                    .text("kind", rows.relations.iter().map(|r| r.2))
                    .text("left", rows.relations.iter().map(|r| r.3.clone()))
                    .text("right", rows.relations.iter().map(|r| r.4.clone()))
                    .build()?,
            )
            .with(
                FORM_SORTS,
                Table::new(c).text("node", sorts.0).opt_text("above", sorts.1).build()?,
            )
            .with(STRUCTURE_NODES, nodes)
            .with(STRUCTURE_EDGES, edges))
    }

    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError> {
        Self::check(frames)?;
        let c = Self::CONCEPT;

        // The spec: exactly one row.
        let model = frames.rows(c, MODEL)?;
        model.one()?;
        let first = |column: &str| -> Result<String, FrameError> { Ok(model.text(column)?.remove(0)) };
        let spec = ModelSpec {
            id: ModelId(first("id")?),
            kind: parse_kind(&first("kind")?)?,
            input: parse_view(&first("input")?)?,
            output: parse_view(&first("output")?)?,
            description: model.opt_text("description")?.remove(0),
        };
        let has_schema = model.bool("has_schema")?.remove(0);

        // The Form.
        let (attribute_rows, relation_rows, sort_rows) = (
            frames.rows(c, FORM_ATTRIBUTES)?,
            frames.rows(c, FORM_RELATIONS)?,
            frames.rows(c, FORM_SORTS)?,
        );
        let schema = if has_schema {
            let (paths, kinds, values) = (
                attribute_rows.text("path")?,
                attribute_rows.text("kind")?,
                attribute_rows.opt_text("value")?,
            );
            let mut attributes: BTreeMap<String, (&str, BTreeSet<String>, Option<String>)> = BTreeMap::new();
            for ((path, kind), value) in paths.into_iter().zip(kinds).zip(values) {
                let kind: &'static str = ["atoms", "number", "flag", "sort", "node"]
                    .into_iter()
                    .find(|known| *known == kind)
                    .ok_or_else(|| refused(format!("`{path}`: `{kind}` is not a kind of attribute")))?;
                let entry = attributes.entry(path.clone()).or_insert((kind, BTreeSet::new(), None));
                if entry.0 != kind {
                    return Err(refused(format!("`{path}` is given as both `{}` and `{kind}`", entry.0)));
                }
                match (kind, value) {
                    ("atoms", Some(atom)) => {
                        entry.1.insert(atom);
                    }
                    ("sort", Some(sort)) => {
                        if entry.2.replace(sort).is_some() {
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
            let rel_kinds = relation_rows.text("kind")?;
            for (row, ((scope, position), (left, right))) in relation_rows
                .text("scope")?
                .into_iter()
                .zip(relation_rows.u64("position")?)
                .zip(relation_rows.text("left")?.into_iter().zip(relation_rows.text("right")?))
                .enumerate()
            {
                if rel_kinds[row] != "agree" {
                    return Err(refused(format!("`{}` is not a kind of relation", rel_kinds[row])));
                }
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
            if !sort_rows.is_empty() {
                let taxonomy = Taxonomy::from_frame(sort_rows.frame()).map_err(|e| refused(e.to_string()))?;
                schema = MeaningSchema::from_parts(schema.entries().clone(), schema.relations().to_vec(), Some(taxonomy));
            }
            Some(schema)
        } else {
            for rows in [&attribute_rows, &relation_rows, &sort_rows] {
                if !rows.is_empty() {
                    return Err(refused("the Form frames have rows, but the Model has no Form"));
                }
            }
            None
        };

        // The essences.
        let structures = FeatStructFrames::from_dataframes(
            frames.get(STRUCTURE_NODES).expect("checked"),
            frames.get(STRUCTURE_EDGES).expect("checked"),
        )?;
        if let Some(other) = structures.struct_ids().into_iter().find(|id| id != SEED && id != ESSENCE) {
            return Err(refused(format!("a feature structure `{other}` is neither `{SEED}` nor `{ESSENCE}`")));
        }
        let read = |id: &str| structures.get(id).map_err(|ground| refused(format!("`{id}`: {ground}")));
        let force = first("seed_force")?;
        let seed_force = SeedForce::parse(&force)
            .ok_or_else(|| refused(format!("`{force}` is not a force of the seed (`axiom` or `focus`)")))?;
        Ok(Self {
            spec,
            schema,
            seed: read(SEED)?,
            seed_force,
            essence: read(ESSENCE)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::{col, lit};
    use crate::collections::dataset::core::frame::testing::{refusal, round_trip};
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
            // not the default, so the round trip shows the force is stored
            seed_force: SeedForce::Focus,
            essence: Some(essence("pl")),
        }
    }

    #[test]
    fn a_model_its_form_and_its_essences_round_trip_through_frames() {
        let before = model();
        assert_eq!(
            before.frames().expect("frames").names().collect::<Vec<_>>(),
            ["model", "form_attributes", "form_relations", "form_sorts", "structure_nodes", "structure_edges"]
        );
        assert_eq!(round_trip(&before), before);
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
            seed_force: SeedForce::default(),
            essence: None,
        };
        assert_eq!(round_trip(&bare), bare);
        // A Form with nothing in it is not the same as no Form.
        let empty_form = ModelFrames {
            schema: Some(MeaningSchema::new()),
            ..bare.clone()
        };
        assert_eq!(round_trip(&empty_form).schema, Some(MeaningSchema::new()));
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
        let frames = model().frames().expect("frames");
        let set = |frame: &str, edit: crate::collections::dataframe::GDSExpr| {
            frames.replacing(frame, frames.get(frame).unwrap().with_columns(&[edit]).unwrap())
        };

        assert!(refusal::<ModelFrames>(&set("model", lit("oracle").alias("kind"))).contains("`oracle` is not a kind of Model"));
        assert!(refusal::<ModelFrames>(&set("model", lit("mixed(tokens").alias("input"))).contains("`mixed(tokens` is not a view of a Model"));

        // An attribute whose node was lost.
        let without_node = frames
            .get("form_attributes")
            .unwrap()
            .filter(col("path").neq(lit("subj")))
            .unwrap();
        assert!(refusal::<ModelFrames>(&frames.replacing("form_attributes", without_node)).contains("has no node above it"));

        // A relation scoped to a node that does not exist.
        assert!(refusal::<ModelFrames>(&set("form_relations", lit("ghost").alias("scope"))).contains("ghost"));

        // Form rows for a Model that says it has no Form.
        assert!(refusal::<ModelFrames>(&set("model", lit(false).alias("has_schema"))).contains("but the Model has no Form"));

        // A feature structure that is neither the seed nor the essence.
        let renamed = set("structure_nodes", lit("mark").alias("struct_id"))
            .replacing("structure_edges", frames.get("structure_edges").unwrap().with_columns(&[lit("mark").alias("struct_id")]).unwrap());
        assert!(refusal::<ModelFrames>(&renamed).contains("neither `seed` nor `essence`"));
    }

    #[test]
    fn the_force_of_the_seed_is_stored_and_a_force_that_is_not_one_is_refused() {
        let focus = model();
        assert_eq!(round_trip(&focus).seed_force, SeedForce::Focus);
        let axiom = ModelFrames { seed_force: SeedForce::Axiom, ..model() };
        assert_eq!(round_trip(&axiom).seed_force, SeedForce::Axiom);
        assert_ne!(focus.fingerprint().unwrap(), axiom.fingerprint().unwrap());

        let mut frames = model().to_frames().unwrap();
        let edited = frames.rows("model", "model").unwrap().frame().clone();
        let edited = edited
            .with_columns(&[lit("maybe").alias("seed_force")])
            .unwrap();
        frames = frames.replacing("model", edited);
        let ground = refusal::<ModelFrames>(&frames);
        assert!(ground.contains("is not a force of the seed"), "{ground}");
    }
}

// ---------------------------------------------------------------------------
// The Box 3 image
// ---------------------------------------------------------------------------

/// The image a stage realized (Box 3): the ontology image tables of its Model and Features, as frames.
///
/// | frame | what it is |
/// |---|---|
/// | `image` | one row: `image_id`, `engine` |
/// | `models`, `model_ontologies` | the Model rows, and the ontology ids each carries (one row per id) |
/// | `features`, `feature_ontologies` | the Feature rows (`model_id` null for none), and their ontology ids |
/// | `constraints`, `queries` | `ontology_id`, `constraint_id` or `query_id`, `language`, `text` |
/// | `provenance` | `source`, `specification_id`, `runtime_mode`, `substrate`, `generated_at_unix_ms` |
///
/// Reading back is checking: a runtime mode that is not one, ontology ids for a Model or Feature that is not there, and an `image` that is not
/// one row are refused with a ground.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageFrames(pub OntologyDataFrameImage);

const IMAGE: &str = "image";
const IMAGE_MODELS: &str = "models";
const IMAGE_MODEL_ONTOLOGIES: &str = "model_ontologies";
const IMAGE_FEATURES: &str = "features";
const IMAGE_FEATURE_ONTOLOGIES: &str = "feature_ontologies";
const IMAGE_CONSTRAINTS: &str = "constraints";
const IMAGE_QUERIES: &str = "queries";
const IMAGE_PROVENANCE: &str = "provenance";

const RUNTIME_MODE: &str = "transcendental-logic";

/// `(owner, ontology id)` pairs, one per id, for owners that carry a list.
fn ontology_pairs<'a>(owners: impl Iterator<Item = (&'a String, &'a Vec<String>)>) -> (Vec<String>, Vec<String>) {
    let (mut who, mut id) = (vec![], vec![]);
    for (owner, ids) in owners {
        for one in ids {
            who.push(owner.clone());
            id.push(one.clone());
        }
    }
    (who, id)
}

/// The ontology ids a frame lists, grouped by their owner.
fn ontology_groups(rows: Rows<'_>, owner: &str) -> Result<BTreeMap<String, Vec<String>>, FrameError> {
    let mut grouped: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (who, id) in rows.text_pairs(owner, "ontology_id")? {
        grouped.entry(who).or_default().push(id);
    }
    Ok(grouped)
}

impl ConceptDriver for ImageFrames {
    const CONCEPT: &'static str = "image";

    fn schemas() -> Vec<FrameSchema> {
        let text = || DataType::String;
        let rows = |name: &str, columns: [&str; 4]| {
            FrameSchema::closed(name, columns.map(|column| (column, text())))
        };
        vec![
            FrameSchema::closed(IMAGE, [("image_id", text()), ("engine", text())]),
            FrameSchema::closed(
                IMAGE_MODELS,
                [("model_id", text()), ("label", text()), ("kind", text())],
            ),
            FrameSchema::closed(IMAGE_MODEL_ONTOLOGIES, [("model_id", text()), ("ontology_id", text())]),
            rows(IMAGE_FEATURES, ["feature_id", "model_id", "label", "kind"]),
            FrameSchema::closed(IMAGE_FEATURE_ONTOLOGIES, [("feature_id", text()), ("ontology_id", text())]),
            rows(IMAGE_CONSTRAINTS, ["ontology_id", "constraint_id", "language", "text"]),
            rows(IMAGE_QUERIES, ["ontology_id", "query_id", "language", "text"]),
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
        let c = Self::CONCEPT;
        let image = &self.0;
        let t = &image.tables;
        let (model_owner, model_id) = ontology_pairs(t.models.iter().map(|r| (&r.model_id, &r.ontology_ids)));
        let (feature_owner, feature_id) = ontology_pairs(t.features.iter().map(|r| (&r.feature_id, &r.ontology_ids)));
        Ok(ConceptFrames::new()
            .with(
                IMAGE,
                Table::new(c)
                    .text("image_id", [image.image_id.clone()])
                    .text("engine", [image.engine.clone()])
                    .build()?,
            )
            .with(
                IMAGE_MODELS,
                Table::new(c)
                    .text("model_id", t.models.iter().map(|r| r.model_id.clone()))
                    .text("label", t.models.iter().map(|r| r.label.clone()))
                    .text("kind", t.models.iter().map(|r| r.kind.clone()))
                    .build()?,
            )
            .with(
                IMAGE_MODEL_ONTOLOGIES,
                Table::new(c).text("model_id", model_owner).text("ontology_id", model_id).build()?,
            )
            .with(
                IMAGE_FEATURES,
                Table::new(c)
                    .text("feature_id", t.features.iter().map(|r| r.feature_id.clone()))
                    .opt_text("model_id", t.features.iter().map(|r| r.model_id.clone()).collect())
                    .text("label", t.features.iter().map(|r| r.label.clone()))
                    .text("kind", t.features.iter().map(|r| r.kind.clone()))
                    .build()?,
            )
            .with(
                IMAGE_FEATURE_ONTOLOGIES,
                Table::new(c).text("feature_id", feature_owner).text("ontology_id", feature_id).build()?,
            )
            .with(
                IMAGE_CONSTRAINTS,
                Table::new(c)
                    .text("ontology_id", t.constraints.iter().map(|r| r.ontology_id.clone()))
                    .text("constraint_id", t.constraints.iter().map(|r| r.constraint_id.clone()))
                    .text("language", t.constraints.iter().map(|r| r.language.clone()))
                    .text("text", t.constraints.iter().map(|r| r.text.clone()))
                    .build()?,
            )
            .with(
                IMAGE_QUERIES,
                Table::new(c)
                    .text("ontology_id", t.queries.iter().map(|r| r.ontology_id.clone()))
                    .text("query_id", t.queries.iter().map(|r| r.query_id.clone()))
                    .text("language", t.queries.iter().map(|r| r.language.clone()))
                    .text("text", t.queries.iter().map(|r| r.text.clone()))
                    .build()?,
            )
            .with(
                IMAGE_PROVENANCE,
                Table::new(c)
                    .text("source", t.provenance.iter().map(|r| r.source.clone()))
                    .text("specification_id", t.provenance.iter().map(|r| r.specification_id.clone()))
                    .text("runtime_mode", t.provenance.iter().map(|_| RUNTIME_MODE))
                    .text("substrate", t.provenance.iter().map(|r| r.substrate.clone()))
                    .u64("generated_at_unix_ms", t.provenance.iter().map(|r| r.generated_at_unix_ms).collect())
                    .build()?,
            ))
    }

    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError> {
        Self::check(frames)?;
        let c = Self::CONCEPT;

        let head = frames.rows(c, IMAGE)?;
        head.one()?;
        let (image_id, engine) = (head.text("image_id")?.remove(0), head.text("engine")?.remove(0));

        let mut model_ids = ontology_groups(frames.rows(c, IMAGE_MODEL_ONTOLOGIES)?, "model_id")?;
        let mut feature_ids = ontology_groups(frames.rows(c, IMAGE_FEATURE_ONTOLOGIES)?, "feature_id")?;

        let rows = frames.rows(c, IMAGE_MODELS)?;
        let models: Vec<OntologyImageModelRow> = rows
            .text("model_id")?
            .into_iter()
            .zip(rows.text("label")?)
            .zip(rows.text("kind")?)
            .map(|((model_id, label), kind)| OntologyImageModelRow {
                ontology_ids: model_ids.remove(&model_id).unwrap_or_default(),
                model_id,
                label,
                kind,
            })
            .collect();
        if let Some(stray) = model_ids.keys().next() {
            return Err(FrameError::refused(c, format!("`{IMAGE_MODEL_ONTOLOGIES}` has ids for `{stray}`, which is not a Model of the image")));
        }

        let rows = frames.rows(c, IMAGE_FEATURES)?;
        let features: Vec<OntologyImageFeatureRow> = rows
            .text("feature_id")?
            .into_iter()
            .zip(rows.opt_text("model_id")?)
            .zip(rows.text("label")?)
            .zip(rows.text("kind")?)
            .map(|(((feature_id, model_id), label), kind)| OntologyImageFeatureRow {
                ontology_ids: feature_ids.remove(&feature_id).unwrap_or_default(),
                feature_id,
                model_id,
                label,
                kind,
            })
            .collect();
        if let Some(stray) = feature_ids.keys().next() {
            return Err(FrameError::refused(c, format!("`{IMAGE_FEATURE_ONTOLOGIES}` has ids for `{stray}`, which is not a Feature of the image")));
        }

        let rows = frames.rows(c, IMAGE_CONSTRAINTS)?;
        let constraints = rows
            .text("ontology_id")?
            .into_iter()
            .zip(rows.text("constraint_id")?)
            .zip(rows.text("language")?)
            .zip(rows.text("text")?)
            .map(|(((ontology_id, constraint_id), language), text)| OntologyImageConstraintRow {
                ontology_id,
                constraint_id,
                language,
                text,
            })
            .collect();
        let rows = frames.rows(c, IMAGE_QUERIES)?;
        let queries = rows
            .text("ontology_id")?
            .into_iter()
            .zip(rows.text("query_id")?)
            .zip(rows.text("language")?)
            .zip(rows.text("text")?)
            .map(|(((ontology_id, query_id), language), text)| OntologyImageQueryRow {
                ontology_id,
                query_id,
                language,
                text,
            })
            .collect();

        let rows = frames.rows(c, IMAGE_PROVENANCE)?;
        let mut provenance = Vec::new();
        for (((source, specification_id), mode), (substrate, stamp)) in rows
            .text("source")?
            .into_iter()
            .zip(rows.text("specification_id")?)
            .zip(rows.text("runtime_mode")?)
            .zip(rows.text("substrate")?.into_iter().zip(rows.u64("generated_at_unix_ms")?))
        {
            if mode != RUNTIME_MODE {
                return Err(FrameError::refused(c, format!("`{mode}` is not a runtime mode")));
            }
            provenance.push(OntologyImageProvenanceRow {
                source,
                specification_id,
                runtime_mode: OntologyRuntimeMode::TranscendentalLogic,
                substrate,
                generated_at_unix_ms: stamp,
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
    use crate::collections::dataset::core::frame::testing::{refusal, round_trip};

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
        assert_eq!(before.frames().expect("frames").names().count(), 8);
        assert_eq!(round_trip(&before), before);

        // Ontology ids for a Model that is not in the image.
        let frames = before.frames().unwrap();
        let ghost = frames.get("model_ontologies").unwrap().with_columns(&[crate::collections::dataframe::lit("model:ghost").alias("model_id")]).unwrap();
        assert!(refusal::<ImageFrames>(&frames.replacing("model_ontologies", ghost)).contains("model:ghost"));
        // A runtime mode that is not one.
        let mode = frames.get("provenance").unwrap().with_columns(&[crate::collections::dataframe::lit("oracle").alias("runtime_mode")]).unwrap();
        assert!(refusal::<ImageFrames>(&frames.replacing("provenance", mode)).contains("`oracle` is not a runtime mode"));
    }
}
