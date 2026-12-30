//! The Language as frames: its Concept driver for the `lf` Frame.
//!
//! Structures own their full judgments. A module selects from its Structure;
//! the selected values are reconstructed, never stored as a second judgment.
//!
//! | frame | what it is |
//! |---|---|
//! | `structures` | content ID and optional Model, Feature, stage End and type |
//! | `structure_values` | each document, witness and nullable value in the full domain |
//! | `structure_nodes`, `structure_edges` | the optional FeatStruct keyed by Structure ID |
//! | `module_structures` | one source Structure per directly derived module |
//! | `modules` | one row per module: `position`, `id`, `kind`, `content`, `step`, `derivation`, `fingerprint`, `payload`, and for a vocabulary its `cutoff` and `unk_label`, for a lexicon its `default_tag` |
//! | `selection` | the Corpus selection a module was fitted from: `kind` (`document` or `layer`), `key` (a `fileid` or a layer), `value` (the witness hash or the guideline pin) |
//! | `ports` | what a module `provides` or `requires`: `direction`, `position`, `attribute`, `sort` |
//! | `sorts` | every tagset or hierarchy a module holds, as `(node, above)` edge rows: `role` (`payload`, or a port's direction with its `position`) |
//! | `declarations` | legacy ALE Signature declarations; read only for explicit retirement errors |
//! | `constraints` | legacy ALE Signature constraints; read only for explicit retirement errors |
//! | `counts` | a vocabulary's token counts |
//! | `lexicon` | a lexicon's word-to-tag entries |
//!
//! Reading back is checking: every module is rebuilt from its rows and **re-fingerprinted**, so a stored module whose content, ports or provenance
//! were altered is refused ([`ModuleError::FingerprintMismatch`](crate::collections::dataset::language::module::ModuleError)), as are rows for a
//! module that is not there, a module given twice, positions out of order, and rows that do not belong to the module's payload.

use super::structure_frames;
use std::collections::{BTreeMap, BTreeSet};

use crate::collections::dataset::core::idea::{Moment, Triad};
use crate::collections::dataframe::pl::DataType;
use crate::collections::dataset::core::frame::{ConceptDriver, ConceptFrames, FrameError, FrameSchema};
use crate::collections::dataset::core::table::{Rows, Table};
use crate::collections::dataset::language::module::{
    LanguageModule, ModuleRecord, PayloadRecord, PortRecord,
};
use crate::collections::dataset::core::taxonomy::Taxonomy;

const MODULES: &str = "modules";
const SELECTION: &str = "selection";
const PORTS: &str = "ports";
const SORTS: &str = "sorts";
const DECLARATIONS: &str = "declarations";
const CONSTRAINTS: &str = "constraints";
const COUNTS: &str = "counts";
const LEXICON: &str = "lexicon";

// Preserve the existing language::frames paths for these public row types.
pub use super::scaffolding::*;

/// The whole Language is the saved Component, including unprojected Structures.
pub type LanguageFrames = super::Language;

impl ConceptDriver for LanguageFrames {
    const COMPONENT: &'static str = "language";
    const MOMENTS: Option<Triad<Moment>> = Some(Triad {
        a: Moment::new(
            "Which Structures and modules are present?",
            &[structure_frames::STRUCTURES, MODULES],
        ),
        u: Moment::new(
            "What values were judged for which witnesses?",
            &[structure_frames::VALUES, MODULES],
        ),
        m: Moment::new(
            "Which witnesses ground the interpretation of a predicate?",
            &[structure_frames::ORIGINS, structure_frames::VALUES, SELECTION, MODULES],
        ),
    });

    fn schemas() -> Vec<FrameSchema> {
        let text = || DataType::String;
        let closed = |name: &str, columns: &[&str]| {
            FrameSchema::closed(name, columns.iter().map(|column| (*column, text())))
        };
        vec![
            FrameSchema::closed(
                MODULES,
                [
                    ("position", DataType::UInt64),
                    ("id", text()),
                    ("kind", text()),
                    ("content", text()),
                    ("step", text()),
                    ("derivation", text()),
                    ("fingerprint", text()),
                    ("payload", text()),
                    ("cutoff", DataType::UInt64),
                    ("unk_label", text()),
                    ("default_tag", text()),
                    ("judgment", text()),
                ],
            ),
            closed(SELECTION, &["module", "kind", "key", "value"]),
            FrameSchema::closed(
                PORTS,
                [
                    ("module", text()),
                    ("direction", text()),
                    ("position", DataType::UInt64),
                    ("attribute", text()),
                    ("sort", text()),
                ],
            ),
            FrameSchema::closed(
                SORTS,
                [
                    ("module", text()),
                    ("role", text()),
                    ("position", DataType::UInt64),
                    ("node", text()),
                    ("above", text()),
                ],
            ),
            closed(DECLARATIONS, &["module", "sort", "feature", "restriction"]),
            closed(CONSTRAINTS, &["module", "sort", "description"]),
            FrameSchema::closed(
                COUNTS,
                [("module", text()), ("token", text()), ("count", DataType::UInt64)],
            ),
            closed(LEXICON, &["module", "word", "tag"]),
        ]
    }

