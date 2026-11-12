//! Experiment: the Model as the schema of all subgraphs.
//!
//! A Model is a Faculty:Meaning pair (*indriya* : *artha*). Its Form says which
//! meanings the faculty can disclose, and where. A [`MeaningSchema`] is that Form
//! written down: the attributes a faculty licenses, and for each the meanings it
//! may hold, or, for a node, the attributes licensed beneath it.
//!
//! A Feature's mark is a feature structure, a graph. It is *appropriate* when it
//! embeds in the schema's graph: every path it uses is licensed, and every leaf
//! holds a meaning the faculty can disclose there. Unification alone cannot say
//! this. NLTK's feature structures are untyped, so `[tense=past]` unifies with
//! anything and is merely new information. Appropriateness is the typed layer that
//! unification lacks (Carpenter's *appropriateness conditions*, in miniature).
//!
//! A schema has two extremes, a being and a doing. The beings are the attributes and
//! the meanings they may hold. The doings are the relations among paths: relating is
//! a doing. The first relation is agreement (a reentrancy, NLTK Ch9): two paths must
//! carry compatible meaning, and, as a doing, agreement *propagates* meaning from one
//! path to the other. Each constrains the other: the beings license which relations
//! are well-formed ([`MeaningSchema::issues`]), and the relations determine beings.
//!
//! Appropriateness is closed under taking subgraphs: if a mark is appropriate,
//! every structure that subsumes it (every generalization) is too. That is the
//! sense in which the Model is the schema for *all* the subgraphs.
//!
//! Status: an experiment. It is not wired into [`prepare_model`](super::prep).
//! Refusing an inappropriate mark would be a distinct reason, "ill-typed in the
//! Model", beside "contradicts its essence".

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::collections::dataframe::GDSDataFrame;

use crate::collections::dataset::feature::featstruct::{
    unify_featstruct, FeatDict, FeatReentranceId, FeatStruct, FeatValue,
};

/// What a licensed attribute may hold.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Meaning {
    /// A closed set of atomic meanings, e.g. `{noun, verb}`.
    Atoms(BTreeSet<String>),
    /// Any integer.
    Number,
    /// Any boolean.
    Flag,
    /// A node: a nested structure whose attributes are licensed beneath it.
    Node(MeaningSchema),
}

/// The attributes a faculty licenses, and the meanings each may hold.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MeaningSchema {
    attributes: BTreeMap<String, Meaning>,
    relations: Vec<Relation>,
}

/// A doing: a relation among paths of a mark, in dotted form (`subj.agr`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Relation {
    /// The two paths must carry compatible meaning when both are specified.
    Agree { left: String, right: String },
}

/// Why a schema's relations are not well-formed over its own beings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SchemaIssue {
    /// A relation names a path the schema does not license.
    UnlicensedRelationPath { path: String },
    /// A relation relates paths whose meanings are not the same kind of thing.
    DomainMismatch { left: String, right: String },
}

/// Why a mark is not appropriate to a schema.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inappropriate {
    /// The path is not licensed: the faculty has no such attribute.
    Unlicensed { path: String },
    /// The leaf holds a meaning the faculty cannot disclose there.
    OutsideMeaning { path: String, value: String },
    /// A node was licensed here, but the mark gives a plain value.
    ExpectedNode { path: String },
    /// A plain value was licensed here, but the mark gives a node.
    ExpectedValue { path: String },
    /// A value this experiment does not interpret (a list, a byte range).
    Unsupported { path: String },
    /// Two paths that must agree carry meanings that cannot be the same.
    Disagree { left: String, right: String },
}

impl fmt::Display for Inappropriate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let named = |path: &str| {
            if path.is_empty() {
                "the mark".to_string()
            } else {
                format!("`{path}`")
            }
        };
        match self {
            Self::Unlicensed { path } => write!(f, "{} is not licensed", named(path)),
            Self::OutsideMeaning { path, value } => {
                write!(f, "{} cannot hold `{value}`", named(path))
            }
            Self::ExpectedNode { path } => write!(f, "{} expects a node", named(path)),
            Self::ExpectedValue { path } => write!(f, "{} expects a plain value", named(path)),
            Self::Unsupported { path } => {
                write!(
                    f,
                    "{} holds a value this schema does not interpret",
                    named(path)
                )
            }
            Self::Disagree { left, right } => write!(f, "`{left}` and `{right}` must agree"),
        }
    }
}

