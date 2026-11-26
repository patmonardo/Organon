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
//! | `seed_input`, `seed_outside`, `seed_unknown` | The input Seed check, its evidence, and the rows outside or unknown. |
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
use crate::collections::dataset::core::taxonomy::Taxonomy;
use crate::collections::dataset::model::appropriateness::{Meaning, MeaningSchema, Relation};
use crate::collections::dataset::model::seed::SeedForce;
use crate::collections::dataframe::GDSDataFrame;
use crate::collections::dataset::model::seed::{Evidence, OutsideSeed, SeedCheck, SeedReadError, UnknownSeed};
use crate::collections::dataset::model::{ModelId, ModelKind, ModelSpec, ModelView};

const MODEL: &str = "model";
const FORM_ATTRIBUTES: &str = "form_attributes";
const FORM_RELATIONS: &str = "form_relations";
const FORM_SORTS: &str = "form_sorts";
const STRUCTURE_NODES: &str = "structure_nodes";
const STRUCTURE_EDGES: &str = "structure_edges";

const SEED_INPUT: &str = "seed_input";
const SEED_OUTSIDE: &str = "seed_outside";
const SEED_UNKNOWN: &str = "seed_unknown";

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
    /// The seed checked against the Model's **input** when the stage ran (`None` if not recorded): the empirical standing of
    /// the axiom, with the evidence it was made over (full or preview, and the fingerprint of exactly the rows seen), so it
    /// can be verified against its source. `Err` is the ground on which the seed could not be read.
    pub seed_input: Option<Result<SeedCheck, SeedReadError>>,
    /// The essence its doing evidenced.
    pub essence: Option<FeatStruct>,
}

impl ModelFrames {
    /// The Model owns the interpretation of a materialized stage; folders only
    /// transport the resulting Object Frames.
    pub fn from_materialization(
        stage: &crate::collections::dataset::meta_frame::MetaFrameMaterialization,
    ) -> Self {
        let persistent = stage.persistent_model();
        Self {
            spec: persistent.spec,
            schema: persistent.schema,
            seed: stage.meta_frame().essence().seed.clone(),
            seed_force: persistent.seed_force,
            seed_input: stage.history().last().and_then(|record| record.seed_input.clone()),
            essence: persistent.essence,
        }
    }
}

