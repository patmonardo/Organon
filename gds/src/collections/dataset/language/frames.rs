//! Language persistence frame scaffolds.
//!
//! These frame types are intentionally lightweight. They define database-facing
//! row shapes so the Dataset layer can iterate on storage design without
//! committing to parser/runtime semantics yet.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenRow {
    pub token_id: String,
    pub document_id: String,
    pub text: String,
    pub start: usize,
    pub end: usize,
    pub sentence_index: Option<usize>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TokenFrame {
    rows: Vec<TokenRow>,
}

impl TokenFrame {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_rows(rows: Vec<TokenRow>) -> Self {
        Self { rows }
    }

    pub fn push(&mut self, row: TokenRow) {
        self.rows.push(row);
    }

    pub fn rows(&self) -> &[TokenRow] {
        &self.rows
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StemRow {
    pub stem_id: String,
    pub token_id: String,
    pub stem: String,
    pub kind: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StemFrame {
    rows: Vec<StemRow>,
}

impl StemFrame {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_rows(rows: Vec<StemRow>) -> Self {
        Self { rows }
    }

    pub fn push(&mut self, row: StemRow) {
        self.rows.push(row);
    }

    pub fn rows(&self) -> &[StemRow] {
        &self.rows
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagRow {
    pub tag_id: String,
    pub token_id: String,
    pub tag: String,
    pub tagset: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TagFrame {
    rows: Vec<TagRow>,
}

impl TagFrame {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_rows(rows: Vec<TagRow>) -> Self {
        Self { rows }
    }

    pub fn push(&mut self, row: TagRow) {
        self.rows.push(row);
    }

    pub fn rows(&self) -> &[TagRow] {
        &self.rows
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParseRow {
    pub parse_id: String,
    pub document_id: String,
    pub kind: String,
    pub tree: String,
    pub score: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParseFrame {
    rows: Vec<ParseRow>,
}

impl ParseFrame {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_rows(rows: Vec<ParseRow>) -> Self {
        Self { rows }
    }

    pub fn push(&mut self, row: ParseRow) {
        self.rows.push(row);
    }

    pub fn rows(&self) -> &[ParseRow] {
        &self.rows
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeRow {
    pub tree_id: String,
    pub parse_id: Option<String>,
    pub label: String,
    pub parent_tree_id: Option<String>,
    pub ordinal: Option<usize>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TreeFrame {
    rows: Vec<TreeRow>,
}

impl TreeFrame {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_rows(rows: Vec<TreeRow>) -> Self {
        Self { rows }
    }

    pub fn push(&mut self, row: TreeRow) {
        self.rows.push(row);
    }

    pub fn rows(&self) -> &[TreeRow] {
        &self.rows
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VocabularyRow {
    pub term: String,
    pub document_frequency: u64,
    pub token_frequency: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VocabularyFrame {
    rows: Vec<VocabularyRow>,
}

impl VocabularyFrame {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_rows(rows: Vec<VocabularyRow>) -> Self {
        Self { rows }
    }

    pub fn push(&mut self, row: VocabularyRow) {
        self.rows.push(row);
    }

    pub fn rows(&self) -> &[VocabularyRow] {
        &self.rows
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NgramRow {
    pub ngram: String,
    pub n: usize,
    pub count: u64,
    pub left_context: Option<String>,
    pub right_context: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NgramFrame {
    rows: Vec<NgramRow>,
}

impl NgramFrame {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_rows(rows: Vec<NgramRow>) -> Self {
        Self { rows }
    }

    pub fn push(&mut self, row: NgramRow) {
        self.rows.push(row);
    }

    pub fn rows(&self) -> &[NgramRow] {
        &self.rows
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_frame_is_row_oriented() {
        let mut frame = TokenFrame::new();
        frame.push(TokenRow {
            token_id: "tok:1".to_string(),
            document_id: "doc:1".to_string(),
            text: "hello".to_string(),
            start: 0,
            end: 5,
            sentence_index: Some(0),
        });
        assert_eq!(frame.len(), 1);
        assert!(!frame.is_empty());
    }

    #[test]
    fn ngram_frame_is_row_oriented() {
        let frame = NgramFrame::from_rows(vec![NgramRow {
            ngram: "hello world".to_string(),
            n: 2,
            count: 3,
            left_context: Some("say".to_string()),
            right_context: None,
        }]);
        assert_eq!(frame.rows()[0].n, 2);
    }
}

// ---------------------------------------------------------------------------
// The Language Concept driver
// ---------------------------------------------------------------------------

use std::collections::BTreeMap;

use crate::collections::dataframe::pl::{DataFrame, DataType, NamedFrom, Series};
use crate::collections::dataframe::GDSDataFrame;
use crate::collections::dataset::core::frame::{
    strings, u64s, ConceptDriver, ConceptFrames, FrameError, FrameSchema,
};
use crate::collections::dataset::language::module::{
    LanguageModule, ModuleRecord, PayloadRecord, PortRecord,
};
use crate::collections::dataset::language::taxonomy::Taxonomy;

/// What the `lf` Frame's Language Concept holds at a stage: the Language modules, as given, in order.
///
/// A module is written as rows, never as a record:
///
/// | frame | what it is |
/// |---|---|
/// | `modules` | one row per module: `position`, `id`, `kind`, `content`, `step`, `derivation`, `fingerprint`, `payload`, and for a vocabulary its `cutoff` and `unk_label`, for a lexicon its `default_tag` |
/// | `module_base` | the Corpus selection a module was fitted from: `kind` (`document` or `layer`), `key` (a `fileid` or a layer), `value` (the witness hash or the guideline pin) |
/// | `module_ports` | what a module `provides` or `requires`: `direction`, `position`, `attribute`, `sort` |
/// | `module_sorts` | every tagset or hierarchy a module holds, as edge rows: `role` (`payload`, or a port's direction with its `position`) |
/// | `module_declarations` | a Signature's `(sort, feature, restriction)` declarations |
/// | `module_constraints` | a Signature's `cons` constraints: `(sort, description)`, the description in its own syntax |
/// | `module_counts` | a vocabulary's token counts |
/// | `module_lexicon` | a lexicon's word-to-tag entries |
///
/// Reading back is checking: every module is rebuilt from its rows and **re-fingerprinted**, so a stored module whose content, ports or provenance
/// were altered is refused ([`ModuleError::FingerprintMismatch`](crate::collections::dataset::language::module::ModuleError)), as are rows for a
/// module that is not there, a module given twice, positions out of order, and rows that do not belong to the module's payload.
#[derive(Debug, Clone)]
pub struct LanguageFrames {
    pub modules: Vec<LanguageModule>,
}

const MODULES: &str = "modules";
const MODULE_BASE: &str = "module_base";
const MODULE_PORTS: &str = "module_ports";
const MODULE_SORTS: &str = "module_sorts";
const MODULE_DECLARATIONS: &str = "module_declarations";
const MODULE_CONSTRAINTS: &str = "module_constraints";
const MODULE_COUNTS: &str = "module_counts";
const MODULE_LEXICON: &str = "module_lexicon";

fn language_refused(ground: impl Into<String>) -> FrameError {
    FrameError::Refused {
        concept: LanguageFrames::CONCEPT.to_string(),
        ground: ground.into(),
    }
}

/// A column of text values.
fn text_col(name: &str, values: Vec<Option<String>>) -> crate::collections::dataframe::pl::Column {
    Series::new(name.into(), values).into()
}

fn some(values: impl IntoIterator<Item = String>) -> Vec<Option<String>> {
    values.into_iter().map(Some).collect()
}

/// The rows `(node, above)` of a hierarchy, appended to the columns of a `module_sorts` frame.
struct SortRows {
    module: Vec<Option<String>>,
    role: Vec<Option<String>>,
    position: Vec<Option<u64>>,
    node: Vec<Option<String>>,
    above: Vec<Option<String>>,
}

impl SortRows {
    fn add(
        &mut self,
        module: &str,
        role: &str,
        position: Option<u64>,
        taxonomy: &Taxonomy,
    ) -> Result<(), FrameError> {
        let frame = taxonomy.to_frame().map_err(|e| language_refused(e.to_string()))?;
        for (node, above) in strings(&frame, "node")?.into_iter().zip(strings(&frame, "above")?) {
            self.module.push(Some(module.to_string()));
            self.role.push(Some(role.to_string()));
            self.position.push(position);
            self.node.push(node);
            self.above.push(above);
        }
        Ok(())
    }
}

impl ConceptDriver for LanguageFrames {
    const CONCEPT: &'static str = "language";

    fn schemas() -> Vec<FrameSchema> {
        let text = || DataType::String;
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
                ],
            ),
            FrameSchema::closed(
                MODULE_BASE,
                [("module", text()), ("kind", text()), ("key", text()), ("value", text())],
            ),
            FrameSchema::closed(
                MODULE_PORTS,
                [
                    ("module", text()),
                    ("direction", text()),
                    ("position", DataType::UInt64),
                    ("attribute", text()),
                    ("sort", text()),
                ],
            ),
            FrameSchema::closed(
                MODULE_SORTS,
                [
                    ("module", text()),
                    ("role", text()),
                    ("position", DataType::UInt64),
                    ("node", text()),
                    ("above", text()),
                ],
            ),
            FrameSchema::closed(
                MODULE_DECLARATIONS,
                [("module", text()), ("sort", text()), ("feature", text()), ("restriction", text())],
            ),
            FrameSchema::closed(
                MODULE_CONSTRAINTS,
                [("module", text()), ("sort", text()), ("description", text())],
            ),
            FrameSchema::closed(
                MODULE_COUNTS,
                [("module", text()), ("token", text()), ("count", DataType::UInt64)],
            ),
            FrameSchema::closed(
                MODULE_LEXICON,
                [("module", text()), ("word", text()), ("tag", text())],
            ),
        ]
    }

    fn to_frames(&self) -> Result<ConceptFrames, FrameError> {
        let records: Vec<ModuleRecord> = self.modules.iter().map(LanguageModule::to_record).collect();
        let mut ids = std::collections::BTreeSet::new();
        for record in &records {
            if !ids.insert(record.id.as_str()) {
                return Err(language_refused(format!("the module `{}` is given twice", record.id)));
            }
        }

        let mut sorts = SortRows {
            module: vec![],
            role: vec![],
            position: vec![],
            node: vec![],
            above: vec![],
        };
        let (mut base_module, mut base_kind, mut base_key, mut base_value) = (vec![], vec![], vec![], vec![]);
        let (mut port_module, mut port_direction, mut port_position, mut port_attribute, mut port_sort) =
            (vec![], vec![], vec![], vec![], vec![]);
        let (mut decl_module, mut decl_sort, mut decl_feature, mut decl_restriction) = (vec![], vec![], vec![], vec![]);
        let (mut cons_module, mut cons_sort, mut cons_description) = (vec![], vec![], vec![]);
        let (mut count_module, mut count_token, mut count_count) = (vec![], vec![], vec![]);
        let (mut lex_module, mut lex_word, mut lex_tag) = (vec![], vec![], vec![]);
        let mut modules = [vec![], vec![], vec![], vec![], vec![], vec![], vec![]];
        let (mut cutoff, mut unk, mut default_tag): (Vec<Option<u64>>, Vec<Option<String>>, Vec<Option<String>>) =
            (vec![], vec![], vec![]);

        for record in records.iter() {
            let id = &record.id;
            for (field, value) in [
                (0, id),
                (1, &record.kind),
                (2, &record.content),
                (3, &record.step),
                (4, &record.derivation),
                (5, &record.fingerprint),
            ] {
                modules[field].push(Some(value.clone()));
            }
            for (fileid, hash) in &record.documents {
                base_module.push(Some(id.clone()));
                base_kind.push(Some("document".to_string()));
                base_key.push(Some(fileid.clone()));
                base_value.push(Some(hash.clone()));
            }
            for (layer, pin) in &record.layers {
                base_module.push(Some(id.clone()));
                base_kind.push(Some("layer".to_string()));
                base_key.push(Some(layer.clone()));
                base_value.push(Some(pin.clone()));
            }
            for (direction, ports) in [("provides", &record.provides), ("requires", &record.requires)] {
                for (at, port) in ports.iter().enumerate() {
                    port_module.push(Some(id.clone()));
                    port_direction.push(Some(direction.to_string()));
                    port_position.push(at as u64);
                    port_attribute.push(Some(port.attribute.clone()));
                    port_sort.push(Some(port.sort.clone()));
                    if let Some(tagset) = &port.tagset {
                        sorts.add(id, direction, Some(at as u64), tagset)?;
                    }
                }
            }
            let (kind, c, u, d) = match &record.payload {
                PayloadRecord::Taxonomy(taxonomy) => {
                    sorts.add(id, "payload", None, taxonomy)?;
                    ("taxonomy", None, None, None)
                }
                PayloadRecord::Signature {
                    taxonomy,
                    declarations,
                    constraints,
                } => {
                    sorts.add(id, "payload", None, taxonomy)?;
                    for (sort, feature, restriction) in declarations {
                        decl_module.push(Some(id.clone()));
                        decl_sort.push(Some(sort.clone()));
                        decl_feature.push(Some(feature.clone()));
                        decl_restriction.push(Some(restriction.clone()));
                    }
                    for (sort, description) in constraints {
                        cons_module.push(Some(id.clone()));
                        cons_sort.push(Some(sort.clone()));
                        cons_description.push(Some(description.clone()));
                    }
                    ("signature", None, None, None)
                }
                PayloadRecord::Vocabulary {
                    counts,
                    cutoff,
                    unk_label,
                } => {
                    for (token, count) in counts {
                        count_module.push(Some(id.clone()));
                        count_token.push(Some(token.clone()));
                        count_count.push(*count as u64);
                    }
                    ("vocabulary", Some(*cutoff as u64), Some(unk_label.clone()), None)
                }
                PayloadRecord::Lexicon { entries, default } => {
                    for (word, tag) in entries {
                        lex_module.push(Some(id.clone()));
                        lex_word.push(Some(word.clone()));
                        lex_tag.push(Some(tag.clone()));
                    }
                    ("lexicon", None, None, Some(default.clone()))
                }
                PayloadRecord::Opaque => ("opaque", None, None, None),
            };
            modules[6].push(Some(kind.to_string()));
            cutoff.push(c);
            unk.push(u);
            default_tag.push(d);
        }

        let n = records.len();
        let modules_frame = DataFrame::new(
            n,
            vec![
                Series::new("position".into(), (0..n as u64).collect::<Vec<_>>()).into(),
                text_col("id", modules[0].clone()),
                text_col("kind", modules[1].clone()),
                text_col("content", modules[2].clone()),
                text_col("step", modules[3].clone()),
                text_col("derivation", modules[4].clone()),
                text_col("fingerprint", modules[5].clone()),
                text_col("payload", modules[6].clone()),
                Series::new("cutoff".into(), cutoff).into(),
                text_col("unk_label", unk),
                text_col("default_tag", default_tag),
            ],
        )?;
        let base = DataFrame::new(
            base_module.len(),
            vec![
                text_col("module", base_module),
                text_col("kind", base_kind),
                text_col("key", base_key),
                text_col("value", base_value),
            ],
        )?;
        let ports = DataFrame::new(
            port_module.len(),
            vec![
                text_col("module", port_module),
                text_col("direction", port_direction),
                Series::new("position".into(), port_position).into(),
                text_col("attribute", port_attribute),
                text_col("sort", port_sort),
            ],
        )?;
        let sort_frame = DataFrame::new(
            sorts.module.len(),
            vec![
                text_col("module", sorts.module),
                text_col("role", sorts.role),
                Series::new("position".into(), sorts.position).into(),
                text_col("node", sorts.node),
                text_col("above", sorts.above),
            ],
        )?;
        let declarations = DataFrame::new(
            decl_module.len(),
            vec![
                text_col("module", decl_module),
                text_col("sort", decl_sort),
                text_col("feature", decl_feature),
                text_col("restriction", decl_restriction),
            ],
        )?;
        let constraints = DataFrame::new(
            cons_module.len(),
            vec![
                text_col("module", cons_module),
                text_col("sort", cons_sort),
                text_col("description", cons_description),
            ],
        )?;
        let counts = DataFrame::new(
            count_module.len(),
            vec![
                text_col("module", count_module),
                text_col("token", count_token),
                Series::new("count".into(), count_count).into(),
            ],
        )?;
        let lexicon = DataFrame::new(
            lex_module.len(),
            vec![
                text_col("module", lex_module),
                text_col("word", lex_word),
                text_col("tag", lex_tag),
            ],
        )?;
        let frames = ConceptFrames::new()
            .with(MODULES, GDSDataFrame::new(modules_frame))
            .with(MODULE_BASE, GDSDataFrame::new(base))
            .with(MODULE_PORTS, GDSDataFrame::new(ports))
            .with(MODULE_SORTS, GDSDataFrame::new(sort_frame))
            .with(MODULE_DECLARATIONS, GDSDataFrame::new(declarations))
            .with(MODULE_CONSTRAINTS, GDSDataFrame::new(constraints))
            .with(MODULE_COUNTS, GDSDataFrame::new(counts))
            .with(MODULE_LEXICON, GDSDataFrame::new(lexicon));
        Self::check(&frames)?;
        Ok(frames)
    }

    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError> {
        Self::check(frames)?;
        let get = |name: &str| frames.get(name).expect("checked");
        let need = |value: Option<String>, what: &str| value.ok_or_else(|| language_refused(format!("a null {what}")));

        let table = get(MODULES);
        let positions = u64s(table, "position")?;
        let (ids, kinds, contents) = (strings(table, "id")?, strings(table, "kind")?, strings(table, "content")?);
        let (steps, derivations, fingerprints) = (
            strings(table, "step")?,
            strings(table, "derivation")?,
            strings(table, "fingerprint")?,
        );
        let (payloads, cutoffs, unks, defaults) = (
            strings(table, "payload")?,
            u64s(table, "cutoff")?,
            strings(table, "unk_label")?,
            strings(table, "default_tag")?,
        );

        // Rows grouped by the module they belong to.
        let mut known = std::collections::BTreeSet::new();
        for (row, id) in ids.iter().enumerate() {
            let id = need(id.clone(), "module id")?;
            if positions[row] != Some(row as u64) {
                return Err(language_refused(format!(
                    "`{MODULES}` row {row} is position {:?}: the modules are not in order from 0",
                    positions[row]
                )));
            }
            if !known.insert(id.clone()) {
                return Err(language_refused(format!("the module `{id}` is given twice")));
            }
        }
        let belongs = |module: Option<String>, frame: &str| -> Result<String, FrameError> {
            let module = need(module, "module")?;
            if known.contains(&module) {
                Ok(module)
            } else {
                Err(language_refused(format!("`{frame}` has rows for `{module}`, which is not a module")))
            }
        };

        let mut documents: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
        let mut layers: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
        let base = get(MODULE_BASE);
        let (bm, bk, bkey, bv) = (
            strings(base, "module")?,
            strings(base, "kind")?,
            strings(base, "key")?,
            strings(base, "value")?,
        );
        for row in 0..bm.len() {
            let module = belongs(bm[row].clone(), MODULE_BASE)?;
            let (key, value) = (need(bkey[row].clone(), "key")?, need(bv[row].clone(), "value")?);
            let target = match bk[row].as_deref() {
                Some("document") => &mut documents,
                Some("layer") => &mut layers,
                other => return Err(language_refused(format!("`{other:?}` is not a kind of base"))),
            };
            target.entry(module).or_default().insert(key, value);
        }

        let mut provides: BTreeMap<String, Vec<(u64, PortRecord)>> = BTreeMap::new();
        let mut requires: BTreeMap<String, Vec<(u64, PortRecord)>> = BTreeMap::new();
        let ports = get(MODULE_PORTS);
        let (pm, pd, pp, pa, ps) = (
            strings(ports, "module")?,
            strings(ports, "direction")?,
            u64s(ports, "position")?,
            strings(ports, "attribute")?,
            strings(ports, "sort")?,
        );
        for row in 0..pm.len() {
            let module = belongs(pm[row].clone(), MODULE_PORTS)?;
            let record = PortRecord {
                attribute: need(pa[row].clone(), "attribute")?,
                sort: need(ps[row].clone(), "sort")?,
                tagset: None,
            };
            let position = pp[row].ok_or_else(|| language_refused("a port has no position"))?;
            let target = match pd[row].as_deref() {
                Some("provides") => &mut provides,
                Some("requires") => &mut requires,
                other => return Err(language_refused(format!("`{other:?}` is not a direction of a port"))),
            };
            target.entry(module).or_default().push((position, record));
        }

        // The hierarchies: grouped by (module, role, position), each rebuilt as a Taxonomy.
        let mut taxonomies: BTreeMap<(String, String, Option<u64>), (Vec<String>, Vec<Option<String>>)> = BTreeMap::new();
        let sorts = get(MODULE_SORTS);
        let (sm, sr, sp, sn, sa) = (
            strings(sorts, "module")?,
            strings(sorts, "role")?,
            u64s(sorts, "position")?,
            strings(sorts, "node")?,
            strings(sorts, "above")?,
        );
        for row in 0..sm.len() {
            let module = belongs(sm[row].clone(), MODULE_SORTS)?;
            let entry = taxonomies
                .entry((module, need(sr[row].clone(), "role")?, sp[row]))
                .or_default();
            entry.0.push(need(sn[row].clone(), "node")?);
            entry.1.push(sa[row].clone());
        }
        let mut taxonomy_of = |module: &str, role: &str, position: Option<u64>| -> Result<Option<Taxonomy>, FrameError> {
            let Some((nodes, aboves)) = taxonomies.remove(&(module.to_string(), role.to_string(), position)) else {
                return Ok(None);
            };
            let height = nodes.len();
            let frame = DataFrame::new(
                height,
                vec![text_col("node", some(nodes)), text_col("above", aboves)],
            )?;
            Taxonomy::from_frame(&GDSDataFrame::new(frame))
                .map(Some)
                .map_err(|e| language_refused(format!("`{module}`: {e}")))
        };

        let mut declarations: BTreeMap<String, Vec<(String, String, String)>> = BTreeMap::new();
        let decl = get(MODULE_DECLARATIONS);
        let (dm, ds, df, dr) = (
            strings(decl, "module")?,
            strings(decl, "sort")?,
            strings(decl, "feature")?,
            strings(decl, "restriction")?,
        );
        for row in 0..dm.len() {
            let module = belongs(dm[row].clone(), MODULE_DECLARATIONS)?;
            declarations.entry(module).or_default().push((
                need(ds[row].clone(), "sort")?,
                need(df[row].clone(), "feature")?,
                need(dr[row].clone(), "restriction")?,
            ));
        }
        let mut constraints: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
        let cons = get(MODULE_CONSTRAINTS);
        let (cm, cs, cd) = (strings(cons, "module")?, strings(cons, "sort")?, strings(cons, "description")?);
        for row in 0..cm.len() {
            let module = belongs(cm[row].clone(), MODULE_CONSTRAINTS)?;
            constraints
                .entry(module)
                .or_default()
                .push((need(cs[row].clone(), "sort")?, need(cd[row].clone(), "description")?));
        }
        let mut counts: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
        let cnt = get(MODULE_COUNTS);
        let (nm, nt, nc) = (strings(cnt, "module")?, strings(cnt, "token")?, u64s(cnt, "count")?);
        for row in 0..nm.len() {
            let module = belongs(nm[row].clone(), MODULE_COUNTS)?;
            counts.entry(module).or_default().insert(
                need(nt[row].clone(), "token")?,
                nc[row].ok_or_else(|| language_refused("a count is null"))? as usize,
            );
        }
        let mut lexicons: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
        let lex = get(MODULE_LEXICON);
        let (lm, lw, lt) = (strings(lex, "module")?, strings(lex, "word")?, strings(lex, "tag")?);
        for row in 0..lm.len() {
            let module = belongs(lm[row].clone(), MODULE_LEXICON)?;
            lexicons
                .entry(module)
                .or_default()
                .insert(need(lw[row].clone(), "word")?, need(lt[row].clone(), "tag")?);
        }

        let mut modules = Vec::with_capacity(ids.len());
        for row in 0..ids.len() {
            let id = need(ids[row].clone(), "module id")?;
            let attach = |ports: Option<&mut Vec<(u64, PortRecord)>>, direction: &str| -> Result<Vec<PortRecord>, FrameError> {
                let mut ports = ports.map(std::mem::take).unwrap_or_default();
                ports.sort_by_key(|(position, _)| *position);
                if ports.iter().enumerate().any(|(i, (position, _))| *position != i as u64) {
                    return Err(language_refused(format!("`{id}`: the {direction} ports are not in order from 0")));
                }
                Ok(ports.into_iter().map(|(_, port)| port).collect())
            };
            let mut provided = attach(provides.get_mut(&id), "provides")?;
            let mut required = attach(requires.get_mut(&id), "requires")?;
            for (at, port) in provided.iter_mut().enumerate() {
                port.tagset = taxonomy_of(&id, "provides", Some(at as u64))?;
            }
            for (at, port) in required.iter_mut().enumerate() {
                port.tagset = taxonomy_of(&id, "requires", Some(at as u64))?;
            }
            let payload_kind = need(payloads[row].clone(), "payload kind")?;
            let payload = match payload_kind.as_str() {
                "taxonomy" => PayloadRecord::Taxonomy(
                    taxonomy_of(&id, "payload", None)?
                        .ok_or_else(|| language_refused(format!("`{id}` is a taxonomy with no sort rows")))?,
                ),
                "signature" => PayloadRecord::Signature {
                    taxonomy: taxonomy_of(&id, "payload", None)?
                        .ok_or_else(|| language_refused(format!("`{id}` is a signature with no sort rows")))?,
                    declarations: declarations.remove(&id).unwrap_or_default(),
                    constraints: constraints.remove(&id).unwrap_or_default(),
                },
                "vocabulary" => PayloadRecord::Vocabulary {
                    counts: counts.remove(&id).unwrap_or_default(),
                    cutoff: cutoffs[row]
                        .ok_or_else(|| language_refused(format!("`{id}` is a vocabulary with no cutoff")))?
                        as usize,
                    unk_label: need(unks[row].clone(), "unk_label")?,
                },
                "lexicon" => PayloadRecord::Lexicon {
                    entries: lexicons.remove(&id).unwrap_or_default(),
                    default: need(defaults[row].clone(), "default_tag")?,
                },
                "opaque" => PayloadRecord::Opaque,
                other => return Err(language_refused(format!("`{id}`: `{other}` is not a kind of payload"))),
            };
            let record = ModuleRecord {
                id: id.clone(),
                kind: need(kinds[row].clone(), "kind")?,
                content: need(contents[row].clone(), "content")?,
                documents: documents.remove(&id).unwrap_or_default(),
                layers: layers.remove(&id).unwrap_or_default(),
                step: need(steps[row].clone(), "step")?,
                derivation: need(derivations[row].clone(), "derivation")?,
                provides: provided,
                requires: required,
                payload,
                fingerprint: need(fingerprints[row].clone(), "fingerprint")?,
            };
            modules.push(LanguageModule::from_record(record).map_err(|e| language_refused(e.to_string()))?);
        }

        // Rows that no module claimed belong to the wrong payload: refuse them.
        let stray = |frame: &str, left: Option<&String>| {
            left.map(|module| language_refused(format!("`{frame}` has rows for `{module}`, which has no such payload")))
        };
        if let Some(e) = stray(MODULE_DECLARATIONS, declarations.keys().next())
            .or_else(|| stray(MODULE_CONSTRAINTS, constraints.keys().next()))
            .or_else(|| stray(MODULE_COUNTS, counts.keys().next()))
            .or_else(|| stray(MODULE_LEXICON, lexicons.keys().next()))
        {
            return Err(e);
        }
        if let Some(((module, role, _), _)) = taxonomies.iter().next() {
            return Err(language_refused(format!("`{MODULE_SORTS}` has `{role}` rows for `{module}` that no port or payload claims")));
        }
        Ok(Self { modules })
    }
}

#[cfg(test)]
mod driver_tests {
    use std::collections::HashMap;

    use super::*;
    use crate::collections::dataset::corpus::{Corpus, LayerForm, ValueReading};
    use crate::collections::dataset::language::description::Description;
    use crate::collections::dataset::language::module::{
        CorpusSelection, ModuleKind, ModuleProvenance, Port,
    };
    use crate::collections::dataset::language::signature::Signature;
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
        let signature = Signature::new(
            tagset(),
            [(s("N"), s("len"), s("word")), (s("V"), s("tense"), s("word"))],
        )
        .expect("signature")
        .with_constraints([(s("N"), Description::parse("len:word").expect("description"))])
        .expect("constraints");
        vec![
            LanguageModule::tagger_from_layer("tagger", &corpus, &form, all.clone(), "fit-unigram", "pos")
                .expect("module"),
            LanguageModule::vocabulary_from("vocab", &corpus, all, "fit-vocab", &WhitespaceTokenizer, 1)
                .expect("module"),
            LanguageModule::from_taxonomy("tags", tagset(), authored.clone()).expect("module"),
            LanguageModule::from_signature("sig", signature, authored.clone()).expect("module"),
            LanguageModule::opaque("parser", ModuleKind::Parser, "abc", authored)
                .requiring(Port::new("pos", "N").in_tagset(tagset()))
                .providing(Port::new("tree", "word")),
        ]
    }

    fn with(frames: &ConceptFrames, name: &str, replacement: GDSDataFrame) -> ConceptFrames {
        let mut out = ConceptFrames::new();
        for (existing, frame) in frames.iter() {
            out = out.with(existing, if existing == name { replacement.clone() } else { frame.clone() });
        }
        out
    }

    #[test]
    fn every_kind_of_module_round_trips_through_eight_frames_with_its_fingerprint() {
        let before = LanguageFrames { modules: modules() };
        let frames = before.to_frames().expect("frames");
        assert_eq!(frames.names().count(), 8);
        let after = LanguageFrames::from_frames(&frames).expect("read back");
        assert_eq!(after.modules.len(), before.modules.len());
        for (a, b) in after.modules.iter().zip(&before.modules) {
            assert_eq!(a.id(), b.id());
            assert_eq!(a.fingerprint(), b.fingerprint(), "{}", a.id());
            assert_eq!(a.to_record(), b.to_record(), "{}", a.id());
        }
        assert_eq!(after.fingerprint().unwrap(), before.fingerprint().unwrap());
        // No modules at all: still frames, and another fingerprint.
        let none = LanguageFrames { modules: vec![] };
        assert_eq!(LanguageFrames::from_frames(&none.to_frames().unwrap()).unwrap().modules.len(), 0);
        assert_ne!(none.fingerprint().unwrap(), before.fingerprint().unwrap());
    }

    #[test]
    fn a_stored_module_altered_in_its_frames_is_refused_and_so_is_a_stray_row() {
        let frames = (LanguageFrames { modules: modules() }).to_frames().expect("frames");
        let refusal = |frames: &ConceptFrames| match LanguageFrames::from_frames(frames) {
            Err(FrameError::Refused { ground, .. }) => ground,
            other => panic!("expected a refusal, got {other:?}"),
        };

        // A lexicon entry edited: the module no longer gives its content fingerprint.
        let lexicon = frames.get("module_lexicon").unwrap();
        let edited = lexicon
            .with_columns(&[crate::collections::dataframe::when(
                crate::collections::dataframe::col("word").eq(crate::collections::dataframe::lit("dog")),
            )
            .then(crate::collections::dataframe::lit("VBZ"))
            .otherwise(crate::collections::dataframe::col("tag"))
            .alias("tag")])
            .unwrap();
        let ground = refusal(&with(&frames, "module_lexicon", edited));
        assert!(ground.contains("stored as") && ground.contains("its content gives"), "{ground}");

        // A count for a module that is not there.
        let counts = frames.get("module_counts").unwrap();
        let stray = counts
            .with_columns(&[crate::collections::dataframe::lit("ghost").alias("module")])
            .unwrap();
        assert!(refusal(&with(&frames, "module_counts", stray)).contains("`ghost`, which is not a module"));

        // Declarations for a module whose payload has none (the vocabulary).
        let declarations = frames.get("module_declarations").unwrap();
        let extra = declarations
            .head(1)
            .with_columns(&[crate::collections::dataframe::lit("vocab").alias("module")])
            .unwrap();
        let wrong = declarations.vstack(&extra).unwrap();
        assert!(refusal(&with(&frames, "module_declarations", wrong)).contains("no such payload"));

        // A module given twice.
        let table = frames.get("modules").unwrap();
        let doubled = table.vstack(&table.head(1)).unwrap();
        assert!(refusal(&with(&frames, "modules", doubled)).contains("not in order from 0"));
    }
}
