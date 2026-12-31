//! Model's Component driver for MetaFrame. Named BaseFrames carry its saved
//! objects. FrameFolder persists their Node appearances. GQL reads the
//! Component's declared views over validated state.
//!
//! A Model declares a Form and references the Features in its scope.
//!
//! | frame | what it is |
//! |---|---|
//! | `model_spec` | one row per Model: `id`, `plan_id`, `kind`, `input`, `output`, `description`, `has_schema` |
//! | `form_attributes` | the Form's attributes, flattened: `path` (dotted), `kind` (`atoms`, `number`, `flag`, `sort`, `node`), `value` |
//! | `form_relations` | the Form's doings: `scope` (the node that owns it), `position`, `kind` (`agree`), `left`, `right` |
//! | `form_sorts` | the Form's type hierarchy, one `(node, above)` row per edge or root |
//! | `model_features` | one link per named Feature, with role and optional Seed force |
//!
//! All three Form tables describe a single [`MeaningSchema`]. Concept licenses
//! attributes, Judgment checks relations between their paths, and Syllogism
//! uses the sort hierarchy to derive conclusions. The tables store the
//! declarations from which a judgment can be made again.
//!
//! Form rows and Feature links reference the Model by `model_id`.
//! Feature owns the FeatStructs. Resolve the links when both Components are available.

use std::collections::{BTreeMap, BTreeSet};

use super::component::{flatten, kind_name, view_name, FormRows, Model};
use super::{Meaning, MeaningSchema, ModelId, ModelKind, ModelPrinciple, ModelSpec, ModelView, Relation, SeedForce};

use crate::collections::dataset::core::idea::{Moment, Triad};
use crate::collections::dataframe::pl::DataType;
use crate::collections::dataset::core::frame::{ConceptDriver, ConceptFrames, FrameError, FrameSchema};
use crate::collections::dataset::core::graph::Graph;
use crate::collections::dataset::core::table::Table;
use crate::collections::dataset::core::taxonomy::Taxonomy;
use crate::collections::dataset::feature::featstruct::FeatStruct;
use crate::collections::dataset::feature::{FeatureFrames, FeatureId};

const SPEC: &str = "model_spec";
const FORM_ATTRIBUTES: &str = "form_attributes";
const FORM_RELATIONS: &str = "form_relations";
const FORM_SORTS: &str = "form_sorts";
const MODEL_FEATURES: &str = "model_features";

/// The same Model header and Seed representation can travel without
/// the Model's Plan, Feature graph, Form or observations.
impl ModelPrinciple {
    pub(crate) fn header(&self, component: &str) -> Result<crate::collections::dataset::BaseFrame, FrameError> {
        Table::new(component)
            .text("id", [&self.spec.id.0])
            .text("kind", [kind_name(&self.spec.kind)])
            .text("input", [view_name(&self.spec.input)])
            .text("output", [view_name(&self.spec.output)])
            .opt_text("description", vec![self.spec.description.clone()])
            .text("force", [self.force.as_str()])
            .build_base()
    }

    pub(crate) fn read_header(
        row: crate::collections::dataset::core::table::Rows<'_>,
        seed: FeatStruct,
    ) -> Result<Self, FrameError> {
        row.one()?;
        let spec = ModelSpec {
            id: ModelId(row.text("id")?.remove(0)),
            kind: parse_kind(&row.text("kind")?[0])?,
            input: parse_view(&row.text("input")?[0])?,
            output: parse_view(&row.text("output")?[0])?,
            description: row.opt_text("description")?.remove(0),
        };
        let force = SeedForce::parse(&row.text("force")?[0])
            .ok_or_else(|| refused("invalid Seed force"))?;
        Ok(Self { spec, seed, force })
    }
}