    fn optional_schemas() -> Vec<FrameSchema> {
        structure_frames::schemas()
    }

    fn to_frames(&self) -> Result<ConceptFrames, FrameError> {
        let c = Self::COMPONENT;
        let records: Vec<ModuleRecord> = self.modules.iter().map(LanguageModule::to_record).collect();
        let mut ids = BTreeSet::new();
        for record in &records {
            if !ids.insert(record.id.as_str()) {
                return Err(refused(format!("the module `{}` is given twice", record.id)));
            }
        }
        let mut columns = Columns::default();
        for record in &records {
            columns.add(record)?;
        }
        let Columns {
            header: h,
            selection,
            ports,
            sorts,
            declarations,
            constraints,
            counts,
            lexicon,
        } = columns;
        Ok(structure_frames::write(self)?
            .with(
                MODULES,
                Table::new(c)
                    .positions("position", records.len())
                    .text("id", h.id)
                    .text("kind", h.kind)
                    .text("content", h.content)
                    .text("step", h.step)
                    .text("derivation", h.derivation)
                    .text("fingerprint", h.fingerprint)
                    .text("payload", h.payload)
                    .opt_u64("cutoff", h.cutoff)
                    .opt_text("unk_label", h.unk_label)
                    .opt_text("default_tag", h.default_tag)
                    .opt_text("judgment", h.judgment)
                    .build()?,
            )
            .with(
                SELECTION,
                Table::new(c)
                    .text("module", selection.0)
                    .text("kind", selection.1)
                    .text("key", selection.2)
                    .text("value", selection.3)
                    .build()?,
            )
            .with(
                PORTS,
                Table::new(c)
                    .text("module", ports.module)
                    .text("direction", ports.direction)
                    .u64("position", ports.position)
                    .text("attribute", ports.attribute)
                    .text("sort", ports.sort)
                    .build()?,
            )
            .with(
                SORTS,
                Table::new(c)
                    .text("module", sorts.module)
                    .text("role", sorts.role)
                    .opt_u64("position", sorts.position)
                    .text("node", sorts.node)
                    .opt_text("above", sorts.above)
                    .build()?,
            )
            .with(
                DECLARATIONS,
                Table::new(c)
                    .text("module", declarations.0)
                    .text("sort", declarations.1)
                    .text("feature", declarations.2)
                    .text("restriction", declarations.3)
                    .build()?,
            )
            .with(
                CONSTRAINTS,
                Table::new(c)
                    .text("module", constraints.0)
                    .text("sort", constraints.1)
                    .text("description", constraints.2)
                    .build()?,
            )
            .with(
                COUNTS,
                Table::new(c)
                    .text("module", counts.0)
                    .text("token", counts.1)
                    .u64("count", counts.2)
                    .build()?,
            )
            .with(
                LEXICON,
                Table::new(c)
                    .text("module", lexicon.0)
                    .text("word", lexicon.1)
                    .text("tag", lexicon.2)
                    .build()?,
            ))
    }

    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError> {
        Self::check(frames)?;
        let c = Self::COMPONENT;

        let (structures, mut origins) = structure_frames::read(frames)?;
        let table = frames.rows(c, MODULES)?;
        table.in_order("position")?;
        let ids = table.distinct("id")?;
        let known: BTreeSet<&str> = ids.iter().map(String::as_str).collect();

        // The rows of a frame that belong to a module, each handed to `take` with the module's name.
        let owned = |frame: &str| -> Result<Vec<String>, FrameError> {
            let modules = frames.rows(c, frame)?.text("module")?;
            if let Some(stray) = modules.iter().find(|m| !known.contains(m.as_str())) {
                return Err(refused(format!("`{frame}` has rows for `{stray}`, which is not a module")));
            }
            Ok(modules)
        };

        let mut documents: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
        let mut layers: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
        let selection = frames.rows(c, SELECTION)?;
        for (((module, kind), key), value) in owned(SELECTION)?
            .into_iter()
            .zip(selection.text("kind")?)
            .zip(selection.text("key")?)
            .zip(selection.text("value")?)
        {
            let target = match kind.as_str() {
                "document" => &mut documents,
                "layer" => &mut layers,
                other => return Err(refused(format!("`{other}` is not a kind of selection"))),
            };
            if target.entry(module.clone()).or_default().insert(key, value).is_some() {
                return Err(refused(format!("duplicate selection entry for `{module}`")));
            }
        }

        let mut provides: BTreeMap<String, Vec<(u64, PortRecord)>> = BTreeMap::new();
        let mut requires: BTreeMap<String, Vec<(u64, PortRecord)>> = BTreeMap::new();
        let ports = frames.rows(c, PORTS)?;
        for ((((module, direction), position), attribute), sort) in owned(PORTS)?
            .into_iter()
            .zip(ports.text("direction")?)
            .zip(ports.u64("position")?)
            .zip(ports.text("attribute")?)
            .zip(ports.text("sort")?)
        {
            let target = match direction.as_str() {
                "provides" => &mut provides,
                "requires" => &mut requires,
                other => return Err(refused(format!("`{other}` is not a direction of a port"))),
            };
            target.entry(module).or_default().push((
                position,
                PortRecord {
                    attribute,
                    sort,
                    tagset: None,
                },
            ));
        }

        // The hierarchies: grouped by (module, role, position), each rebuilt as a Taxonomy.
        type Edges = (Vec<String>, Vec<Option<String>>);
        let mut edges: BTreeMap<(String, String, Option<u64>), Edges> = BTreeMap::new();
        let sorts = frames.rows(c, SORTS)?;
        for ((((module, role), position), node), above) in owned(SORTS)?
            .into_iter()
            .zip(sorts.text("role")?)
            .zip(sorts.opt_u64("position")?)
            .zip(sorts.text("node")?)
            .zip(sorts.opt_text("above")?)
        {
            let entry = edges.entry((module, role, position)).or_default();
            entry.0.push(node);
            entry.1.push(above);
        }
        let mut taxonomy_of = |module: &str, role: &str, position: Option<u64>| -> Result<Option<Taxonomy>, FrameError> {
            let Some((nodes, aboves)) = edges.remove(&(module.to_string(), role.to_string(), position)) else {
                return Ok(None);
            };
            let tagset = Table::new(c).text("node", nodes).opt_text("above", aboves).build()?;
            Taxonomy::from_frame(&tagset)
                .map(Some)
                .map_err(|e| refused(format!("`{module}`: {e}")))
        };

        let mut declarations: BTreeMap<String, Vec<(String, String, String)>> = BTreeMap::new();
        let rows = frames.rows(c, DECLARATIONS)?;
        for (((module, sort), feature), restriction) in owned(DECLARATIONS)?
            .into_iter()
            .zip(rows.text("sort")?)
            .zip(rows.text("feature")?)
            .zip(rows.text("restriction")?)
        {
            declarations.entry(module).or_default().push((sort, feature, restriction));
        }
        let mut constraints: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
        let rows = frames.rows(c, CONSTRAINTS)?;
        for ((module, sort), description) in owned(CONSTRAINTS)?
            .into_iter()
            .zip(rows.text("sort")?)
            .zip(rows.text("description")?)
        {
            constraints.entry(module).or_default().push((sort, description));
        }
        let mut counts: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
        let rows = frames.rows(c, COUNTS)?;
        for ((module, token), count) in owned(COUNTS)?
            .into_iter()
            .zip(rows.text("token")?)
            .zip(rows.u64("count")?)
        {
            counts.entry(module).or_default().insert(token, count as usize);
        }
        let mut lexicons: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
        let rows = frames.rows(c, LEXICON)?;
        for ((module, word), tag) in owned(LEXICON)?
            .into_iter()
            .zip(rows.text("word")?)
            .zip(rows.text("tag")?)
        {
            lexicons.entry(module).or_default().insert(word, tag);
        }

        let (kinds, contents, steps) = (table.text("kind")?, table.text("content")?, table.text("step")?);
        let (derivations, fingerprints) = (table.text("derivation")?, table.text("fingerprint")?);
        let (payloads, cutoffs) = (table.text("payload")?, table.opt_u64("cutoff")?);
        let (unks, defaults) = (table.opt_text("unk_label")?, table.opt_text("default_tag")?);
        let judgments = table.opt_text("judgment")?;

        let mut modules = Vec::with_capacity(ids.len());
        for (row, id) in ids.iter().enumerate() {
            let ordered = |ports: &mut BTreeMap<String, Vec<(u64, PortRecord)>>, direction: &str| -> Result<Vec<PortRecord>, FrameError> {
                let mut own = ports.remove(id).unwrap_or_default();
                own.sort_by_key(|(position, _)| *position);
                if own.iter().enumerate().any(|(i, (position, _))| *position != i as u64) {
                    return Err(refused(format!("`{id}`: the {direction} ports are not in order from 0")));
                }
                Ok(own.into_iter().map(|(_, port)| port).collect())
            };
            let mut provided = ordered(&mut provides, "provides")?;
            let mut required = ordered(&mut requires, "requires")?;
            for (at, port) in provided.iter_mut().enumerate() {
                port.tagset = taxonomy_of(id, "provides", Some(at as u64))?;
            }
            for (at, port) in required.iter_mut().enumerate() {
                port.tagset = taxonomy_of(id, "requires", Some(at as u64))?;
            }
            let held = |what: &str| refused(format!("`{id}` is a {what}, which has no tagset rows"));
            let origin = origins.remove(id);
            let selected = documents.remove(id).unwrap_or_default();
            let payload = match payloads[row].as_str() {
                "structure" => {
                    let structure = origin.as_ref().ok_or_else(|| refused(format!("missing Structure for `{id}`")))?;
                    let (judgment, selection) = structure.project(|key| selected.contains_key(key))
                        .ok_or_else(|| refused(format!("unrealized Structure for `{id}`")))?;
                    if judgments[row].is_some() || selection.documents() != &selected
                        || layers.contains_key(id) || kinds[row] != "feature-judgment"
                    {
                        return Err(refused(format!("invalid Structure projection for `{id}`")));
                    }
                    PayloadRecord::FeatureJudgment(judgment)
                }
                _ if origin.is_some() => return Err(refused(format!("unexpected Structure for `{id}`"))),
                "feature-judgment" => PayloadRecord::FeatureJudgment(
                    serde_json::from_str(judgments[row].as_deref().ok_or_else(||
                        refused(format!("`{id}` is a Feature judgment with no payload"))
                    )?).map_err(|e| refused(format!("`{id}`: {e}")))?
                ),
                "taxonomy" => PayloadRecord::Taxonomy(taxonomy_of(id, "payload", None)?.ok_or_else(|| held("taxonomy"))?),
                "signature" => PayloadRecord::Signature {
                    taxonomy: taxonomy_of(id, "payload", None)?.ok_or_else(|| held("signature"))?,
                    declarations: declarations.remove(id).unwrap_or_default(),
                    constraints: constraints.remove(id).unwrap_or_default(),
                },
                "vocabulary" => PayloadRecord::Vocabulary {
                    counts: counts.remove(id).unwrap_or_default(),
                    cutoff: cutoffs[row].ok_or_else(|| refused(format!("`{id}` is a vocabulary with no cutoff")))? as usize,
                    unk_label: unks[row].clone().ok_or_else(|| refused(format!("`{id}` is a vocabulary with no unk_label")))?,
                },
                "lexicon" => PayloadRecord::Lexicon {
                    entries: lexicons.remove(id).unwrap_or_default(),
                    default: defaults[row].clone().ok_or_else(|| refused(format!("`{id}` is a lexicon with no default_tag")))?,
                },
                "opaque" => PayloadRecord::Opaque,
                other => return Err(refused(format!("`{id}`: `{other}` is not a kind of payload"))),
            };
            let record = ModuleRecord {
                origin,
                id: id.clone(),
                kind: kinds[row].clone(),
                content: contents[row].clone(),
                documents: selected,
                layers: layers.remove(id).unwrap_or_default(),
                step: steps[row].clone(),
                derivation: derivations[row].clone(),
                provides: provided,
                requires: required,
                payload,
                fingerprint: fingerprints[row].clone(),
            };
            modules.push(LanguageModule::from_record(record).map_err(|e| refused(e.to_string()))?);
        }

        // Rows no module claimed belong to a payload the module does not have.
        for (frame, left) in [
            (DECLARATIONS, declarations.keys().next()),
            (CONSTRAINTS, constraints.keys().next()),
            (COUNTS, counts.keys().next()),
            (LEXICON, lexicons.keys().next()),
        ] {
            if let Some(module) = left {
                return Err(refused(format!("`{frame}` has rows for `{module}`, which has no such payload")));
            }
        }
        if let Some((module, role, _)) = edges.keys().next() {
            return Err(refused(format!("`{SORTS}` has `{role}` rows for `{module}` that no port or payload claims")));
        }
        if let Some(id) = origins.keys().next() {
            return Err(refused(format!("Structure linked to missing module `{id}`")));
        }
        Ok(Self { modules, structures })
    }

