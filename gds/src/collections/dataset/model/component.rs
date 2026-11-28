//! The Model Component of MetaFrame and its declared Form subgraph.
//!
//! In the Dataset design, a Component determines a subgraph as its Mark.
//! The Form view defines the Nodes and Links of the Model Mark for MATCH.
//! Their identities are local to this view of one Model.

use std::collections::BTreeSet;

use super::appropriateness::{Meaning, MeaningSchema, Relation};
use super::core::{ModelKind, ModelSpec, ModelView};
use super::seed::SeedForce;
use crate::collections::dataset::base_frame::graph_source::{GraphSources, LinkSource, NodeSource};
use crate::collections::dataset::core::frame::FrameError;
use crate::collections::dataset::core::table::{Rows, Table};
use crate::collections::dataset::feature::featstruct::FeatStruct;

/// The Model state carried forward from a MetaFrame stage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Model {
    pub spec: ModelSpec,
    /// The Form: which meanings the faculty can disclose.
    pub schema: Option<MeaningSchema>,
    /// The Essence its doing has evidenced.
    pub essence: Option<FeatStruct>,
    /// What the seed asserts of the rows; carried, so the next stage means what this one did.
    pub seed_force: SeedForce,
}

impl Model {
    /// Supply the Form subgraph as Node and Link sources for MATCH.
    pub fn form_sources(&self) -> Result<GraphSources, FrameError> {
        let mut ids = Vec::<String>::new();
        let mut labels = Vec::<String>::new();
        let mut names = Vec::<String>::new();
        let mut kinds = Vec::<String>::new();
        let mut values = Vec::<Option<String>>::new();
        let mut lefts = Vec::<Option<String>>::new();
        let mut rights = Vec::<Option<String>>::new();
        let mut sources = Vec::<String>::new();
        let mut targets = Vec::<String>::new();
        let mut relations = Vec::<String>::new();
        let mut add_node = |id: String,
                            label: &str,
                            name: String,
                            kind: String,
                            value: Option<String>,
                            left: Option<String>,
                            right: Option<String>| {
            ids.push(id);
            labels.push(label.into());
            names.push(name);
            kinds.push(kind);
            values.push(value);
            lefts.push(left);
            rights.push(right);
        };
        let mut add_link = |source: String, relation: &str, target: String| {
            sources.push(source);
            targets.push(target);
            relations.push(relation.into());
        };
        add_node(
            "model".into(),
            "Model",
            self.spec.id.0.clone(),
            kind_name(&self.spec.kind),
            None,
            None,
            None,
        );
        let owner = |path: &str| {
            if path.is_empty() {
                "model".to_string()
            } else {
                format!("attribute:{path}")
            }
        };
        let mut rows = FormRows::default();
        let mut sort_rows = Vec::new();
        if let Some(schema) = &self.schema {
            flatten(schema, "", &mut rows)?;
            if let Some(taxonomy) = schema.taxonomy() {
                let table = taxonomy
                    .to_frame()
                    .map_err(|error| refused(error.to_string()))?;
                let rows = Rows::of("model", "form_sorts", &table);
                sort_rows = rows
                    .text("node")?
                    .into_iter()
                    .zip(rows.opt_text("above")?)
                    .collect();
            }
        }
        let mut seen = BTreeSet::new();
        let mut sort_references = Vec::new();
        for (index, (path, kind, value)) in rows.attributes.into_iter().enumerate() {
            let id = owner(&path);
            if seen.insert(path.clone()) {
                add_node(
                    id.clone(),
                    "Attribute",
                    path.clone(),
                    kind.into(),
                    None,
                    None,
                    None,
                );
                let parent = path.rsplit_once('.').map_or("", |(parent, _)| parent);
                add_link(owner(parent), "HAS_ATTRIBUTE", id.clone());
            }
            if let Some(value) = value {
                if kind == "sort" {
                    sort_references.push((id.clone(), value.clone()));
                }
                // One node per permitted meaning occurrence: values in different
                // attributes are not silently identified with each other.
                let meaning = format!("meaning:{index}");
                add_node(
                    meaning.clone(),
                    "Meaning",
                    value.clone(),
                    kind.into(),
                    Some(value),
                    None,
                    None,
                );
                add_link(id, "ALLOWS", meaning);
            }
        }
        for (index, (scope, _, kind, left, right)) in rows.relations.into_iter().enumerate() {
            let id = format!("relation:{index}");
            // Agreement is an Object node with properties. These are declared
            // constraints, not assertions that a particular observation satisfies them.
            add_node(
                id.clone(),
                "Relation",
                scope.clone(),
                kind.into(),
                None,
                Some(left.clone()),
                Some(right.clone()),
            );
            add_link(owner(&scope), "HAS_RELATION", id.clone());
            // Operands are relative to the Form that declares the agreement.
            for (side, path) in [("LEFT_OPERAND", left), ("RIGHT_OPERAND", right)] {
                let path = if scope.is_empty() {
                    path
                } else {
                    format!("{scope}.{path}")
                };
                if seen.contains(&path) {
                    add_link(id.clone(), side, owner(&path));
                }
            }
        }
        let mut sorts = BTreeSet::new();
        for (sort, above) in sort_rows {
            for name in std::iter::once(sort.clone()).chain(above.clone()) {
                if sorts.insert(name.clone()) {
                    let id = format!("sort:{name}");
                    add_node(id.clone(), "Sort", name, "sort".into(), None, None, None);
                    add_link("model".into(), "HAS_SORT", id);
                }
            }
            if let Some(above) = above {
                add_link(
                    format!("sort:{sort}"),
                    "SUBTYPE_OF",
                    format!("sort:{above}"),
                );
            }
        }
        // Keep the stored declaration inspectable even when its reference is unresolved.
        for (attribute, sort) in sort_references {
            if sorts.contains(&sort) {
                add_link(attribute, "LICENSES_SORT", format!("sort:{sort}"));
            }
        }
        let root_property = |value: Option<String>| {
            std::iter::once(value)
                .chain(std::iter::repeat_n(None, ids.len() - 1))
                .collect()
        };
        let inputs = root_property(Some(view_name(&self.spec.input)));
        let outputs = root_property(Some(view_name(&self.spec.output)));
        let descriptions = root_property(self.spec.description.clone());
        let forces = root_property(Some(self.seed_force.as_str().into()));
        let nodes = Table::new("model")
            .text("id", ids)
            .text("label", labels)
            .text("name", names)
            .text("kind", kinds)
            .opt_text("value", values)
            .opt_text("left", lefts)
            .opt_text("right", rights)
            .opt_text("input", inputs)
            .opt_text("output", outputs)
            .opt_text("description", descriptions)
            .opt_text("seed_force", forces)
            .build()?;
        let links = Table::new("model")
            .positions("position", sources.len())
            .text("id", (0..sources.len()).map(|i| format!("link:{i}")))
            .text("source", sources)
            .text("target", targets)
            .text("kind", relations)
            .build()?;
        Ok(GraphSources::new(
            NodeSource::from_lazy(nodes.lazy())?,
            LinkSource::from_lazy(links.lazy())?,
        ))
    }
}

fn refused(ground: impl Into<String>) -> FrameError {
    FrameError::refused("model", ground)
}

pub(super) fn kind_name(kind: &ModelKind) -> String {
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

pub(super) fn view_name(view: &ModelView) -> String {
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

#[derive(Default)]
pub(super) struct FormRows {
    pub(super) attributes: Vec<(String, &'static str, Option<String>)>,
    pub(super) relations: Vec<(String, u64, &'static str, String, String)>,
}

pub(super) fn flatten(
    schema: &MeaningSchema,
    prefix: &str,
    rows: &mut FormRows,
) -> Result<(), FrameError> {
    for (position, relation) in schema.relations().iter().enumerate() {
        let Relation::Agree { left, right } = relation;
        rows.relations.push((
            prefix.to_string(),
            position as u64,
            "agree",
            left.clone(),
            right.clone(),
        ));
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
            Meaning::Atoms(atoms) if atoms.is_empty() => {
                rows.attributes.push((path, "atoms", None))
            }
            Meaning::Atoms(atoms) => {
                for atom in atoms {
                    rows.attributes
                        .push((path.clone(), "atoms", Some(atom.clone())));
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