/// A Feature is addressed by its ID within this saved Feature Component.
/// The same Feature can play a different part in another Model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelFeature {
    pub feature_id: FeatureId,
    pub role: ModelFeatureRole,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelFeatureRole {
    Uses,
    Seed(SeedForce),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelFrames {
    pub models: Vec<ModelRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelRecord {
    pub plan_id: Option<String>,
    pub spec: ModelSpec,
    pub schema: Option<MeaningSchema>,
    pub features: Vec<ModelFeature>,
}

impl ModelFrames {
    pub fn into_single(mut self) -> Result<ModelRecord, FrameError> {
        if self.models.len() != 1 {
            return Err(refused("expected exactly one Model"));
        }
        Ok(self.models.remove(0))
    }
}

impl ModelRecord {
    pub fn kind_name(&self) -> String {
        kind_name(&self.spec.kind)
    }
    pub fn input_name(&self) -> String {
        view_name(&self.spec.input)
    }
    pub fn output_name(&self) -> String {
        view_name(&self.spec.output)
    }

    pub fn form_attributes(&self) -> Result<Vec<(String, &'static str, Option<String>)>, FrameError> {
        let mut rows = FormRows::default();
        if let Some(schema) = &self.schema {
            flatten(schema, "", &mut rows)?;
        }
        Ok(rows.attributes)
    }

    pub fn seed_feature(&self) -> Option<(&str, SeedForce)> {
        self.features.iter().find_map(|f| match f.role {
            ModelFeatureRole::Seed(force) => Some((f.feature_id.as_str(), force)),
            ModelFeatureRole::Uses => None,
        })
    }

    /// Validate the links and borrow the Seed directly from its Feature.
    pub fn resolve_seed<'a>(
        &self,
        features: &'a FeatureFrames,
    ) -> Result<Option<&'a FeatStruct>, FrameError> {
        let by_id: BTreeMap<_, _> = features
            .features
            .iter()
            .map(|f| (f.feature_id.as_str(), f))
            .collect();
        if by_id.len() != features.features.len() {
            return Err(refused("duplicate Feature ID"));
        }
        let mut seed = None;
        for link in &self.features {
            let name = link.feature_id.as_str();
            let feature = by_id
                .get(name)
                .ok_or_else(|| refused(format!("missing Feature `{name}`")))?;
            if let ModelFeatureRole::Seed(_) = link.role {
                if seed.is_some() {
                    return Err(refused("a Model has more than one Seed Feature"));
                }
                if feature.status != "admitted" {
                    return Err(refused(format!("Seed Feature `{name}` was refused")));
                }
                let mark = feature
                    .featstruct
                    .as_ref()
                    .ok_or_else(|| refused(format!("Seed Feature `{name}` has no FeatStruct")))?;
                if let Some(form) = &self.schema {
                    if let Some(issue) = form.check(mark).first() {
                        return Err(refused(format!("Seed Feature `{name}`: {issue}")));
                    }
                }
                seed = Some(mark);
            }
        }
        Ok(seed)
    }
}

impl ConceptDriver for ModelFrames {
    const COMPONENT: &'static str = "model";
    const MOMENTS: Option<Triad<Moment>> = Some(Triad {
        a: Moment::new("What meanings does the Form license?", &[SPEC, FORM_ATTRIBUTES]),
        u: Moment::new(
            "Which marks are appropriate under the declared attributes and relations?",
            &[FORM_ATTRIBUTES, FORM_RELATIONS],
        ),
        m: Moment::new(
            "What further marks follow by agreement or subsumption?",
            &[FORM_ATTRIBUTES, FORM_RELATIONS, FORM_SORTS],
        ),
    });
    const SPEC_TABLE: Option<&'static str> = Some(SPEC);

    fn schemas() -> Vec<FrameSchema> {
        let text = || DataType::String;
        vec![
            FrameSchema::closed(
                SPEC,
                [
                    ("id", text()),
                    ("plan_id", text()),
                    ("kind", text()),
                    ("input", text()),
                    ("output", text()),
                    ("description", text()),
                    ("has_schema", DataType::Boolean),
                ],
            ),
            FrameSchema::closed(
                FORM_ATTRIBUTES,
                [
                    ("model_id", text()),
                    ("path", text()),
                    ("kind", text()),
                    ("value", text()),
                ],
            ),
            FrameSchema::closed(
                FORM_RELATIONS,
                [
                    ("model_id", text()),
                    ("scope", text()),
                    ("position", DataType::UInt64),
                    ("kind", text()),
                    ("left", text()),
                    ("right", text()),
                ],
            ),
            FrameSchema::closed(
                FORM_SORTS,
                [("model_id", text()), ("node", text()), ("above", text())],
            ),
            FrameSchema::closed(
                MODEL_FEATURES,
                [
                    ("model_id", text()),
                    ("feature_id", text()),
                    ("role", text()),
                    ("force", text()),
                ],
            ),
        ]
    }