    /// Module Objects and their owned references/payload entries. Reconstruction
    /// checks module fingerprints before any of these records are queried.
    fn graph_sources(
        frames: &ConceptFrames,
        view: &str,
    ) -> Result<crate::collections::dataset::base_frame::graph_source::GraphSources, FrameError>
    {
        use crate::collections::dataset::base_frame::graph_source::{
            GraphSources, LinkSource, NodeSource,
        };
        let include_values = match view {
            "modules" => false,
            "judgment_values" => true,
            _ => return Err(refused(format!("unknown graph view `{view}`"))),
        };
        let language = Self::from_frames(frames)?;
        let c = Self::COMPONENT;
        // IDs denote local occurrences, not identities across independent views.
        let mut nodes = vec![(
            "language".to_string(),
            "Language",
            BTreeMap::<&str, String>::new(),
            None,
            None,
            None,
        )];
        let mut links = Vec::<(String, &'static str, String)>::new();
        for id in language.structures().keys() {
            let key = format!("structure:{id}");
            let values = BTreeMap::from([("fingerprint", id.clone())]);
            nodes.push((key.clone(), "Structure", values, None, None, None));
            links.push(("language".into(), "HAS_STRUCTURE", key));
        }
        let headers = frames.rows(c, MODULES)?;
        let ids = headers.text("id")?;
        let cutoffs = headers.opt_u64("cutoff")?;
        let mut owners = BTreeMap::new();
        let mut document_witnesses = BTreeMap::<String, BTreeMap<String, String>>::new();
        let properties = [
            "kind",
            "content",
            "step",
            "derivation",
            "fingerprint",
            "payload",
            "unk_label",
            "default_tag",
        ];
        let columns: BTreeMap<_, _> = properties
            .into_iter()
            .map(|name| Ok((name, headers.opt_text(name)?)))
            .collect::<Result<_, FrameError>>()?;
        for (position, name) in ids.iter().enumerate() {
            let id = format!("module:{position}");
            let mut values = BTreeMap::from([("name", name.clone())]);
            for property in properties {
                if let Some(value) = &columns[property][position] {
                    values.insert(property, value.clone());
                }
            }
            nodes.push((
                id.clone(),
                "LanguageModule",
                values,
                Some(position as u64),
                None,
                cutoffs[position],
            ));
            if let Some(origin) = language.modules[position].structure() {
                links.push((id.clone(), "DERIVED_FROM", format!("structure:{}", origin.id())));
            }
            owners.insert(name.clone(), id.clone());
            links.push(("language".into(), "HAS_MODULE", id));
        }
        // These are reference Objects. Their presence does not execute a module,
        // establish a port dependency or re-check the current external Corpus.
        for (table, label, relation, properties) in [
            (
                SELECTION,
                "CorpusWitness",
                "FITTED_FROM",
                vec!["kind", "key", "value"],
            ),
            (
                PORTS,
                "Port",
                "HAS_PORT",
                vec!["direction", "attribute", "sort"],
            ),
            (COUNTS, "VocabularyEntry", "COUNTS", vec!["token"]),
            (LEXICON, "LexiconEntry", "MAPS", vec!["word", "tag"]),
        ] {
            let rows = frames.rows(c, table)?;
            let modules = rows.text("module")?;
            let columns: BTreeMap<_, _> = properties
                .iter()
                .map(|&name| Ok((name, rows.text(name)?)))
                .collect::<Result<_, FrameError>>()?;
            let positions = if table == PORTS {
                rows.u64("position")?
            } else {
                (0..modules.len() as u64).collect()
            };
            let counts = if table == COUNTS {
                rows.u64("count")?.into_iter().map(Some).collect()
            } else {
                vec![None; modules.len()]
            };
            for (index, module) in modules.iter().enumerate() {
                let id = format!("{table}:{index}");
                let values = properties
                    .iter()
                    .map(|&property| (property, columns[property][index].clone()))
                    .collect();
                nodes.push((
                    id.clone(),
                    label,
                    values,
                    Some(positions[index]),
                    counts[index],
                    None,
                ));
                let owner = owners
                    .get(module)
                    .ok_or_else(|| refused(format!("missing module `{module}`")))?;
                if include_values && table == SELECTION && columns["kind"][index] == "document" {
                    document_witnesses
                        .entry(module.clone())
                        .or_default()
                        .insert(columns["key"][index].clone(), id.clone());
                }
                links.push((owner.clone(), relation, id));
            }
        }
        if include_values {
            for (position, module) in language.modules.iter().enumerate() {
                let Some(judgment) = module.feature_judgment() else {
                    continue;
                };
                let id = format!("judgment:{position}");
                let values = BTreeMap::from([
                    ("model", judgment.model.clone()),
                    ("feature", judgment.feature.clone()),
                    ("stage_end", judgment.stage_end.clone()),
                    ("data_type", judgment.data_type.clone()),
                ]);
                nodes.push((id.clone(), "FeatureJudgment", values, None, None, None));
                links.push((owners[module.id()].clone(), "HAS_JUDGMENT", id.clone()));
                for (index, (document, value)) in judgment.values.iter().enumerate() {
                    let value_id = format!("judgment:{position}:value:{index}");
                    let mut properties = BTreeMap::from([("document", document.clone())]);
                    if let Some(value) = value {
                        properties.insert("value", value.clone());
                    }
                    nodes.push((value_id.clone(), "JudgmentValue", properties, None, None, None));
                    links.push((id.clone(), "HAS_VALUE", value_id.clone()));
                    if let Some(witness) = document_witnesses
                        .get(module.id())
                        .and_then(|witnesses| witnesses.get(document))
                    {
                        links.push((value_id, "HAS_WITNESS", witness.clone()));
                    }
                }
            }
        }
        let mut table = Table::new(c)
            .text("id", nodes.iter().map(|n| n.0.clone()))
            .text("label", nodes.iter().map(|n| n.1))
            .opt_u64("position", nodes.iter().map(|n| n.3).collect())
            .opt_u64("count", nodes.iter().map(|n| n.4).collect())
            .opt_u64("cutoff", nodes.iter().map(|n| n.5).collect());
        let properties = [
            "name",
            "kind",
            "content",
            "step",
            "derivation",
            "fingerprint",
            "payload",
            "unk_label",
            "default_tag",
            "key",
            "value",
            "direction",
            "attribute",
            "sort",
            "token",
            "word",
            "tag",
        ];
        let judgment_properties = ["model", "feature", "stage_end", "data_type", "document"];
        for property in properties.into_iter().chain(
            judgment_properties.into_iter().filter(|_| include_values),
        ) {
            table = table.opt_text(
                property,
                nodes.iter().map(|n| n.2.get(property).cloned()).collect(),
            );
        }
        let nodes = table.build()?;
        let links = Table::new(c)
            .text("id", (0..links.len()).map(|i| format!("link:{i}")))
            .text("source", links.iter().map(|l| l.0.clone()))
            .text("kind", links.iter().map(|l| l.1))
            .text("target", links.iter().map(|l| l.2.clone()))
            .build()?;
        Ok(GraphSources::new(
            NodeSource::from_lazy(nodes.lazy())?,
            LinkSource::from_lazy(links.lazy())?,
        ))
    }
}

pub(super) fn refused(ground: impl Into<String>) -> FrameError {
    FrameError::refused(LanguageFrames::COMPONENT, ground)
}

/// The columns of each frame, collected as the modules are walked.
#[derive(Default)]
struct Columns {
    header: Header,
    selection: Four,
    ports: Ports,
    sorts: Sorts,
    declarations: Four,
    constraints: Three,
    counts: (Vec<String>, Vec<String>, Vec<u64>),
    lexicon: Three,
}

#[derive(Default)]
struct Header {
    id: Vec<String>,
    kind: Vec<String>,
    content: Vec<String>,
    step: Vec<String>,
    derivation: Vec<String>,
    fingerprint: Vec<String>,
    payload: Vec<String>,
    cutoff: Vec<Option<u64>>,
    unk_label: Vec<Option<String>>,
    default_tag: Vec<Option<String>>,
    judgment: Vec<Option<String>>,
}

type Three = (Vec<String>, Vec<String>, Vec<String>);
type Four = (Vec<String>, Vec<String>, Vec<String>, Vec<String>);

#[derive(Default)]
struct Ports {
    module: Vec<String>,
    direction: Vec<String>,
    position: Vec<u64>,
    attribute: Vec<String>,
    sort: Vec<String>,
}

#[derive(Default)]
struct Sorts {
    module: Vec<String>,
    role: Vec<String>,
    position: Vec<Option<u64>>,
    node: Vec<String>,
    above: Vec<Option<String>>,
}

impl Sorts {
    /// The edge rows of a hierarchy a module holds (its payload, or a port's tagset).
    fn add(&mut self, module: &str, role: &str, position: Option<u64>, taxonomy: &Taxonomy) -> Result<(), FrameError> {
        let tagset = taxonomy.to_frame().map_err(|e| refused(e.to_string()))?;
        let rows = Rows::of(LanguageFrames::COMPONENT, SORTS, &tagset);
        for (node, above) in rows.text("node")?.into_iter().zip(rows.opt_text("above")?) {
            self.module.push(module.to_string());
            self.role.push(role.to_string());
            self.position.push(position);
            self.node.push(node);
            self.above.push(above);
        }
        Ok(())
    }
}

impl Columns {
    fn add(&mut self, record: &ModuleRecord) -> Result<(), FrameError> {
        let id = &record.id;
        let h = &mut self.header;
        h.id.push(id.clone());
        h.kind.push(record.kind.clone());
        h.content.push(record.content.clone());
        h.step.push(record.step.clone());
        h.derivation.push(record.derivation.clone());
        h.fingerprint.push(record.fingerprint.clone());

        for (kind, pins) in [("document", &record.documents), ("layer", &record.layers)] {
            for (key, value) in pins {
                self.selection.0.push(id.clone());
                self.selection.1.push(kind.to_string());
                self.selection.2.push(key.clone());
                self.selection.3.push(value.clone());
            }
        }
        for (direction, ports) in [("provides", &record.provides), ("requires", &record.requires)] {
            for (at, port) in ports.iter().enumerate() {
                self.ports.module.push(id.clone());
                self.ports.direction.push(direction.to_string());
                self.ports.position.push(at as u64);
                self.ports.attribute.push(port.attribute.clone());
                self.ports.sort.push(port.sort.clone());
                if let Some(tagset) = &port.tagset {
                    self.sorts.add(id, direction, Some(at as u64), tagset)?;
                }
            }
        }

        let (payload, cutoff, unk_label, default_tag, judgment) = match &record.payload {
            PayloadRecord::FeatureJudgment(_) if record.origin.is_some() => ("structure", None, None, None, None),
            PayloadRecord::FeatureJudgment(judgment) => (
                "feature-judgment", None, None, None,
                Some(serde_json::to_string(judgment).map_err(|e| refused(e.to_string()))?),
            ),
            PayloadRecord::Taxonomy(taxonomy) => {
                self.sorts.add(id, "payload", None, taxonomy)?;
                ("taxonomy", None, None, None, None)
            }
            PayloadRecord::Signature {
                taxonomy,
                declarations,
                constraints,
            } => {
                self.sorts.add(id, "payload", None, taxonomy)?;
                for (sort, feature, restriction) in declarations {
                    self.declarations.0.push(id.clone());
                    self.declarations.1.push(sort.clone());
                    self.declarations.2.push(feature.clone());
                    self.declarations.3.push(restriction.clone());
                }
                for (sort, description) in constraints {
                    self.constraints.0.push(id.clone());
                    self.constraints.1.push(sort.clone());
                    self.constraints.2.push(description.clone());
                }
                ("signature", None, None, None, None)
            }
            PayloadRecord::Vocabulary {
                counts,
                cutoff,
                unk_label,
            } => {
                for (token, count) in counts {
                    self.counts.0.push(id.clone());
                    self.counts.1.push(token.clone());
                    self.counts.2.push(*count as u64);
                }
                ("vocabulary", Some(*cutoff as u64), Some(unk_label.clone()), None, None)
            }
            PayloadRecord::Lexicon { entries, default } => {
                for (word, tag) in entries {
                    self.lexicon.0.push(id.clone());
                    self.lexicon.1.push(word.clone());
                    self.lexicon.2.push(tag.clone());
                }
                ("lexicon", None, None, Some(default.clone()), None)
            }
            PayloadRecord::Opaque => ("opaque", None, None, None, None),
        };
        let h = &mut self.header;
        h.payload.push(payload.to_string());
        h.cutoff.push(cutoff);
        h.unk_label.push(unk_label);
        h.default_tag.push(default_tag);
        h.judgment.push(judgment);
        Ok(())
    }
}

#[cfg(test)]
mod driver_tests {
    use std::collections::HashMap;