/// The meanings a dataset actually realizes for a schema's attributes: the
/// Valuation, the right-hand side, the Arthas. The schema says which meanings are
/// possible; this says which occur. It is a partial map: an attribute the frame
/// has no column for realizes nothing, and only closed-set (atom) attributes held
/// in string columns are read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RealizedMeanings {
    realized: BTreeMap<String, BTreeSet<String>>,
}

impl RealizedMeanings {
    /// The distinct meanings realized for `attribute`, if the frame carries it.
    pub fn values(&self, attribute: &str) -> Option<&BTreeSet<String>> {
        self.realized.get(attribute)
    }

    pub fn attributes(&self) -> impl Iterator<Item = &str> {
        self.realized.keys().map(String::as_str)
    }

    pub fn is_empty(&self) -> bool {
        self.realized.is_empty()
    }
}

impl MeaningSchema {
    pub fn new() -> Self {
        Self::default()
    }

    /// License `attribute` with a closed set of atomic meanings.
    pub fn atoms<I, S>(mut self, attribute: &str, atoms: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let atoms = atoms.into_iter().map(Into::into).collect();
        self.attributes
            .insert(attribute.to_string(), Meaning::Atoms(atoms));
        self
    }

    /// License `attribute` holding any integer.
    pub fn number(mut self, attribute: &str) -> Self {
        self.attributes
            .insert(attribute.to_string(), Meaning::Number);
        self
    }

    /// License `attribute` holding any boolean.
    pub fn flag(mut self, attribute: &str) -> Self {
        self.attributes.insert(attribute.to_string(), Meaning::Flag);
        self
    }

    /// A doing: the paths `left` and `right` (dotted, e.g. `subj.agr`) must agree.
    pub fn agree(mut self, left: &str, right: &str) -> Self {
        self.relations.push(Relation::Agree {
            left: left.to_string(),
            right: right.to_string(),
        });
        self
    }

    /// License `attribute` as a node with its own schema.
    pub fn node(mut self, attribute: &str, schema: MeaningSchema) -> Self {
        self.attributes
            .insert(attribute.to_string(), Meaning::Node(schema));
        self
    }

    /// Every way `mark` fails to be appropriate; empty when it is appropriate.
    pub fn check(&self, mark: &FeatStruct) -> Vec<Inappropriate> {
        let mut found = Vec::new();
        match mark {
            FeatStruct::Dict(dict) => {
                for (attribute, value) in dict {
                    self.check_attribute(attribute, value, "", &mut found);
                }
            }
            FeatStruct::List(_) => found.push(Inappropriate::ExpectedNode {
                path: String::new(),
            }),
        }
        for relation in &self.relations {
            relation.check(mark, &mut found);
        }
        found
    }

    pub fn admits(&self, mark: &FeatStruct) -> bool {
        self.check(mark).is_empty()
    }