    fn to_frames(&self) -> Result<ConceptFrames, FrameError> {
        let c = Self::COMPONENT;
        let mut rows = FormRows::default();
        let mut attributes = Vec::new();
        let mut relations = Vec::new();
        let mut sorts = Vec::new();
        let mut links = Vec::new();
        for model in &self.models {
            let id = model.spec.id.0.as_str();
            if let Some(schema) = &model.schema {
                flatten(schema, "", &mut rows)?;
                attributes.resize(rows.attributes.len(), id);
                relations.resize(rows.relations.len(), id);
                if let Some(taxonomy) = schema.taxonomy() {
                    let (nodes, parents) = taxonomy.dag().edge_columns();
                    sorts.extend(
                        nodes
                            .into_iter()
                            .zip(parents)
                            .map(|(node, parent)| (id, node, parent)),
                    );
                }
            }
            links.extend(model.features.iter().map(|link| (id, link)));
        }
        let links = Table::new(c)
            .text("model_id", links.iter().map(|(id, _)| *id))
            .text("feature_id", links.iter().map(|(_, f)| f.feature_id.as_str()))
            .text(
                "role",
                links.iter().map(|(_, f)| match f.role {
                    ModelFeatureRole::Uses => "uses",
                    ModelFeatureRole::Seed(_) => "seed",
                }),
            )
            .opt_text(
                "force",
                links
                    .iter()
                    .map(|(_, f)| match f.role {
                        ModelFeatureRole::Uses => None,
                        ModelFeatureRole::Seed(force) => Some(force.as_str().to_owned()),
                    })
                    .collect(),
            )
            .build_base()?;

        Ok(ConceptFrames::new()
            .with_base(
                SPEC,
                Table::new(c)
                    .text("id", self.models.iter().map(|m| &m.spec.id.0))
                    .opt_text("plan_id", self.models.iter().map(|m| m.plan_id.clone()).collect())
                    .text("kind", self.models.iter().map(ModelRecord::kind_name))
                    .text("input", self.models.iter().map(ModelRecord::input_name))
                    .text("output", self.models.iter().map(ModelRecord::output_name))
                    .opt_text(
                        "description",
                        self.models.iter().map(|m| m.spec.description.clone()).collect(),
                    )
                    .bool(
                        "has_schema",
                        self.models.iter().map(|m| m.schema.is_some()).collect(),
                    )
                    .build_base()?,
            )
            .with_base(
                FORM_ATTRIBUTES,
                Table::new(c)
                    .text("model_id", attributes)
                    .text("path", rows.attributes.iter().map(|r| r.0.clone()))
                    .text("kind", rows.attributes.iter().map(|r| r.1))
                    .opt_text("value", rows.attributes.iter().map(|r| r.2.clone()).collect())
                    .build_base()?,
            )
            .with_base(
                FORM_RELATIONS,
                Table::new(c)
                    .text("model_id", relations)
                    .text("scope", rows.relations.iter().map(|r| r.0.clone()))
                    .u64("position", rows.relations.iter().map(|r| r.1).collect())
                    .text("kind", rows.relations.iter().map(|r| r.2))
                    .text("left", rows.relations.iter().map(|r| r.3.clone()))
                    .text("right", rows.relations.iter().map(|r| r.4.clone()))
                    .build_base()?,
            )
            .with_base(
                FORM_SORTS,
                Table::new(c)
                    .text("model_id", sorts.iter().map(|r| r.0))
                    .text("node", sorts.iter().map(|r| &r.1))
                    .opt_text("above", sorts.into_iter().map(|r| r.2).collect())
                    .build_base()?,
            )
            .with_base(MODEL_FEATURES, links))
    }

    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError> {
        Self::check(frames)?;
        let c = Self::COMPONENT;

        let header = frames.rows(c, SPEC)?;
        let ids = header.distinct("id")?;
        let kinds = header.text("kind")?;
        let inputs = header.text("input")?;
        let outputs = header.text("output")?;
        let descriptions = header.opt_text("description")?;
        let plans = header.opt_text("plan_id")?;
        let has_schema = header.bool("has_schema")?;
        let mut models = Vec::with_capacity(ids.len());
        let mut forms = BTreeMap::new();
        for (i, id) in ids.iter().enumerate() {
            if id.is_empty() {
                return Err(refused("empty Model ID"));
            }
            models.push(ModelRecord {
                spec: ModelSpec {
                    id: ModelId(id.clone()),
                    kind: parse_kind(&kinds[i])?,
                    input: parse_view(&inputs[i])?,
                    output: parse_view(&outputs[i])?,
                    description: descriptions[i].clone(),
                },
                plan_id: plans[i].clone(),
                schema: None,
                features: Vec::new(),
            });
            if has_schema[i] {
                forms.insert(id.as_str(), SavedForm::default());
            }
        }
        let form = |id: &str| {
            refused(format!(
                "unknown Model `{id}` or Form rows exist but the Model has no Form"
            ))
        };
        let attrs = frames.rows(c, FORM_ATTRIBUTES)?;
        let paths = attrs.text("path")?;
        let kinds = attrs.text("kind")?;
        let values = attrs.opt_text("value")?;
        for (i, id) in attrs.text("model_id")?.iter().enumerate() {
            forms
                .get_mut(id.as_str())
                .ok_or_else(|| form(id))?
                .attributes
                .push((paths[i].clone(), kinds[i].clone(), values[i].clone()));
        }
        let rels = frames.rows(c, FORM_RELATIONS)?;
        let scopes = rels.text("scope")?;
        let positions = rels.u64("position")?;
        let kinds = rels.text("kind")?;
        let operands = rels.text_pairs("left", "right")?;
        for (i, id) in rels.text("model_id")?.iter().enumerate() {
            if kinds[i] != "agree" {
                return Err(refused(format!("`{}` is not a kind of relation", kinds[i])));
            }
            let (left, right) = &operands[i];
            forms
                .get_mut(id.as_str())
                .ok_or_else(|| form(id))?
                .relations
                .entry(scopes[i].clone())
                .or_default()
                .push((positions[i], left.clone(), right.clone()));
        }
        let sorts = frames.rows(c, FORM_SORTS)?;
        let nodes = sorts.text("node")?;
        let above = sorts.opt_text("above")?;
        for (i, id) in sorts.text("model_id")?.iter().enumerate() {
            forms
                .get_mut(id.as_str())
                .ok_or_else(|| form(id))?
                .sorts
                .push((nodes[i].clone(), above[i].clone()));
        }
        for model in &mut models {
            model.schema = forms
                .remove(model.spec.id.0.as_str())
                .map(SavedForm::decode)
                .transpose()?;
        }

        let mut owners: BTreeMap<_, _> = ids.iter().zip(models.iter_mut()).collect();
        let links = frames.rows(c, MODEL_FEATURES)?;
        let mut seen = BTreeSet::new();
        for (((owner, id), role), force) in links
            .text("model_id")?
            .into_iter()
            .zip(links.text("feature_id")?)
            .zip(links.text("role")?)
            .zip(links.opt_text("force")?)
        {
            let model = owners
                .get_mut(&owner)
                .ok_or_else(|| refused(format!("invalid Model Feature link `{owner}` to `{id}`")))?;
            if id.is_empty() || !seen.insert((owner, id.clone())) {
                return Err(refused(format!("empty or repeated Feature link `{id}`")));
            }
            let role = match (role.as_str(), force) {
                ("uses", None) => ModelFeatureRole::Uses,
                ("seed", Some(value)) if model.seed_feature().is_none() => ModelFeatureRole::Seed(
                    SeedForce::parse(&value)
                        .ok_or_else(|| refused(format!("`{value}` is not a force of the seed")))?,
                ),
                _ => {
                    return Err(refused(format!(
                        "invalid or repeated Model Feature role `{role}` for `{id}`"
                    )))
                }
            };
            model.features.push(ModelFeature {
                feature_id: id.into(),
                role,
            });
        }
        Ok(Self { models })
    }