    use super::*;
    use crate::collections::dataframe::{col, lit, when};
    use crate::collections::dataset::core::frame::testing::{refusal, round_trip};
    use crate::collections::dataset::corpus::{Corpus, LayerForm, ValueReading};
    use crate::collections::dataset::language::module::{
        CorpusSelection, ModuleKind, ModuleProvenance, Port,
    };
    use crate::collections::dataset::language::tagger::LookupTagger;
    use crate::collections::dataset::language::tokenizer::WhitespaceTokenizer;

    fn s(text: &str) -> String {
        text.to_string()
    }

    fn tagset() -> Taxonomy {
        Taxonomy::from_edges(
            [("N", "word"), ("V", "word"), ("NN", "N"), ("VBZ", "V"), ("DT", "word")]
                .map(|(a, b)| (s(a), s(b))),
        )
        .expect("tagset")
    }

    fn modules() -> Vec<LanguageModule> {
        let form = LayerForm::new("pos", tagset(), "word")
            .expect("form")
            .with_reading(ValueReading::After('/'));
        let mut corpus = Corpus::from_texts(&["the dog barks", "a cat purrs"]).expect("corpus");
        let tagger = LookupTagger::new(HashMap::from([
            (s("the"), s("DT")),
            (s("a"), s("DT")),
            (s("dog"), s("NN")),
            (s("cat"), s("NN")),
            (s("barks"), s("VBZ")),
            (s("purrs"), s("VBZ")),
        ]));
        corpus
            .annotate_tags(
                &WhitespaceTokenizer,
                &tagger,
                &form.provenance("lookup", "dictionary").expect("provenance"),
            )
            .expect("annotated");
        let all = CorpusSelection::of(&corpus).expect("selection");
        let authored = ModuleProvenance::new(CorpusSelection::default(), "authored", "by hand");
        vec![
            LanguageModule::tagger_from_layer("tagger", &corpus, &form, all.clone(), "fit-unigram", "pos")
                .expect("module"),
            LanguageModule::vocabulary_from("vocab", &corpus, all, "fit-vocab", &WhitespaceTokenizer, 1)
                .expect("module"),
            LanguageModule::from_taxonomy("tags", tagset(), authored.clone()).expect("module"),
            LanguageModule::opaque("parser", ModuleKind::Parser, "abc", authored)
                .requiring(Port::new("pos", "N").in_tagset(tagset()))
                .providing(Port::new("tree", "word")),
        ]
    }