    /// The doing: apply the relations to `mark`, so meaning flows along them. Where
    /// one of two agreeing paths is specified and the other is not, the other takes
    /// its meaning; where both are specified they take their unification. Reentrancy
    /// in `mark` is read as agreement and expanded into copies. Refuses a mark that
    /// is not appropriate, since a doing on an ill-formed being has no meaning.
    pub fn propagate(&self, mark: &FeatStruct) -> Result<FeatStruct, Vec<Inappropriate>> {
        let violations = self.check(mark);
        if !violations.is_empty() {
            return Err(violations);
        }
        let mut current = normalized_struct(mark);
        let none = Defs::new();
        for _ in 0..8 {
            let mut changed = false;
            for relation in &self.relations {
                let Relation::Agree { left, right } = relation;
                let side = |path: &str, now: &FeatStruct| {
                    lookup(now, path, &none)
                        .filter(|value| specified(value))
                        .cloned()
                };
                let merged = match (side(left, &current), side(right, &current)) {
                    (Some(a), Some(b)) => merge(&a, &b),
                    (Some(a), None) => Some(a),
                    (None, Some(b)) => Some(b),
                    (None, None) => None,
                };
                let Some(value) = merged else { continue };
                for path in [left, right] {
                    if lookup(&current, path, &none) != Some(&value) {
                        set_path(&mut current, path, value.clone());
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
        Ok(current)
    }

    /// Whether the relations are well-formed over the schema's own beings: every
    /// path licensed, and agreeing paths of the same kind. The beings license the
    /// doings.
    pub fn issues(&self) -> Vec<SchemaIssue> {
        let mut found = Vec::new();
        for relation in &self.relations {
            let Relation::Agree { left, right } = relation;
            let (a, b) = (self.meaning_at(left), self.meaning_at(right));
            for (path, meaning) in [(left, a), (right, b)] {
                if meaning.is_none() {
                    found.push(SchemaIssue::UnlicensedRelationPath { path: path.clone() });
                }
            }
            if let (Some(a), Some(b)) = (a, b) {
                if a != b {
                    found.push(SchemaIssue::DomainMismatch {
                        left: left.clone(),
                        right: right.clone(),
                    });
                }
            }
        }
        found
    }

    fn meaning_at(&self, path: &str) -> Option<&Meaning> {
        let mut schema = self;
        let mut segments = path.split('.').peekable();
        loop {
            let meaning = schema.attributes.get(segments.next()?)?;
            if segments.peek().is_none() {
                return Some(meaning);
            }
            match meaning {
                Meaning::Node(next) => schema = next,
                _ => return None,
            }
        }
    }

    /// The meanings `frame` realizes for this schema's closed-set attributes.
    pub fn realized_in(&self, frame: &GDSDataFrame) -> RealizedMeanings {
        let mut realized = BTreeMap::new();
        for (attribute, meaning) in &self.attributes {
            if !matches!(meaning, Meaning::Atoms(_)) {
                continue;
            }
            let Some(values) = frame
                .dataframe()
                .column(attribute)
                .ok()
                .and_then(|column| column.str().ok())
            else {
                continue;
            };
            realized.insert(
                attribute.clone(),
                values.into_iter().flatten().map(str::to_string).collect(),
            );
        }
        RealizedMeanings { realized }
    }

    /// Every realized meaning the schema does not license: the Valuation failing
    /// the Form.
    pub fn violations_of(&self, realized: &RealizedMeanings) -> Vec<Inappropriate> {
        let mut found = Vec::new();
        for (attribute, values) in &realized.realized {
            if let Some(Meaning::Atoms(domain)) = self.attributes.get(attribute) {
                for value in values.iter().filter(|value| !domain.contains(*value)) {
                    found.push(Inappropriate::OutsideMeaning {
                        path: attribute.clone(),
                        value: value.clone(),
                    });
                }
            }
        }
        found
    }

    fn check_attribute(
        &self,
        attribute: &str,
        value: &FeatValue,
        prefix: &str,
        found: &mut Vec<Inappropriate>,
    ) {
        let path = if prefix.is_empty() {
            attribute.to_string()
        } else {
            format!("{prefix}.{attribute}")
        };
        let Some(meaning) = self.attributes.get(attribute) else {
            found.push(Inappropriate::Unlicensed { path });
            return;
        };
        check_value(meaning, value, path, found);
    }
}

fn check_value(meaning: &Meaning, value: &FeatValue, path: String, found: &mut Vec<Inappropriate>) {
    match value {
        // Underspecified: a meaning not yet determined says nothing against the schema.
        FeatValue::Variable(_) | FeatValue::Reentrant(_) | FeatValue::Null | FeatValue::Empty => {}
        FeatValue::ReentranceDef { value, .. } => check_value(meaning, value, path, found),
        FeatValue::Struct(FeatStruct::Dict(dict)) => match meaning {
            Meaning::Node(schema) => {
                for (attribute, inner) in dict {
                    schema.check_attribute(attribute, inner, &path, found);
                }
            }
            _ => found.push(Inappropriate::ExpectedValue { path }),
        },
        FeatValue::Struct(FeatStruct::List(_))
        | FeatValue::List(_)
        | FeatValue::BytesRange { .. } => found.push(Inappropriate::Unsupported { path }),
        FeatValue::Text(text) => match meaning {
            Meaning::Atoms(atoms) if atoms.contains(text) => {}
            Meaning::Node(_) => found.push(Inappropriate::ExpectedNode { path }),
            _ => found.push(Inappropriate::OutsideMeaning {
                path,
                value: text.clone(),
            }),
        },
        FeatValue::Number(number) => match meaning {
            Meaning::Number => {}
            Meaning::Node(_) => found.push(Inappropriate::ExpectedNode { path }),
            _ => found.push(Inappropriate::OutsideMeaning {
                path,
                value: number.to_string(),
            }),
        },
        FeatValue::Bool(flag) => match meaning {
            Meaning::Flag => {}
            Meaning::Node(_) => found.push(Inappropriate::ExpectedNode { path }),
            _ => found.push(Inappropriate::OutsideMeaning {
                path,
                value: flag.to_string(),
            }),
        },
    }
}

impl Relation {
    fn check(&self, mark: &FeatStruct, found: &mut Vec<Inappropriate>) {
        let Relation::Agree { left, right } = self;
        let defs = defs_of(mark);
        let (Some(a), Some(b)) = (lookup(mark, left, &defs), lookup(mark, right, &defs)) else {
            return;
        };
        if !specified(a) || !specified(b) {
            return;
        }
        if !compatible(&normalized(a, &defs, 0), &normalized(b, &defs, 0)) {
            found.push(Inappropriate::Disagree {
                left: left.clone(),
                right: right.clone(),
            });
        }
    }
}

impl fmt::Display for SchemaIssue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnlicensedRelationPath { path } => {
                write!(f, "a relation names `{path}`, which is not licensed")
            }
            Self::DomainMismatch { left, right } => {
                write!(
                    f,
                    "`{left}` and `{right}` cannot agree: their meanings differ in kind"
                )
            }
        }
    }
}

type Defs<'a> = HashMap<&'a FeatReentranceId, &'a FeatValue>;

fn collect_defs<'a>(value: &'a FeatValue, defs: &mut Defs<'a>) {
    match value {
        FeatValue::ReentranceDef { id, value } => {
            defs.insert(id, value);
            collect_defs(value, defs);
        }
        FeatValue::Struct(FeatStruct::Dict(dict)) => {
            dict.values().for_each(|inner| collect_defs(inner, defs))
        }
        _ => {}
    }
}