    fn graph_sources(
        frames: &ConceptFrames,
        view: &str,
    ) -> Result<crate::collections::dataset::base_frame::graph_source::GraphSources, FrameError> {
        if view != "form" {
            return Err(refused(format!("unknown graph view `{view}`")));
        }
        let stored = Self::from_frames(frames)?;
        Model::form_graph(stored.models.iter().map(|m| {
            (
                &m.spec,
                m.schema.as_ref(),
                m.seed_feature().map(|(_, force)| force),
            )
        }))
    }
}

#[derive(Default)]
struct SavedForm {
    attributes: Vec<(String, String, Option<String>)>,
    relations: BTreeMap<String, Vec<(u64, String, String)>>,
    sorts: Vec<(String, Option<String>)>,
}

impl SavedForm {
    fn decode(self) -> Result<MeaningSchema, FrameError> {
        let mut relations = self.relations;
        let mut attributes: BTreeMap<String, (&str, BTreeSet<String>, Option<String>)> = BTreeMap::new();
        for (path, kind, value) in self.attributes {
            let kind: &'static str = ["atoms", "number", "flag", "sort", "node"]
                .into_iter()
                .find(|known| *known == kind)
                .ok_or_else(|| refused(format!("`{path}`: `{kind}` is not a kind of attribute")))?;
            let entry = attributes
                .entry(path.clone())
                .or_insert((kind, BTreeSet::new(), None));
            if entry.0 != kind {
                return Err(refused(format!(
                    "`{path}` is given as both `{}` and `{kind}`",
                    entry.0
                )));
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
                    return Err(refused(format!(
                        "`{path}` is a `{kind}` but carries the value `{value}`"
                    )))
                }
            }
        }
        let mut consumed = BTreeSet::new();
        let mut schema = build("", &attributes, &mut relations, &mut consumed)?;
        if let Some(orphan) = attributes.keys().find(|path| !consumed.contains(*path)) {
            return Err(refused(format!("attribute `{orphan}` has no node above it")));
        }
        if let Some(scope) = relations.keys().next() {
            return Err(refused(format!(
                "a relation is scoped to `{scope}`, which is not a node of the Form"
            )));
        }
        if !self.sorts.is_empty() {
            let hierarchy = Graph::from_edge_rows(self.sorts).map_err(|e| refused(e.to_string()))?;
            let taxonomy = Taxonomy::from_dag(hierarchy).map_err(|e| refused(e.to_string()))?;
            schema = MeaningSchema::from_parts(
                schema.entries().clone(),
                schema.relations().to_vec(),
                Some(taxonomy),
            );
        }
        Ok(schema)
    }
}