    #[test]
    fn module_graph_preserves_corpus_witnesses_ports_and_fitted_entries() {
        use crate::collections::dataset::dsl::functions::graph::{
            gql_col, matching, node, outgoing,
        };
        let before = LanguageFrames::from_modules(modules());
        let frames = before.frames().unwrap();
        let fingerprint = frames.fingerprint();
        LanguageFrames::graph_sources(&frames, "modules")
            .unwrap()
            .collect_graph()
            .unwrap();
        let query = crate::gql_return!(matching(node("m").with_label("LanguageModule"), [
            outgoing("r", node("w").with_label("CorpusWitness")).with_type("FITTED_FROM"),
        ]).where_expr(gql_col("w", "kind").eq(crate::collections::dataframe::lit("document")));
            m.name as module, w.key as fileid, w.value as hash);
        assert_eq!(
            frames
                .query::<LanguageFrames>("modules", query, None)
                .unwrap()
                .row_count(),
            4
        );
        let query = crate::gql_return!(matching(node("m"), [
            outgoing("r", node("p").with_label("Port")).with_type("HAS_PORT"),
        ]).where_expr(gql_col("p", "direction").eq(crate::collections::dataframe::lit("requires")));
            m.name as module, p.attribute as attribute, p.sort as sort);
        let result = frames
            .query::<LanguageFrames>("modules", query, None)
            .unwrap();
        assert_eq!(
            Rows::of("language", "result", result.dataframe())
                .text("attribute")
                .unwrap(),
            ["pos"]
        );
        let query = crate::gql_return!(matching(node("v").with_label("VocabularyEntry"), []); v.token as token, v.count as count);
        assert_eq!(
            frames
                .query::<LanguageFrames>("modules", query, None)
                .unwrap()
                .row_count(),
            6
        );
        assert_eq!(frames.fingerprint(), fingerprint);
        let restored = LanguageFrames::from_frames(&frames).unwrap();
        assert_eq!(
            restored.modules[0].to_record(),
            before.modules[0].to_record()
        );
    }