/// Query projection only: the authoritative representation remains the Model's
/// Object Frames. IDs are local to this one-Model graph and namespaced by role.
fn form_graph(frames: &ConceptFrames) -> Result<crate::collections::dataset::base_frame::graph_source::GraphSources, FrameError> {
    use crate::collections::dataset::base_frame::graph_source::{GraphSources, LinkSource, NodeSource};
    let model = ModelFrames::from_frames(frames)?;
    let c = ModelFrames::CONCEPT;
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
    let mut add_node = |id: String, label: &str, name: String, kind: String,
                        value: Option<String>, left: Option<String>, right: Option<String>| {
        ids.push(id); labels.push(label.into()); names.push(name); kinds.push(kind);
        values.push(value); lefts.push(left); rights.push(right);
    };
    let mut add_link = |source: String, relation: &str, target: String| {
        sources.push(source); targets.push(target); relations.push(relation.into());
    };
    add_node("model".into(), "Model", model.spec.id.0.clone(), kind_name(&model.spec.kind), None, None, None);
    let owner = |path: &str| if path.is_empty() { "model".to_string() } else { format!("attribute:{path}") };
    let attrs = Rows::of(c, FORM_ATTRIBUTES, frames.get(FORM_ATTRIBUTES).expect("validated"));
    let mut seen = BTreeSet::new();
    for (index, ((path, kind), value)) in attrs.text("path")?.into_iter()
        .zip(attrs.text("kind")?).zip(attrs.opt_text("value")?).enumerate() {
        let id = owner(&path);
        if seen.insert(path.clone()) {
            add_node(id.clone(), "Attribute", path.clone(), kind.clone(), None, None, None);
            let parent = path.rsplit_once('.').map_or("", |(parent, _)| parent);
            add_link(owner(parent), "HAS_ATTRIBUTE", id.clone());
        }
        if let Some(value) = value {
            // One node per permitted meaning occurrence: values in different
            // attributes are not silently identified with each other.
            let meaning = format!("meaning:{index}");
            add_node(meaning.clone(), "Meaning", value.clone(), kind, Some(value), None, None);
            add_link(id, "ALLOWS", meaning);
        }
    }
    let rows = Rows::of(c, FORM_RELATIONS, frames.get(FORM_RELATIONS).expect("validated"));
    for (index, (((scope, kind), left), right)) in rows.text("scope")?.into_iter()
        .zip(rows.text("kind")?).zip(rows.text("left")?).zip(rows.text("right")?).enumerate() {
        let id = format!("relation:{index}");
        // Agreement is an Object node with properties. These are declared
        // constraints, not assertions that a particular observation satisfies them.
        add_node(id.clone(), "Relation", scope.clone(), kind, None, Some(left), Some(right));
        add_link(owner(&scope), "HAS_RELATION", id);
    }
    let rows = Rows::of(c, FORM_SORTS, frames.get(FORM_SORTS).expect("validated"));
    let mut sorts = BTreeSet::new();
    for (sort, above) in rows.text("node")?.into_iter().zip(rows.opt_text("above")?) {
        for name in std::iter::once(sort.clone()).chain(above.clone()) {
            if sorts.insert(name.clone()) {
                let id = format!("sort:{name}");
                add_node(id.clone(), "Sort", name, "sort".into(), None, None, None);
                add_link("model".into(), "HAS_SORT", id);
            }
        }
        if let Some(above) = above {
            add_link(format!("sort:{sort}"), "SUBTYPE_OF", format!("sort:{above}"));
        }
    }
    let root_property = |value: Option<String>| std::iter::once(value)
        .chain(std::iter::repeat_n(None, ids.len() - 1)).collect();
    let inputs = root_property(Some(view_name(&model.spec.input)));
    let outputs = root_property(Some(view_name(&model.spec.output)));
    let descriptions = root_property(model.spec.description.clone());
    let forces = root_property(Some(model.seed_force.as_str().into()));
    let nodes = Table::new(c).text("id", ids).text("label", labels)
        .text("name", names).text("kind", kinds).opt_text("value", values)
        .opt_text("left", lefts).opt_text("right", rights)
        .opt_text("input", inputs).opt_text("output", outputs)
        .opt_text("description", descriptions).opt_text("seed_force", forces).build()?;
    let links = Table::new(c).positions("position", sources.len())
        .text("id", (0..sources.len()).map(|i| format!("link:{i}")))
        .text("source", sources).text("target", targets).text("kind", relations).build()?;
    Ok(GraphSources::new(NodeSource::from_lazy(nodes.lazy())?, LinkSource::from_lazy(links.lazy())?))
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

// ---- the standing of the seed against the Model's input -----------------------------------------------------------------

const CHECKED: &str = "checked";
const UNREADABLE: &str = "unreadable";

/// The standing as three frames: one summary row (none when no standing was recorded), the counterexamples, and the rows unknown.
fn seed_input_frames(
    concept: &str,
    standing: &Option<Result<SeedCheck, SeedReadError>>,
) -> Result<(GDSDataFrame, GDSDataFrame, GDSDataFrame), FrameError> {
    let mut outside = (Vec::<u64>::new(), Vec::<String>::new(), Vec::<String>::new());
    let mut unknown = (Vec::<u64>::new(), Vec::<String>::new());
    let summary = match standing {
        None => Table::new(concept)
            .text("status", Vec::<String>::new())
            .opt_text("ground", vec![])
            .opt_bool("preview", vec![])
            .opt_u64("rows_checked", vec![])
            .opt_u64("source_rows", vec![])
            .opt_text("fingerprint", vec![])
            .opt_u64("holds", vec![])
            .opt_text("column_missing", vec![]),
        Some(Err(error)) => Table::new(concept)
            .text("status", [UNREADABLE.to_string()])
            .opt_text("ground", vec![Some(error.ground.clone())])
            .opt_bool("preview", vec![Some(error.evidence.preview)])
            .opt_u64("rows_checked", vec![Some(error.evidence.rows_checked as u64)])
            .opt_u64("source_rows", vec![Some(error.evidence.source_rows as u64)])
            .opt_text("fingerprint", vec![Some(error.evidence.fingerprint.clone())])
            .opt_u64("holds", vec![None])
            .opt_text("column_missing", vec![None]),
        Some(Ok(check)) => {
            let evidence = check.evidence.as_ref().ok_or_else(|| {
                refused("a stored standing of the seed must record the evidence it was made over (full or preview, and the fingerprint)")
            })?;
            for row in &check.outside {
                outside.0.push(row.row as u64);
                outside.1.push(row.value.clone());
                outside.2.push(row.ground.clone());
            }
            for row in &check.unknown {
                unknown.0.push(row.row as u64);
                unknown.1.push(row.ground.clone());
            }
            Table::new(concept)
                .text("status", [CHECKED.to_string()])
                .opt_text("ground", vec![None])
                .opt_bool("preview", vec![Some(evidence.preview)])
                .opt_u64("rows_checked", vec![Some(check.rows as u64)])
                .opt_u64("source_rows", vec![Some(evidence.source_rows as u64)])
                .opt_text("fingerprint", vec![Some(evidence.fingerprint.clone())])
                .opt_u64("holds", vec![Some(check.holds as u64)])
                .opt_text("column_missing", vec![check.column_missing.clone()])
        }
    };
    Ok((
        summary.build()?,
        Table::new(concept).u64("row", outside.0).text("value", outside.1).text("ground", outside.2).build()?,
        Table::new(concept).u64("row", unknown.0).text("ground", unknown.1).build()?,
    ))
}

/// Read the standing back, checking it as it is read: the evidence must be coherent (a full check saw the whole source; no more rows
/// seen than the source has), every row listed must be a row that was seen, none twice or in both lists, and the counts must add up.
fn read_seed_input(frames: &ConceptFrames, has_seed: bool) -> Result<Option<Result<SeedCheck, SeedReadError>>, FrameError> {
    let c = ModelFrames::CONCEPT;
    let summary = frames.rows(c, SEED_INPUT)?;
    let (outside, unknown) = (frames.rows(c, SEED_OUTSIDE)?, frames.rows(c, SEED_UNKNOWN)?);
    if summary.is_empty() {
        if !outside.is_empty() || !unknown.is_empty() {
            return Err(refused("the standing of the seed has rows, but no summary"));
        }
        return Ok(None);
    }
    summary.one()?;
    if !has_seed {
        return Err(refused("a standing of the seed is stored, but the Model has no seed"));
    }
    let status = summary.text("status")?.remove(0);
    let ground = summary.opt_text("ground")?.remove(0);
    if status == UNREADABLE {
        let ground = ground.ok_or_else(|| refused("an unreadable seed is stored without its ground"))?;
        if !outside.is_empty() || !unknown.is_empty() {
            return Err(refused("a seed that could not be read has counterexamples or unknown rows"));
        }
        if summary.opt_u64("holds")?.remove(0).is_some() || summary.opt_text("column_missing")?.remove(0).is_some() {
            return Err(refused("an unreadable seed has checked-row results"));
        }
        let preview = summary.opt_bool("preview")?.remove(0).ok_or_else(|| refused("an unreadable standing does not say whether it was a preview"))?;
        let rows_checked = summary.opt_u64("rows_checked")?.remove(0).ok_or_else(|| refused("an unreadable standing has no rows checked"))?;
        let source_rows = summary.opt_u64("source_rows")?.remove(0).ok_or_else(|| refused("an unreadable standing has no source row count"))?;
        let fingerprint = summary.opt_text("fingerprint")?.remove(0).filter(|print| !print.is_empty())
            .ok_or_else(|| refused("an unreadable standing has no input fingerprint"))?;
        if rows_checked > source_rows || (!preview && rows_checked != source_rows) {
            return Err(refused("an unreadable standing has incoherent input row counts"));
        }
        return Ok(Some(Err(SeedReadError {
            ground,
            evidence: Evidence { preview, rows_checked: rows_checked as usize, source_rows: source_rows as usize, fingerprint },
        })));
    }
    if status != CHECKED {
        return Err(refused(format!("`{status}` is not the status of a standing (`{CHECKED}` or `{UNREADABLE}`)")));
    }
    if ground.is_some() {
        return Err(refused("a checked standing carries a ground"));
    }
    let need = |what: &str, value: Option<u64>| value.ok_or_else(|| refused(format!("a checked standing has no `{what}`")));
    let rows_checked = need("rows_checked", summary.opt_u64("rows_checked")?.remove(0))?;
    let source_rows = need("source_rows", summary.opt_u64("source_rows")?.remove(0))?;
    let holds = need("holds", summary.opt_u64("holds")?.remove(0))?;
    let preview = summary
        .opt_bool("preview")?
        .remove(0)
        .ok_or_else(|| refused("a checked standing does not say whether it was a preview"))?;
    let fingerprint = summary
        .opt_text("fingerprint")?
        .remove(0)
        .filter(|print| !print.is_empty())
        .ok_or_else(|| refused("a checked standing has no fingerprint of the rows it saw"))?;
    let column_missing = summary.opt_text("column_missing")?.remove(0);

    if rows_checked > source_rows {
        return Err(refused(format!("the check saw {rows_checked} rows of a source of {source_rows}")));
    }
    if !preview && rows_checked != source_rows {
        return Err(refused(format!("a full check saw {rows_checked} of {source_rows} rows: only a preview sees part of the source")));
    }

    let (outside_rows, outside_values, outside_grounds) =
        (outside.u64("row")?, outside.text("value")?, outside.text("ground")?);
    let (unknown_rows, unknown_grounds) = (unknown.u64("row")?, unknown.text("ground")?);
    let strictly_within = |rows: &[u64], what: &str| -> Result<(), FrameError> {
        for pair in rows.windows(2) {
            if pair[0] >= pair[1] {
                return Err(refused(format!("the {what} rows are not strictly increasing ({} then {})", pair[0], pair[1])));
            }
        }
        match rows.last() {
            Some(last) if *last >= rows_checked => {
                Err(refused(format!("a {what} row {last} is not among the {rows_checked} rows the check saw")))
            }
            _ => Ok(()),
        }
    };
    strictly_within(&outside_rows, "counterexample")?;
    strictly_within(&unknown_rows, "unknown")?;
    if let Some(both) = outside_rows.iter().find(|row| unknown_rows.contains(row)) {
        return Err(refused(format!("row {both} is both a counterexample and unknown")));
    }
    if column_missing.is_some() {
        if holds != 0 || !outside_rows.is_empty() || !unknown_rows.is_empty() {
            return Err(refused("a standing whose column is missing has rows that hold, are outside, or are listed unknown"));
        }
    } else if holds + outside_rows.len() as u64 + unknown_rows.len() as u64 != rows_checked {
        return Err(refused(format!(
            "the counts do not add up: {holds} hold, {} are outside, {} are unknown, but {rows_checked} rows were seen",
            outside_rows.len(),
            unknown_rows.len()
        )));
    }

    Ok(Some(Ok(SeedCheck {
        rows: rows_checked as usize,
        holds: holds as usize,
        outside: outside_rows
            .into_iter()
            .zip(outside_values)
            .zip(outside_grounds)
            .map(|((row, value), ground)| OutsideSeed { row: row as usize, value, ground })
            .collect(),
        unknown: unknown_rows
            .into_iter()
            .zip(unknown_grounds)
            .map(|(row, ground)| UnknownSeed { row: row as usize, ground })
            .collect(),
        column_missing,
        evidence: Some(Evidence { preview, rows_checked: rows_checked as usize, source_rows: source_rows as usize, fingerprint }),
    })))
}

impl ConceptDriver for ModelFrames {
    const CONCEPT: &'static str = "model";

    /// Read the Model's declared Form as a graph. Seed structures and empirical
    /// evidence stay in their Object Frames; this view does not execute a Model.
    fn graph_sources(
        frames: &ConceptFrames,
        view: &str,
    ) -> Result<crate::collections::dataset::base_frame::graph_source::GraphSources, FrameError> {
        if view == "seed_and_essence" {
            return FeatStructFrames::graph_sources(
                frames, Self::CONCEPT, STRUCTURE_NODES, STRUCTURE_EDGES,
            );
        }
        if view != "form" {
            return Err(refused(format!("unknown graph view `{view}`")));
        }
        form_graph(frames)
    }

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
                SEED_INPUT,
                [
                    ("status", text()),
                    ("ground", text()),
                    ("preview", DataType::Boolean),
                    ("rows_checked", DataType::UInt64),
                    ("source_rows", DataType::UInt64),
                    ("fingerprint", text()),
                    ("holds", DataType::UInt64),
                    ("column_missing", text()),
                ],
            ),
            FrameSchema::closed(SEED_OUTSIDE, [("row", DataType::UInt64), ("value", text()), ("ground", text())]),
            FrameSchema::closed(SEED_UNKNOWN, [("row", DataType::UInt64), ("ground", text())]),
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
        let (seed_input, seed_outside, seed_unknown) = seed_input_frames(c, &self.seed_input)?;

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
            .with(SEED_INPUT, seed_input)
            .with(SEED_OUTSIDE, seed_outside)
            .with(SEED_UNKNOWN, seed_unknown)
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
        let seed = read(SEED)?;
        let seed_input = read_seed_input(frames, seed.is_some())?;
        Ok(Self {
            spec,
            schema,
            seed,
            seed_force,
            seed_input,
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
            seed_input: None,
            essence: Some(essence("pl")),
        }
    }

    #[test]
    fn form_graph_queries_nested_attributes_meanings_relations_and_sorts() {
        use crate::collections::dataset::dsl::functions::graph::{matching, node, outgoing};
        let before = model();
        let frames = before.frames().unwrap();
        let fingerprint = frames.fingerprint();
        let graph = ModelFrames::graph_sources(&frames, "form").unwrap().collect_graph().unwrap();
        assert!(graph.nodes().row_count() > 1);
        let query = crate::gql_return!(matching(node("a").with_label("Attribute"), [
            outgoing("r", node("v").with_label("Meaning")).with_type("ALLOWS"),
        ]); a.name as attribute, v.value as meaning);
        let result = frames.query::<ModelFrames>("form", query, None).unwrap();
        let rows = Rows::of("model", "result", result.dataframe());
        let pairs: BTreeSet<_> = rows.text("attribute").unwrap().into_iter()
            .zip(rows.text("meaning").unwrap()).collect();
        assert!(pairs.contains(&(s("subj.num"), s("sg"))));
        assert!(pairs.contains(&(s("num"), s("pl"))));
        let query = crate::gql_return!(matching(node("s").with_label("Sort"), [
            outgoing("r", node("p").with_label("Sort")).with_type("SUBTYPE_OF"),
        ]); s.name as sort, p.name as parent);
        let result = frames.query::<ModelFrames>("form", query, None).unwrap();
        let rows = Rows::of("model", "sorts", result.dataframe());
        let edges: BTreeSet<_> = rows.text("sort").unwrap().into_iter()
            .zip(rows.text("parent").unwrap()).collect();
        // Taxonomy adds its universal `bot` sort above the authored root.
        assert_eq!(edges, [("N", "word"), ("V", "word"), ("NN", "N"), ("VBZ", "V"), ("word", "bot")]
            .map(|(a, b)| (s(a), s(b))).into_iter().collect());
        let query = crate::gql_return!(matching(node("r").with_label("Relation"), []);
            r.name as scope, r.left as left, r.right as right);
        assert_eq!(frames.query::<ModelFrames>("form", query.clone(), None).unwrap().row_count(), 3);
        assert!(frames.query::<ModelFrames>("unknown", query.clone(), None).is_err());
        let bad = frames.replacing(MODEL, frames.get(MODEL).unwrap()
            .with_columns(&[lit("invalid").alias("kind")]).unwrap());
        assert!(bad.query::<ModelFrames>("form", query, None).is_err());
        assert_eq!(frames.fingerprint(), fingerprint);
        assert_eq!(ModelFrames::from_frames(&frames).unwrap(), before);
    }

    #[test]
    fn form_graph_keeps_a_model_without_a_form_and_empty_attribute_domains() {
        use crate::collections::dataset::dsl::functions::graph::{matching, node};
        let mut stored = model();
        stored.schema = None;
        let frames = stored.frames().unwrap();
        let graph = ModelFrames::graph_sources(&frames, "form").unwrap().collect_graph().unwrap();
        assert_eq!(graph.nodes().row_count(), 1);
        assert_eq!(graph.links().row_count(), 0);
        let query = crate::gql_return!(matching(node("m").with_label("Model"), []);
            m.name as model, m.input as input, m.output as output);
        let result = frames.query::<ModelFrames>("form", query, None).unwrap();
        assert_eq!(Rows::of("model", "result", result.dataframe()).text("model").unwrap(), ["model:curation"]);
        stored.schema = Some(MeaningSchema::new().atoms("empty", Vec::<String>::new()));
        let graph = ModelFrames::graph_sources(&stored.frames().unwrap(), "form").unwrap().collect_graph().unwrap();
        assert_eq!(graph.nodes().row_count(), 2);
        assert_eq!(graph.links().row_count(), 1);
    }

    #[test]
    fn a_model_its_form_and_its_essences_round_trip_through_frames() {
        let before = model();
        assert_eq!(
            before.frames().expect("frames").names().collect::<Vec<_>>(),
            [
                "model",
                "seed_input",
                "seed_outside",
                "seed_unknown",
                "form_attributes",
                "form_relations",
                "form_sorts",
                "structure_nodes",
                "structure_edges"
            ]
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
            seed_input: None,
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

    // ---- the standing of the seed over the Model's input ----

    /// Four rows seen of ten (a preview): 0 and 2 hold, 1 is unknown (null), 3 is a counterexample.
    fn standing() -> SeedCheck {
        SeedCheck {
            rows: 4,
            holds: 2,
            outside: vec![OutsideSeed { row: 3, value: s("tree"), ground: s("row 3: `kind` = `tree` is not at or below `animal`") }],
            unknown: vec![UnknownSeed { row: 1, ground: s("row 1: `kind` is null in the input, so whether the seed holds of it is unknown") }],
            column_missing: None,
            evidence: Some(Evidence { preview: true, rows_checked: 4, source_rows: 10, fingerprint: s("abc123") }),
        }
    }

    fn with_standing(check: SeedCheck) -> ModelFrames {
        ModelFrames { seed_input: Some(Ok(check)), ..model() }
    }

    #[test]
    fn the_standing_of_the_seed_with_its_evidence_round_trips_and_is_part_of_the_fingerprint() {
        let stored = with_standing(standing());
        let back = round_trip(&stored);
        assert_eq!(back, stored);
        let check = back.seed_input.clone().unwrap().unwrap();
        assert_eq!(check.evidence.unwrap().fingerprint, "abc123");
        assert_ne!(stored.fingerprint().unwrap(), model().fingerprint().unwrap());

        // a seed that could not be read is stored with its ground
        let unreadable = ModelFrames { seed_input: Some(Err(SeedReadError {
            ground: s("the Model's Form has no hierarchy to read the seed under"),
            evidence: Evidence { preview: true, rows_checked: 4, source_rows: 10, fingerprint: s("abc123") },
        })), ..model() };
        assert_eq!(round_trip(&unreadable), unreadable);

        // a column that was missing: every row unknown, none listed
        let mut missing = standing();
        missing.holds = 0;
        missing.outside.clear();
        missing.unknown.clear();
        missing.column_missing = Some(s("the input has no column `kind`"));
        assert_eq!(round_trip(&with_standing(missing.clone())), with_standing(missing));
    }

    #[test]
    fn a_standing_the_evidence_does_not_support_is_refused_as_it_is_written_with_its_ground() {
        let refused = |edit: &dyn Fn(&mut SeedCheck)| {
            let mut check = standing();
            edit(&mut check);
            with_standing(check).frames().unwrap_err().ground().to_string()
        };
        assert!(refused(&|c| c.holds = 5).contains("the counts do not add up"));
        assert!(refused(&|c| c.outside[0].row = 9).contains("is not among the 4 rows the check saw"));
        assert!(refused(&|c| c.unknown[0].row = 3).contains("both a counterexample and unknown"));
        assert!(refused(&|c| {
            c.outside.push(OutsideSeed { row: 2, value: s("x"), ground: s("g") });
            c.holds = 1;
        })
        .contains("not strictly increasing"));
        assert!(refused(&|c| c.evidence.as_mut().unwrap().source_rows = 3).contains("saw 4 rows of a source of 3"));
        assert!(refused(&|c| c.evidence.as_mut().unwrap().preview = false).contains("only a preview sees part of the source"));
        assert!(refused(&|c| c.evidence.as_mut().unwrap().fingerprint = String::new()).contains("no fingerprint"));
        assert!(refused(&|c| c.evidence = None).contains("must record the evidence"));
        assert!(refused(&|c| {
            c.column_missing = Some(s("no such column"));
        })
        .contains("column is missing"));

        // a standing of a seed the Model does not have
        let seedless = ModelFrames { seed: None, seed_input: Some(Ok(standing())), ..model() };
        assert!(seedless.frames().unwrap_err().ground().contains("the Model has no seed"));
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