fn refused(ground: impl Into<String>) -> FrameError {
    FrameError::refused(ModelFrames::COMPONENT, ground)
}

// ---- the spec's kind and view, as names ---------------------------------------------------------------------

fn parse_kind(text: &str) -> Result<ModelKind, FrameError> {
    Ok(match text {
        "feature_model" => ModelKind::FeatureModel,
        "composite" => ModelKind::Composite,
        other => match other.strip_prefix("custom:") {
            Some(name) if !name.is_empty() => ModelKind::Custom(name.to_string()),
            _ => super::legacy::parse_kind(other)
                .ok_or_else(|| refused(format!("`{other}` is not a kind of Model")))?,
        },
    })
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
    if let Some(inner) = text
        .strip_prefix("mixed(")
        .and_then(|rest| rest.strip_suffix(')'))
    {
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
        let name = path
            .rsplit_once('.')
            .map_or(path.as_str(), |(_, last)| last)
            .to_string();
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::{col, lit};
    use crate::collections::dataset::core::frame::testing::{refusal, round_trip};
    use crate::collections::dataset::core::table::Rows;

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

    fn model() -> ModelFrames {
        ModelFrames {
            models: vec![ModelRecord {
                plan_id: None,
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
                features: vec![ModelFeature {
                    feature_id: "number".into(),
                    role: ModelFeatureRole::Seed(SeedForce::Focus),
                }],
            }],
        }
    }

    #[test]
    fn form_graph_queries_nested_attributes_meanings_relations_and_sorts() {
        use crate::collections::dataset::dsl::functions::graph::{matching, node, outgoing};
        let before = model();
        let frames = before.frames().unwrap();
        let fingerprint = frames.fingerprint();
        let graph = ModelFrames::graph_sources(&frames, "form")
            .unwrap()
            .collect_graph()
            .unwrap();
        assert!(graph.nodes().row_count() > 1);
        let query = crate::gql_return!(matching(node("a").with_label("Attribute"), [
            outgoing("r", node("v").with_label("Meaning")).with_type("ALLOWS"),
        ]); a.name as attribute, v.value as meaning);
        let result = frames.query::<ModelFrames>("form", query, None).unwrap();
        let rows = Rows::of_base("model", "result", &result);
        let pairs: BTreeSet<_> = rows
            .text("attribute")
            .unwrap()
            .into_iter()
            .zip(rows.text("meaning").unwrap())
            .collect();
        assert!(pairs.contains(&(s("subj.num"), s("sg"))));
        assert!(pairs.contains(&(s("num"), s("pl"))));
        let query = crate::gql_return!(matching(node("s").with_label("Sort"), [
            outgoing("r", node("p").with_label("Sort")).with_type("SUBTYPE_OF"),
        ]); s.name as sort, p.name as parent);
        let result = frames.query::<ModelFrames>("form", query, None).unwrap();
        let rows = Rows::of_base("model", "sorts", &result);
        let edges: BTreeSet<_> = rows
            .text("sort")
            .unwrap()
            .into_iter()
            .zip(rows.text("parent").unwrap())
            .collect();
        // Taxonomy adds its universal `bot` sort above the authored root.
        assert_eq!(
            edges,
            [
                ("N", "word"),
                ("V", "word"),
                ("NN", "N"),
                ("VBZ", "V"),
                ("word", "bot")
            ]
            .map(|(a, b)| (s(a), s(b)))
            .into_iter()
            .collect()
        );
        let query = crate::gql_return!(matching(node("a").with_label("Attribute"), [
            outgoing("r", node("s").with_label("Sort")).with_type("LICENSES_SORT"),
        ]); a.name as attribute, s.name as sort);
        let result = frames.query::<ModelFrames>("form", query, None).unwrap();
        let rows = Rows::of_base("model", "licenses", &result);
        assert_eq!(rows.text("attribute").unwrap(), ["pos"]);
        assert_eq!(rows.text("sort").unwrap(), ["word"]);

        let query = crate::gql_return!(matching(node("r").with_label("Relation"), [
            outgoing("edge", node("a").with_label("Attribute")).with_type("RIGHT_OPERAND"),
        ]); r.name as scope, a.name as attribute);
        let result = frames.query::<ModelFrames>("form", query, None).unwrap();
        let rows = Rows::of_base("model", "operands", &result);
        let pairs: BTreeSet<_> = rows
            .text("scope")
            .unwrap()
            .into_iter()
            .zip(rows.text("attribute").unwrap())
            .collect();
        assert_eq!(
            pairs,
            [("", "subj.num"), ("", "num"), ("subj.agr", "subj.agr.strong")]
                .map(|(scope, path)| (s(scope), s(path)))
                .into_iter()
                .collect()
        );

        let query = crate::gql_return!(matching(node("r").with_label("Relation"), []);
            r.name as scope, r.left as left, r.right as right);
        assert_eq!(
            frames
                .query::<ModelFrames>("form", query.clone(), None)
                .unwrap()
                .row_count(),
            3
        );
        assert!(frames
            .query::<ModelFrames>("unknown", query.clone(), None)
            .is_err());
        let bad = frames.replacing(
            SPEC,
            frames
                .get(SPEC)
                .unwrap()
                .with_columns(&[lit("invalid").alias("kind")])
                .unwrap(),
        );
        assert!(bad.query::<ModelFrames>("form", query, None).is_err());
        assert_eq!(frames.fingerprint(), fingerprint);
        assert_eq!(ModelFrames::from_frames(&frames).unwrap(), before);
    }

    #[test]
    fn form_graph_keeps_a_model_without_a_form_and_empty_attribute_domains() {
        use crate::collections::dataset::dsl::functions::graph::{matching, node};
        let mut stored = model();
        stored.models[0].schema = None;
        let frames = stored.frames().unwrap();
        let graph = ModelFrames::graph_sources(&frames, "form")
            .unwrap()
            .collect_graph()
            .unwrap();
        assert_eq!(graph.nodes().row_count(), 1);
        assert_eq!(graph.links().row_count(), 0);
        let query = crate::gql_return!(matching(node("m").with_label("Model"), []);
            m.name as model, m.input as input, m.output as output);
        let result = frames.query::<ModelFrames>("form", query, None).unwrap();
        assert_eq!(
            Rows::of_base("model", "result", &result).text("model").unwrap(),
            ["model:curation"]
        );
        stored.models[0].schema = Some(MeaningSchema::new().atoms("empty", Vec::<String>::new()));
        let graph = ModelFrames::graph_sources(&stored.frames().unwrap(), "form")
            .unwrap()
            .collect_graph()
            .unwrap();
        assert_eq!(graph.nodes().row_count(), 2);
        assert_eq!(graph.links().row_count(), 1);
    }

    #[test]
    fn a_model_its_form_and_its_feature_references_round_trip_through_frames() {
        let before = model();
        assert_eq!(
            before.frames().expect("frames").names().collect::<Vec<_>>(),
            [
                "model_spec",
                "form_attributes",
                "form_relations",
                "form_sorts",
                "model_features"
            ]
        );
        assert_eq!(round_trip(&before), before);
    }

    #[test]
    fn old_model_labels_survive_replay_and_remain_distinct_from_custom_names() {
        for (label, json) in [
            ("tagger", r#""Tagger""#),
            ("parser", r#""Parser""#),
            ("segmenter", r#""Segmenter""#),
            ("language_model", r#""LanguageModel""#),
            ("semantic", r#""Semantic""#),
            ("custom:tagger", r#"{"Custom":"tagger"}"#),
        ] {
            let kind: ModelKind = serde_json::from_str(json).unwrap();
            assert_eq!(kind_name(&kind), label);
            let mut stored = model();
            stored.models[0].spec.kind = kind;
            let restored = round_trip(&stored);
            assert_eq!(restored, stored);
            assert_eq!(
                serde_json::to_string(&restored.models[0].spec.kind).unwrap(),
                json
            );
        }
        assert!(parse_kind("unknown").is_err());
        assert!(serde_json::from_str::<ModelKind>(r#""Unknown""#).is_err());
    }

    #[test]
    fn restored_attributes_relations_and_sorts_determine_the_same_mark() {
        use crate::collections::dataset::model::{
            concept::fixtures::{hierarchical, mark},
            Inappropriate,
        };

        let mut original = model();
        original.models[0].schema = Some(hierarchical().agree("pos", "head.pos"));
        let restored = round_trip(&original);
        let proposed = mark("[pos='NNP', head=[pos='NNS']]");
        let conflict = mark("[pos='V', head=[pos='NNS']]");
        for stored in [&original, &restored] {
            let form = stored.models[0].schema.as_ref().unwrap();
            let typed = form.discriminate(&proposed).unwrap();
            assert_eq!(typed.at("head.pos").unwrap().licensed, &Meaning::Sort(s("N")));
            assert_eq!(typed.determined(), &mark("[pos='NNPS', head=[pos='NNPS']]"));
            assert_eq!(
                form.check(&conflict),
                [Inappropriate::Disagree {
                    left: s("pos"),
                    right: s("head.pos"),
                }]
            );
        }
    }

    #[test]
    fn a_model_with_no_form_and_no_essence_is_still_frames() {
        let bare = ModelFrames {
            models: vec![ModelRecord {
                plan_id: None,
                spec: ModelSpec {
                    id: ModelId(s("m")),
                    kind: ModelKind::FeatureModel,
                    input: ModelView::Features,
                    output: ModelView::Mixed(vec![]),
                    description: None,
                },
                schema: None,
                features: vec![],
            }],
        };
        assert_eq!(round_trip(&bare), bare);
        // A Form with nothing in it is not the same as no Form.
        let mut empty_form = bare.clone();
        empty_form.models[0].schema = Some(MeaningSchema::new());
        assert_eq!(
            round_trip(&empty_form).models[0].schema,
            Some(MeaningSchema::new())
        );
        assert_ne!(empty_form.fingerprint().unwrap(), bare.fingerprint().unwrap());
    }

    #[test]
    fn the_fingerprint_follows_the_spec_the_form_and_the_binding() {
        let base = model().fingerprint().unwrap();
        let mut other = model();
        other.models[0].features[0].feature_id = "other".into();
        assert_ne!(other.fingerprint().unwrap(), base);
        let mut other = model();
        other.models[0].schema = Some(form().flag("extra"));
        assert_ne!(other.fingerprint().unwrap(), base);
        let mut other = model();
        other.models[0].spec.id = ModelId(s("model:other"));
        assert_ne!(other.fingerprint().unwrap(), base);
    }

    #[test]
    fn frames_that_say_something_the_model_refuses_are_refused_with_their_ground() {
        let frames = model().frames().expect("frames");
        let set = |frame: &str, edit: crate::collections::dataframe::GDSExpr| {
            frames.replacing(frame, frames.get(frame).unwrap().with_columns(&[edit]).unwrap())
        };

        assert!(refusal::<ModelFrames>(&set("model_spec", lit("oracle").alias("kind")))
            .contains("`oracle` is not a kind of Model"));
        assert!(
            refusal::<ModelFrames>(&set("model_spec", lit("mixed(tokens").alias("input")))
                .contains("`mixed(tokens` is not a view of a Model")
        );

        // An attribute whose node was lost.
        let without_node = frames
            .get("form_attributes")
            .unwrap()
            .filter(col("path").neq(lit("subj")))
            .unwrap();
        assert!(
            refusal::<ModelFrames>(&frames.replacing("form_attributes", without_node))
                .contains("has no node above it")
        );

        // A relation scoped to a node that does not exist.
        assert!(
            refusal::<ModelFrames>(&set("form_relations", lit("ghost").alias("scope"))).contains("ghost")
        );

        // Form rows for a Model that says it has no Form.
        assert!(
            refusal::<ModelFrames>(&set("model_spec", lit(false).alias("has_schema")))
                .contains("but the Model has no Form")
        );

        assert!(
            refusal::<ModelFrames>(&set(MODEL_FEATURES, lit("other").alias("model_id")))
                .contains("invalid Model Feature link")
        );
        assert!(
            refusal::<ModelFrames>(&set(MODEL_FEATURES, lit("maybe").alias("force")))
                .contains("is not a force")
        );
        assert!(
            refusal::<ModelFrames>(&set(MODEL_FEATURES, lit("uses").alias("role")))
                .contains("invalid or repeated")
        );
    }

    #[test]
    fn shared_forms_keep_paths_sorts_and_relations_distinct() {
        let mut records = model();
        let mut second = records.models[0].clone();
        second.spec.id = ModelId(s("model:second"));
        second.schema = Some(form().number("second"));
        records.models.push(second);
        assert_eq!(round_trip(&records), records);
        let tables = records.frames().unwrap();
        ModelFrames::graph_sources(&tables, "form")
            .unwrap()
            .collect_graph()
            .unwrap();
        for table in [FORM_ATTRIBUTES, FORM_RELATIONS, FORM_SORTS] {
            let bad = tables
                .get(table)
                .unwrap()
                .with_columns(&[lit("unknown").alias("model_id")])
                .unwrap();
            assert!(refusal::<ModelFrames>(&tables.replacing(table, bad)).contains("unknown Model"));
        }
        records.models[1].spec.id = records.models[0].spec.id.clone();
        assert!(records.frames().is_err());
    }

    #[test]
    fn force_belongs_to_one_unique_seed_link() {
        let mut stored = model();
        assert_eq!(
            round_trip(&stored).models[0].seed_feature(),
            Some(("number", SeedForce::Focus))
        );
        let fingerprint = stored.fingerprint().unwrap();
        stored.models[0].features[0].role = ModelFeatureRole::Seed(SeedForce::Axiom);
        assert_ne!(stored.fingerprint().unwrap(), fingerprint);
        let duplicate = stored.models[0].features[0].clone();
        stored.models[0].features.push(duplicate);
        assert!(stored.frames().is_err());
        stored.models[0].features[1].feature_id = "another".into();
        assert!(stored.frames().is_err());
    }
}