    #[test]
    fn module_graph_rechecks_fingerprints_and_preserves_an_empty_language() {
        use crate::collections::dataset::dsl::functions::graph::{matching, node};
        let frames = (LanguageFrames::from_modules(modules())).frames().unwrap();
        let query = crate::gql_return!(matching(node("m").with_label("LanguageModule"), []); m.name as module);
        assert!(frames
            .query::<LanguageFrames>("unknown", query.clone(), None)
            .is_err());
        let edited = frames.replacing(
            LEXICON,
            frames
                .get(LEXICON)
                .unwrap()
                .with_columns(&[crate::collections::dataframe::lit("changed").alias("tag")])
                .unwrap(),
        );
        assert!(edited
            .query::<LanguageFrames>("modules", query.clone(), None)
            .is_err());
        let empty = (LanguageFrames::new()).frames().unwrap();
        let graph = LanguageFrames::graph_sources(&empty, "modules")
            .unwrap()
            .collect_graph()
            .unwrap();
        assert_eq!(graph.nodes().row_count(), 1);
        assert_eq!(
            empty
                .query::<LanguageFrames>("modules", query, None)
                .unwrap()
                .row_count(),
            0
        );
    }

    #[test]
    fn every_kind_of_module_round_trips_through_eight_frames_with_its_fingerprint() {
        let before = LanguageFrames::from_modules(modules());
        assert_eq!(before.frames().expect("frames").names().count(), 8);
        let after = round_trip(&before);
        assert_eq!(after.modules.len(), before.modules.len());
        for (a, b) in after.modules.iter().zip(&before.modules) {
            assert_eq!(a.to_record(), b.to_record(), "{}", a.id());
        }
        // No modules at all: still frames, and another fingerprint.
        let none = LanguageFrames::new();
        assert_eq!(round_trip(&none).modules.len(), 0);
        assert_ne!(none.fingerprint().unwrap(), before.fingerprint().unwrap());
    }

