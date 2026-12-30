//! Model relates its Form to the evidence in a BaseFrame.
//! It reads realized meanings from the rows and supplies the Form
//! subgraph for Oculus GQL. See [`super::concept`], [`super::judgment`]
//! and [`super::syllogism`] for the Form.
//! The Component's saved representation lives in `frames`.
//!
//! In the Dataset design, a Component determines a subgraph as its Mark.
//! The Form view defines the Nodes and Links of the Model Mark for MATCH.
//! Shared views distinguish equal Form paths by Model ID.

use std::collections::BTreeSet;

use super::{Meaning, MeaningSchema, RealizedMeanings, Relation};
use super::core::{ModelKind, ModelSpec, ModelView};
use super::formed::{FormedFrame, Row, RowRefusal};
use super::seed::{one_test, SeedForce};
use crate::collections::dataframe::GDSExpr as Expr;
use crate::collections::dataset::base_frame::graph_source::{GraphSources, LinkSource, NodeSource};
use crate::collections::dataset::base_frame::BaseFrame;
use crate::collections::dataset::core::frame::FrameError;
use crate::collections::dataset::core::table::{Rows, Table};
use crate::collections::dataset::feature::{
    DerivedFeature, FeatStruct, FeatValue, Feature, JudgmentInput, SetOperation,
};
use crate::collections::dataset::meta_frame::{MetaFrame, MetaFrameError};
use crate::collections::dataset::plan::{Determination, Plan};

/// Read the BaseFrame's Node appearance for the Form. Missing and non-text
/// columns supply no valuation. Null cells do not assert a meaning.
pub(crate) fn realize_appearance(form: &MeaningSchema, base: &BaseFrame) -> RealizedMeanings {
    let rows = Rows::of_base("model", "appearance", base);
    form.realized_from(|attribute| {
        rows.opt_text(attribute)
            .ok()
            .map(|values| values.into_iter().flatten().collect())
    })
}

impl FormedFrame {
    /// Read the Node appearance under the Form, checking every row.
    pub fn over(form: MeaningSchema, base: &BaseFrame, key: Option<&str>) -> Result<Self, RowRefusal> {
        let formed = Self::define(form, key)?;
        if base.row_count() == 0 {
            return Ok(formed);
        }
        let columns = base
            .column_names()
            .into_iter()
            .map(|name| {
                let column = base.node().property(&name)?;
                Ok::<_, RowRefusal>((name, column))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let rows = (0..base.row_count()).map(|position| {
            columns
                .iter()
                .map(|(name, column)| Ok((name.clone(), cell_of(name, &column.get(position)?)?)))
                .collect::<Result<Row, RowRefusal>>()
        });
        formed.admit_rows(rows)
    }

    /// Build the typed BaseFrame appearance of the admitted rows.
    pub fn appearance(&self) -> Result<BaseFrame, RowRefusal> {
        let mut table = Table::new("model").with_height(self.len());
        for (attribute, meaning) in self.form().entries() {
            let cells = self.rows().iter().map(|row| row.get(attribute));
            table = match meaning {
                Meaning::Number => table.opt_i64(attribute, cells.map(|cell| match cell {
                    Some(FeatValue::Number(value)) => Some(*value),
                    _ => None,
                }).collect()),
                Meaning::Flag => table.opt_bool(attribute, cells.map(|cell| match cell {
                    Some(FeatValue::Bool(value)) => Some(*value),
                    _ => None,
                }).collect()),
                _ => table.opt_text(attribute, cells.map(|cell| match cell {
                    Some(FeatValue::Text(value)) => Some(value.clone()),
                    _ => None,
                }).collect()),
            };
        }
        table.build_base().map_err(RowRefusal::Frame)
    }
}

fn cell_of(
    column: &str,
    cell: &crate::collections::dataframe::pl::AnyValue<'_>,
) -> Result<FeatValue, RowRefusal> {
    use crate::collections::dataframe::pl::AnyValue;
    Ok(match cell {
        AnyValue::Null => FeatValue::Null,
        AnyValue::String(text) => FeatValue::Text((*text).to_string()),
        AnyValue::StringOwned(text) => FeatValue::Text(text.to_string()),
        AnyValue::Boolean(flag) => FeatValue::Bool(*flag),
        AnyValue::Int64(n) => FeatValue::Number(*n),
        AnyValue::Int32(n) => FeatValue::Number(i64::from(*n)),
        AnyValue::UInt32(n) => FeatValue::Number(i64::from(*n)),
        other => {
            return Err(RowRefusal::Dtype {
                column: column.to_string(),
                dtype: other.dtype().to_string(),
            })
        }
    })
}

/// A Model's specification, Form, Essence and Seed force.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Model {
    pub spec: ModelSpec,
    /// The Form: which meanings the faculty can disclose.
    pub schema: Option<MeaningSchema>,
    /// The Essence its doing has evidenced.
    pub essence: Option<FeatStruct>,
    /// How to interpret the Seed when judging rows.
    pub seed_force: SeedForce,
}

impl Model {
    /// A classifier asks whether each row falls under the given sort.
    /// Other sorts lie outside its focus. They do not contradict an axiom.
    pub fn of_sort(
        id: &str,
        form: MeaningSchema,
        attribute: &str,
        sort: &str,
    ) -> Result<Self, MetaFrameError> {
        let model = Self {
            spec: ModelSpec::features(id),
            schema: Some(form),
            essence: Some(FeatStruct::dict(
                [(attribute.into(), FeatValue::text(sort))].into(),
            )),
            seed_force: SeedForce::Focus,
        };
        model.row_predicate(id)?;
        Ok(model)
    }