fn defs_of(mark: &FeatStruct) -> Defs<'_> {
    let mut defs = Defs::new();
    if let FeatStruct::Dict(dict) = mark {
        dict.values()
            .for_each(|value| collect_defs(value, &mut defs));
    }
    defs
}

/// Follow reentrance definitions and references to the value they name.
fn resolve<'a>(mut value: &'a FeatValue, defs: &Defs<'a>) -> &'a FeatValue {
    for _ in 0..32 {
        match value {
            FeatValue::ReentranceDef { value: inner, .. } => value = inner,
            FeatValue::Reentrant(id) => match defs.get(id) {
                Some(target) => value = target,
                None => return value,
            },
            _ => return value,
        }
    }
    value
}

fn lookup<'a>(mark: &'a FeatStruct, path: &str, defs: &Defs<'a>) -> Option<&'a FeatValue> {
    let FeatStruct::Dict(dict) = mark else {
        return None;
    };
    let mut segments = path.split('.');
    let mut current = resolve(dict.get(segments.next()?)?, defs);
    for segment in segments {
        let FeatValue::Struct(FeatStruct::Dict(inner)) = current else {
            return None;
        };
        current = resolve(inner.get(segment)?, defs);
    }
    Some(current)
}

fn specified(value: &FeatValue) -> bool {
    !matches!(
        value,
        FeatValue::Variable(_) | FeatValue::Null | FeatValue::Empty | FeatValue::Reentrant(_)
    )
}