    #[test]
    fn a_stored_module_altered_in_its_frames_is_refused_and_so_is_a_stray_row() {
        let frames = (LanguageFrames::from_modules(modules())).frames().expect("frames");

        // A lexicon entry edited: the module no longer gives its content fingerprint.
        let lexicon = frames.get("lexicon").unwrap();
        let edited = lexicon
            .with_columns(&[when(col("word").eq(lit("dog"))).then(lit("VBZ")).otherwise(col("tag")).alias("tag")])
            .unwrap();
        let ground = refusal::<LanguageFrames>(&frames.replacing("lexicon", edited));
        assert!(ground.contains("stored as") && ground.contains("its content gives"), "{ground}");

        // A count for a module that is not there.
        let counts = frames.get("counts").unwrap();
        let stray = counts.with_columns(&[lit("ghost").alias("module")]).unwrap();
        assert!(refusal::<LanguageFrames>(&frames.replacing("counts", stray)).contains("`ghost`, which is not a module"));

        // A declaration for a module whose payload has none (the vocabulary).
        let wrong = Table::new("language")
            .text("module", ["vocab"])
            .text("sort", ["N"])
            .text("feature", ["len"])
            .text("restriction", ["word"])
            .build()
            .unwrap();
        assert!(refusal::<LanguageFrames>(&frames.replacing("declarations", wrong)).contains("no such payload"));

        // A module given twice.
        let table = frames.get("modules").unwrap();
        let doubled = table.vstack(&table.head(1)).unwrap();
        assert!(refusal::<LanguageFrames>(&frames.replacing("modules", doubled)).contains("not in order from 0"));
    }
}