    /// Read this Model's evidenced sort as a predicate in a larger Plan.
    /// Keep the sentence with the computation so the receiving Form can
    /// judge it. The extension includes every subsort in the source Form.
    pub fn as_feature(&self, name: &str) -> Result<JudgmentInput, MetaFrameError> {
        Ok(self.row_predicate(name)?.1)
    }

    /// Use the Model's sort as the first row predicate under its Form.
    /// The predicate keeps its mark without asserting it of the whole Model.
    pub fn derive(
        &self,
        name: &str,
        apply: impl FnOnce(Expr) -> Expr,
    ) -> Result<DerivedFeature, MetaFrameError> {
        let (form, predicate) = self.row_predicate(&self.spec.id.0)?;
        predicate.derive_under(form, name, apply)
    }

    /// Combine two sort predicates pointwise over the same rows. A shared
    /// Form gives both predicates the same interpretation of attributes and
    /// subsorts. The resulting Feature makes no claim to be a named sort.
    pub fn combine(
        &self,
        op: SetOperation,
        other: &Self,
        name: &str,
    ) -> Result<DerivedFeature, MetaFrameError> {
        if self == other {
            return self.derive(name, |x| op.apply(x.clone(), x));
        }
        let (form, left) = self.row_predicate(&self.spec.id.0)?;
        let (other_form, right) = other.row_predicate(&other.spec.id.0)?;
        if form != other_form {
            return Err(MetaFrameError::InvalidDerivation {
                feature: name.into(),
                reason: "set predicates must share one Form".into(),
            });
        }
        DerivedFeature::combine_predicates(form, left, op, right, name)
    }

    fn row_predicate(&self, name: &str) -> Result<(&MeaningSchema, JudgmentInput), MetaFrameError> {
        if self.spec.id.0.is_empty() {
            return Err(MetaFrameError::MissingModel);
        }
        let invalid = |reason: &str| MetaFrameError::InvalidPredicate {
            model: self.spec.id.0.clone(),
            reason: reason.into(),
        };
        let mark = self
            .essence
            .as_ref()
            .ok_or_else(|| invalid("missing essence"))?;
        let (attribute, sort) = one_test(mark)
            .ok_or_else(|| invalid("expected one attribute test such as [kind='cat']"))?;
        let form = self
            .schema
            .as_ref()
            .ok_or_else(|| invalid("missing Form"))?;
        if !matches!(form.entries().get(&attribute), Some(Meaning::Sort(_))) || !form.admits(mark) {
            return Err(invalid(&format!(
                "the Form does not license {attribute} = {sort}"
            )));
        }
        let taxonomy = form
            .taxonomy()
            .filter(|t| t.contains(&sort))
            .ok_or_else(|| invalid(&format!("no hierarchy for sort `{sort}`")))?;
        let feature = Feature::membership(name, &attribute, &taxonomy.cases(&sort));
        Ok((
            form,
            JudgmentInput::optional(feature, mark.clone()).of_each_row(),
        ))
    }