/// The value with every reentrance expanded into a copy.
fn normalized(value: &FeatValue, defs: &Defs<'_>, depth: usize) -> FeatValue {
    if depth > 32 {
        return value.clone();
    }
    match resolve(value, defs) {
        FeatValue::Struct(FeatStruct::Dict(dict)) => FeatValue::Struct(FeatStruct::Dict(
            dict.iter()
                .map(|(key, inner)| (key.clone(), normalized(inner, defs, depth + 1)))
                .collect(),
        )),
        other => other.clone(),
    }
}

fn normalized_struct(mark: &FeatStruct) -> FeatStruct {
    match mark {
        FeatStruct::Dict(dict) => {
            let defs = defs_of(mark);
            FeatStruct::Dict(
                dict.iter()
                    .map(|(key, value)| (key.clone(), normalized(value, &defs, 0)))
                    .collect(),
            )
        }
        other => other.clone(),
    }
}

fn compatible(a: &FeatValue, b: &FeatValue) -> bool {
    match (a, b) {
        (FeatValue::Struct(x), FeatValue::Struct(y)) => unify_featstruct(x, y, None).is_some(),
        (FeatValue::Struct(_), _) | (_, FeatValue::Struct(_)) => false,
        _ => a == b,
    }
}

fn merge(a: &FeatValue, b: &FeatValue) -> Option<FeatValue> {
    match (a, b) {
        (FeatValue::Struct(x), FeatValue::Struct(y)) => {
            unify_featstruct(x, y, None).map(FeatValue::Struct)
        }
        _ => (a == b).then(|| a.clone()),
    }
}

/// Set `value` at the dotted `path`, creating the nodes on the way.
fn set_path(mark: &mut FeatStruct, path: &str, value: FeatValue) {
    let FeatStruct::Dict(dict) = mark else {
        return;
    };
    let segments: Vec<&str> = path.split('.').collect();
    let Some((last, nodes)) = segments.split_last() else {
        return;
    };
    let mut current = dict;
    for segment in nodes {
        let entry = current
            .entry((*segment).to_string())
            .or_insert_with(|| FeatValue::Struct(FeatStruct::Dict(FeatDict::new())));
        if matches!(
            entry,
            FeatValue::Variable(_) | FeatValue::Null | FeatValue::Empty
        ) {
            *entry = FeatValue::Struct(FeatStruct::Dict(FeatDict::new()));
        }
        let FeatValue::Struct(FeatStruct::Dict(next)) = entry else {
            return;
        };
        current = next;
    }
    current.insert((*last).to_string(), value);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataset::feature::featstruct::{parse_featstruct, subsumes_featstruct};
    use crate::collections::dataset::feature::Feature;
    use crate::collections::dataset::model::prep::{prepare_model, FeatureMark, Modality};
    use crate::collections::dataset::model::{ModelId, ModelKind, ModelSpec, ModelView};
    use crate::collections::dataset::plan::{Plan, PlanSource};

    /// What a tagger faculty can disclose: a part of speech and its agreement.
    fn tagger() -> MeaningSchema {
        MeaningSchema::new()
            .atoms("pos", ["noun", "verb", "adj", "det"])
            .node(
                "agr",
                MeaningSchema::new()
                    .atoms("num", ["sg", "pl"])
                    .number("per"),
            )
            .flag("proper")
    }

    fn mark(text: &str) -> FeatStruct {
        parse_featstruct(text).expect("featstruct")
    }

    #[test]
    fn marks_the_faculty_can_disclose_are_appropriate() {
        let schema = tagger();

        for text in [
            "[]",
            "[pos='noun']",
            "[pos='noun', agr=[num='sg']]",
            "[pos='verb', agr=[num='pl', per=3], proper=True]",
            "[pos=?p, agr=[num=?n]]",
        ] {
            assert_eq!(schema.check(&mark(text)), [], "{text}");
        }
    }

    #[test]
    fn each_way_to_be_inappropriate_is_named_with_its_path() {
        let schema = tagger();
        let only = |text: &str| schema.check(&mark(text));

        assert_eq!(
            only("[tense='past']"),
            [Inappropriate::Unlicensed {
                path: "tense".into()
            }]
        );
        assert_eq!(
            only("[agr=[case='nom']]"),
            [Inappropriate::Unlicensed {
                path: "agr.case".into()
            }]
        );
        assert_eq!(
            only("[pos='purple']"),
            [Inappropriate::OutsideMeaning {
                path: "pos".into(),
                value: "purple".into()
            }]
        );
        assert_eq!(
            only("[agr=[num='dual']]"),
            [Inappropriate::OutsideMeaning {
                path: "agr.num".into(),
                value: "dual".into()
            }]
        );
        assert_eq!(
            only("[agr='sg']"),
            [Inappropriate::ExpectedNode { path: "agr".into() }]
        );
        assert_eq!(
            only("[pos=[num='sg']]"),
            [Inappropriate::ExpectedValue { path: "pos".into() }]
        );
    }

    #[test]
    fn every_violation_is_reported_not_just_the_first() {
        let found = tagger().check(&mark("[pos='purple', tense='past', agr=[num='dual']]"));

        assert_eq!(found.len(), 3, "{found:?}");
    }

    #[test]
    fn universal_particular_singular_are_one_chain_inside_the_schema() {
        let schema = tagger();
        let universal = mark("[]");
        let particular = mark("[pos='noun']");
        let singular = mark("[pos='noun', agr=[num='sg', per=3]]");

        // Subsumption orders them: the universal says least, the singular most.
        assert!(subsumes_featstruct(&universal, &particular));
        assert!(subsumes_featstruct(&particular, &singular));
        assert!(!subsumes_featstruct(&singular, &particular));
        for structure in [&universal, &particular, &singular] {
            assert!(schema.admits(structure));
        }
    }

    #[test]
    fn appropriateness_is_closed_under_taking_subgraphs() {
        // If b is appropriate and a subsumes b (a is a generalization of b, a
        // subgraph), then a is appropriate. The Model is the schema for all of them.
        let schema = tagger();
        let marks: Vec<FeatStruct> = [
            "[]",
            "[pos='noun']",
            "[pos='purple']",
            "[tense='past']",
            "[pos='noun', agr=[num='sg']]",
            "[pos='noun', agr=[num='sg', per=3]]",
            "[agr=[num='sg']]",
            "[agr=[num='dual']]",
            "[pos=?p]",
            "[pos='verb', proper=True]",
        ]
        .iter()
        .map(|text| mark(text))
        .collect();

        let mut checked = 0;
        for a in &marks {
            for b in &marks {
                if subsumes_featstruct(a, b) && schema.admits(b) {
                    assert!(schema.admits(a), "{a:?} generalizes {b:?}");
                    checked += 1;
                }
            }
        }
        assert!(checked > 10, "only {checked} pairs exercised");
    }

    #[test]
    fn unification_is_untyped_but_the_schema_is_not() {
        // The four quadrants of (appropriate to the Form) x (consistent with the Essence).
        let schema = tagger();
        let seed = mark("[pos='noun']");
        let feature =
            |name: &str| Feature::new(Plan::new(PlanSource::Var("x".to_string()))).named(name);
        let spec = ModelSpec {
            id: ModelId("experiment.tagger".to_string()),
            kind: ModelKind::Tagger,
            input: ModelView::Tokens,
            output: ModelView::Tags,
            description: None,
        };
        let marks = [
            ("fits", "[agr=[num='sg']]"), // appropriate, consistent: extends the essence
            ("clashes", "[pos='verb']"),  // appropriate, contradicts the essence
            ("nonsense", "[tense='past']"), // inappropriate, yet unification accepts it
            ("both", "[pos='purple']"),   // inappropriate and contradicts the essence
        ];
        let essence = prepare_model(
            spec,
            Some(seed),
            marks
                .iter()
                .map(|(name, text)| FeatureMark::optional(feature(name), mark(text)))
                .collect(),
        )
        .expect("prepared");

        let outcome = |name: &str| {
            let marked = essence
                .features
                .iter()
                .find(|m| m.feature.name() == Some(name))
                .expect("feature");
            (
                marked.modality != Modality::Impossible,
                schema.admits(marked.mark.as_ref().expect("mark")),
            )
        };

        // (consistent with the essence, appropriate to the form)
        assert_eq!(outcome("fits"), (true, true));
        assert_eq!(outcome("clashes"), (false, true));
        // Unification cannot tell nonsense from information: this is why the typed layer is needed.
        assert_eq!(outcome("nonsense"), (true, false));
        assert_eq!(outcome("both"), (false, false));
    }

    #[test]
    fn violations_read_as_sentences() {
        let text = |violation: Inappropriate| violation.to_string();

        assert_eq!(
            text(Inappropriate::Unlicensed {
                path: "tense".into()
            }),
            "`tense` is not licensed"
        );
        assert_eq!(
            text(Inappropriate::OutsideMeaning {
                path: "pos".into(),
                value: "purple".into()
            }),
            "`pos` cannot hold `purple`"
        );
        assert_eq!(
            text(Inappropriate::ExpectedNode {
                path: String::new()
            }),
            "the mark expects a node"
        );
    }

    #[test]
    fn the_valuation_is_the_meanings_the_data_realizes_and_can_fail_the_form() {
        use crate::tbl_def;
        let frame = tbl_def!(
            (pos: ["noun", "verb", "purple", "noun"]),
            (n: i64 => [1, 2, 3, 4]),
        )
        .expect("frame");
        let schema = tagger();

        let realized = schema.realized_in(&frame);

        // Only closed-set attributes the frame has a column for are read: a partial map.
        assert_eq!(realized.attributes().collect::<Vec<_>>(), ["pos"]);
        assert_eq!(
            realized.values("pos"),
            Some(&BTreeSet::from(
                ["noun", "verb", "purple"].map(String::from)
            ))
        );
        assert!(realized.values("agr").is_none());
        // The schema says what is possible; the valuation says what occurs.
        assert_eq!(
            schema.violations_of(&realized),
            [Inappropriate::OutsideMeaning {
                path: "pos".into(),
                value: "purple".into()
            }]
        );
    }

    /// A schema with a doing: the subject's agreement and the verb's must agree.
    fn agreeing() -> MeaningSchema {
        let agr = || MeaningSchema::new().atoms("num", ["sg", "pl"]);
        MeaningSchema::new()
            .atoms("pos", ["noun", "verb"])
            .node("subj", MeaningSchema::new().node("agr", agr()))
            .node("agr", agr())
            .agree("subj.agr", "agr")
    }

    #[test]
    fn agreement_is_checked_when_both_sides_are_specified() {
        let schema = agreeing();

        for text in [
            "[subj=[agr=[num='sg']], agr=[num='sg']]",
            "[subj=[agr=[num='sg']]]",
            "[agr=[num='pl']]",
            "[subj=[agr=[num=?n]], agr=[num='pl']]",
            "[]",
        ] {
            assert_eq!(schema.check(&mark(text)), [], "{text}");
        }
        assert_eq!(
            schema.check(&mark("[subj=[agr=[num='sg']], agr=[num='pl']]")),
            [Inappropriate::Disagree {
                left: "subj.agr".into(),
                right: "agr".into()
            }]
        );
    }

    #[test]
    fn reentrancy_is_agreement() {
        let schema = agreeing();

        // One node, two paths: they agree by being the same thing.
        assert_eq!(
            schema.check(&mark("[subj=[agr=(1)[num='sg']], agr->(1)]")),
            []
        );
    }

    #[test]
    fn relating_is_a_doing_it_propagates_meaning_along_the_relation() {
        let schema = agreeing();
        let done = |text: &str| schema.propagate(&mark(text)).expect("propagated");

        // One side specified: the other takes its meaning, in either direction.
        assert_eq!(
            done("[subj=[agr=[num='sg']]]"),
            mark("[subj=[agr=[num='sg']], agr=[num='sg']]")
        );
        assert_eq!(
            done("[agr=[num='pl']]"),
            mark("[subj=[agr=[num='pl']], agr=[num='pl']]")
        );
        // An unbound meaning is determined by the side that has one.
        assert_eq!(
            done("[subj=[agr=[num=?n]], agr=[num='pl']]"),
            mark("[subj=[agr=[num='pl']], agr=[num='pl']]")
        );
        // Reentrancy is read as agreement and expanded.
        assert_eq!(
            done("[subj=[agr=(1)[num='sg']], agr->(1)]"),
            mark("[subj=[agr=[num='sg']], agr=[num='sg']]")
        );
        // Doing is idempotent, and its result is itself appropriate.
        let once = done("[subj=[agr=[num='sg']]]");
        assert_eq!(schema.propagate(&once).expect("again"), once);
        assert!(schema.admits(&once));
    }

    #[test]
    fn a_doing_on_an_ill_formed_being_has_no_meaning() {
        let schema = agreeing();

        let refused = schema
            .propagate(&mark("[subj=[agr=[num='sg']], agr=[num='pl']]"))
            .expect_err("the two cannot agree");

        assert_eq!(
            refused,
            [Inappropriate::Disagree {
                left: "subj.agr".into(),
                right: "agr".into()
            }]
        );
        assert!(schema.propagate(&mark("[tense='past']")).is_err());
    }

    #[test]
    fn the_beings_license_which_doings_are_well_formed() {
        assert_eq!(agreeing().issues(), []);

        let unlicensed = agreeing().agree("subj.agr", "nope");
        assert_eq!(
            unlicensed.issues(),
            [SchemaIssue::UnlicensedRelationPath {
                path: "nope".into()
            }]
        );
        // `pos` holds atoms and `agr` is a node: they are not the same kind of thing.
        let mismatched = agreeing().agree("pos", "agr");
        assert_eq!(
            mismatched.issues(),
            [SchemaIssue::DomainMismatch {
                left: "pos".into(),
                right: "agr".into()
            }]
        );
    }

    #[test]
    fn appropriateness_with_relations_is_still_closed_under_subgraphs() {
        let schema = agreeing();
        let marks: Vec<FeatStruct> = [
            "[]",
            "[pos='noun']",
            "[subj=[agr=[num='sg']]]",
            "[agr=[num='sg']]",
            "[subj=[agr=[num='sg']], agr=[num='sg']]",
            "[subj=[agr=[num='sg']], agr=[num='pl']]",
            "[subj=[agr=(1)[num='sg']], agr->(1)]",
            "[subj=[agr=[num=?n]], agr=[num='pl']]",
            "[tense='past']",
        ]
        .iter()
        .map(|text| mark(text))
        .collect();

        let mut checked = 0;
        for a in &marks {
            for b in &marks {
                if subsumes_featstruct(a, b) && schema.admits(b) {
                    assert!(schema.admits(a), "{a:?} generalizes {b:?}");
                    checked += 1;
                }
            }
        }
        assert!(checked > 8, "only {checked} pairs exercised");
    }

    #[test]
    fn box_1_does_not_fold_an_inappropriate_mark_into_the_essence() {
        use crate::collections::dataset::model::prep::prepare_model_in;

        let feature =
            |name: &str| Feature::new(Plan::new(PlanSource::Var("x".to_string()))).named(name);
        let spec = ModelSpec {
            id: ModelId("experiment.tagger".to_string()),
            kind: ModelKind::Tagger,
            input: ModelView::Tokens,
            output: ModelView::Tags,
            description: None,
        };
        let marks = || {
            vec![
                FeatureMark::optional(feature("nonsense"), mark("[pos='purple']")),
                FeatureMark::optional(feature("fine"), mark("[pos='noun']")),
            ]
        };

        // Without the Form, the nonsense mark is accepted and makes the next one Impossible.
        let blind = prepare_model(spec.clone(), None, marks()).expect("prepared");
        assert_eq!(blind.features[1].modality, Modality::Impossible);

        // With the Form it is stamped Unknown and never unified, so `fine` stands.
        let schema = tagger();
        let typed = prepare_model_in(spec, None, marks(), None, Some(&schema)).expect("prepared");
        assert_eq!(typed.features[0].modality, Modality::Unknown);
        assert!(typed.features[0]
            .derivation
            .note
            .contains("`pos` cannot hold `purple`"));
        assert_ne!(typed.features[1].modality, Modality::Impossible);
        assert_eq!(typed.accumulated, Some(mark("[pos='noun']")));
    }
}