    fn predicate_frame(&self) -> Result<MetaFrame, MetaFrameError> {
        let name = &self.spec.id.0;
        let (schema, predicate) = self.row_predicate(name)?;
        let frame = MetaFrame::build_seeded(
            self.spec.clone(),
            name,
            self.seed_force,
            vec![predicate],
            Plan::from_var("cases").named(name),
        )?
        .with_schema(schema.clone());
        Ok(frame.require_prediction(name))
    }
}

impl Determination for Model {
    fn fit(&self, observations: &BaseFrame) -> Result<MetaFrame, MetaFrameError> {
        self.predicate_frame()?.fit(observations)
    }

    fn predict(&self, cases: &BaseFrame) -> Result<BaseFrame, MetaFrameError> {
        self.predicate_frame()?.predict(cases)
    }
}

impl Model {
    /// Supply the Form subgraph as Node and Link sources for MATCH.
    pub fn form_sources(&self) -> Result<GraphSources, FrameError> {
        Self::form_graph(std::iter::once((&self.spec, self.schema.as_ref(), self.essence.as_ref().map(|_| self.seed_force))))
    }

    pub(super) fn form_graph<'a>(
        models: impl ExactSizeIterator<Item = (&'a ModelSpec, Option<&'a MeaningSchema>, Option<SeedForce>)>,
    ) -> Result<GraphSources, FrameError> {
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
        let mut inputs = Vec::new();
        let mut outputs = Vec::new();
        let mut descriptions = Vec::new();
        let mut forces = Vec::new();
        let single = models.len() == 1;
        for (spec, schema, force) in models {
            let prefix = if single { String::new() } else { format!("{}:{}:", spec.id.0.len(), spec.id.0) };
            let mut add_node = |id: String,
                                label: &str,
                                name: String,
                                kind: String,
                                value: Option<String>,
                                left: Option<String>,
                                right: Option<String>| {
                ids.push(format!("{prefix}{id}"));
                labels.push(label.into());
                names.push(name);
                kinds.push(kind);
                values.push(value);
                lefts.push(left);
                rights.push(right);
            };
            let mut add_link = |source: String, relation: &str, target: String| {
                sources.push(format!("{prefix}{source}"));
                targets.push(format!("{prefix}{target}"));
                relations.push(relation.into());
            };
            add_node(
                "model".into(),
                "Model",
                spec.id.0.clone(),
                kind_name(&spec.kind),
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
            if let Some(schema) = schema {
                flatten(schema, "", &mut rows)?;
                if let Some(taxonomy) = schema.taxonomy() {
                    let (nodes, aboves) = taxonomy.dag().edge_columns();
                    sort_rows = nodes.into_iter().zip(aboves).collect();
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
            inputs.push(Some(view_name(&spec.input)));
            outputs.push(Some(view_name(&spec.output)));
            descriptions.push(spec.description.clone());
            forces.push(force.map(|value| value.as_str().to_owned()));
            for column in [&mut inputs, &mut outputs, &mut descriptions, &mut forces] {
                column.resize(ids.len(), None);
            }
        }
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
            .build_base()?;
        let links = Table::new("model")
            .positions("position", sources.len())
            .text("id", (0..sources.len()).map(|i| format!("link:{i}")))
            .text("source", sources)
            .text("target", targets)
            .text("kind", relations)
            .build_base()?;
        Ok(GraphSources::new(
            NodeSource::from_lazy(nodes.scan_appearance())?,
            LinkSource::from_lazy(links.scan_appearance())?,
        ))
    }
}

fn refused(ground: impl Into<String>) -> FrameError {
    FrameError::refused("model", ground)
}

pub(super) fn kind_name(kind: &ModelKind) -> String {
    match kind {
        ModelKind::Legacy(kind) => kind.frame_name().into(),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appearance_supplies_only_text_evidence_for_atom_and_sort_attributes() {
        let form = MeaningSchema::new()
            .atoms("pos", ["noun"])
            .atoms("nulls", ["noun"])
            .atoms("missing", ["noun"])
            .atoms("wrong_type", ["noun"]);
        let base = Table::new("model")
            .opt_text("pos", vec![Some("noun".into()), None, Some("noun".into()), Some("purple".into())])
            .opt_text("nulls", vec![None; 4])
            .u64("wrong_type", vec![1, 2, 3, 4])
            .build_base()
            .unwrap();

        let realized = realize_appearance(&form, &base);
        assert_eq!(realized.attributes().collect::<Vec<_>>(), ["nulls", "pos"]);
        assert_eq!(realized.values("nulls"), Some(&BTreeSet::new()));
        assert_eq!(realized.values("pos"), Some(&BTreeSet::from(["noun".into(), "purple".into()])));
    }
}
