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
//! Model preparation uses this schema to judge each Feature's partial structure
//! and to distinguish inappropriate content from a contradiction of the essence.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::collections::dataframe::GDSDataFrame;
use crate::collections::dataset::core::taxonomy::{
    Compatibility, Taxonomy, TaxonomyDiff, TaxonomyError,
};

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
    /// A sort of the schema's [`Taxonomy`]: the attribute holds that sort or any sort
    /// below it. A closed set of atoms is the flat case; a hierarchy lets the Form say
    /// `N` and mean `NN`, `NNP` and `NNS` too, and lets Features at different levels of
    /// the hierarchy unify.
    Sort(String),
    /// A node: a nested structure whose attributes are licensed beneath it.
    Node(MeaningSchema),
}

/// The attributes a faculty licenses, and the meanings each may hold.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MeaningSchema {
    attributes: BTreeMap<String, Meaning>,
    relations: Vec<Relation>,
    /// The type hierarchy the [`Meaning::Sort`] attributes (at any depth) draw on. Held
    /// by value, at the root, so the Form is self-contained when it is persisted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sorts: Option<Taxonomy>,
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
    /// A path holds a sort the schema's Taxonomy does not have (or there is none).
    UnknownSort { path: String, sort: String },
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

    /// License `attribute` holding a sort of the schema's Taxonomy, or any sort below it.
    pub fn sort(mut self, attribute: &str, sort: &str) -> Self {
        self.attributes
            .insert(attribute.to_string(), Meaning::Sort(sort.to_string()));
        self
    }

    /// The licensed attributes and their meanings, by name.
    pub fn entries(&self) -> &BTreeMap<String, Meaning> {
        &self.attributes
    }

    /// The doings, in the order they were declared.
    pub fn relations(&self) -> &[Relation] {
        &self.relations
    }

    /// A schema from its parts, as they are stored: attributes, relations in order, and the root's type hierarchy.
    pub fn from_parts(
        attributes: BTreeMap<String, Meaning>,
        relations: Vec<Relation>,
        sorts: Option<Taxonomy>,
    ) -> Self {
        Self {
            attributes,
            relations,
            sorts,
        }
    }

    /// The type hierarchy the [`Meaning::Sort`] attributes draw on.
    pub fn with_taxonomy(mut self, taxonomy: Taxonomy) -> Self {
        self.sorts = Some(taxonomy);
        self
    }

    pub fn taxonomy(&self) -> Option<&Taxonomy> {
        self.sorts.as_ref()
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
                    self.check_attribute(attribute, value, "", self.sorts.as_ref(), &mut found);
                }
            }
            FeatStruct::List(_) => found.push(Inappropriate::ExpectedNode {
                path: String::new(),
            }),
        }
        for relation in &self.relations {
            relation.check(self, mark, &mut found);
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
                    (Some(a), Some(b)) => self.merge_at(left, &a, &b),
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
                if !self.same_kind(a, b) {
                    found.push(SchemaIssue::DomainMismatch {
                        left: left.clone(),
                        right: right.clone(),
                    });
                }
            }
        }
        self.sort_issues(self.sorts.as_ref(), "", &mut found);
        found
    }

    /// Every [`Meaning::Sort`] in the schema must name a sort of the Taxonomy.
    fn sort_issues(&self, sorts: Option<&Taxonomy>, prefix: &str, found: &mut Vec<SchemaIssue>) {
        for (attribute, meaning) in &self.attributes {
            let path = if prefix.is_empty() {
                attribute.clone()
            } else {
                format!("{prefix}.{attribute}")
            };
            match meaning {
                Meaning::Sort(sort) if !sorts.is_some_and(|taxonomy| taxonomy.contains(sort)) => {
                    found.push(SchemaIssue::UnknownSort {
                        path,
                        sort: sort.clone(),
                    });
                }
                Meaning::Node(inner) => inner.sort_issues(sorts, &path, found),
                _ => {}
            }
        }
    }

    /// Whether two meanings are the same kind of thing. Two sorts are, when some sort
    /// is both (they unify in the Taxonomy); anything else, when equal.
    fn same_kind(&self, a: &Meaning, b: &Meaning) -> bool {
        match (a, b) {
            (Meaning::Sort(x), Meaning::Sort(y)) => self
                .sorts
                .as_ref()
                .is_some_and(|taxonomy| matches!(taxonomy.unify(x, y), Ok(Some(_)))),
            _ => a == b,
        }
    }

    /// Whether the values of two agreeing paths are compatible; sort-aware at a sort.
    fn compatible_at(&self, path: &str, a: &FeatValue, b: &FeatValue) -> bool {
        match (self.meaning_at(path), a, b) {
            (Some(Meaning::Sort(_)), FeatValue::Text(x), FeatValue::Text(y)) => self
                .sorts
                .as_ref()
                .is_some_and(|taxonomy| matches!(taxonomy.unify(x, y), Ok(Some(_)))),
            _ => compatible(a, b),
        }
    }

    /// The meeting of two agreeing paths' values: for sorts, the sort that is both.
    fn merge_at(&self, path: &str, a: &FeatValue, b: &FeatValue) -> Option<FeatValue> {
        match (self.meaning_at(path), a, b) {
            (Some(Meaning::Sort(_)), FeatValue::Text(x), FeatValue::Text(y)) => self
                .sorts
                .as_ref()?
                .unify(x, y)
                .ok()
                .flatten()
                .map(FeatValue::Text),
            _ => merge(a, b),
        }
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
            if !matches!(meaning, Meaning::Atoms(_) | Meaning::Sort(_)) {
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
            match self.attributes.get(attribute) {
                Some(Meaning::Atoms(domain)) => {
                    for value in values.iter().filter(|value| !domain.contains(*value)) {
                        found.push(Inappropriate::OutsideMeaning {
                            path: attribute.clone(),
                            value: value.clone(),
                        });
                    }
                }
                Some(Meaning::Sort(sort)) => {
                    for value in values
                        .iter()
                        .filter(|value| !holds_sort(self.sorts.as_ref(), sort, value))
                    {
                        found.push(Inappropriate::OutsideMeaning {
                            path: attribute.clone(),
                            value: value.clone(),
                        });
                    }
                }
                _ => {}
            }
        }
        found
    }

    /// What this Form, taken as the newer, changes about an `older` one: attributes added and
    /// removed, the meanings they may hold widened or narrowed, agreements added and dropped,
    /// and the type hierarchy. The verdict is [`SchemaDiff::compatibility`]: do marks and
    /// valuations made under the older Form still mean what they meant? This is the Mind
    /// asking what a new Mark would change about it.
    pub fn diff(&self, older: &MeaningSchema) -> Result<SchemaDiff, TaxonomyError> {
        let mut changes = Vec::new();
        older.diff_attributes(self, "", &mut changes);
        for relation in &older.relations {
            if !self.relations.contains(relation) {
                let Relation::Agree { left, right } = relation;
                changes.push(SchemaChange {
                    path: String::new(),
                    change: format!("agreement of `{left}` and `{right}` dropped"),
                    compatibility: Compatibility::Widening,
                });
            }
        }
        for relation in &self.relations {
            if !older.relations.contains(relation) {
                let Relation::Agree { left, right } = relation;
                changes.push(SchemaChange {
                    path: String::new(),
                    change: format!("agreement of `{left}` and `{right}` added"),
                    compatibility: Compatibility::Breaking,
                });
            }
        }
        let taxonomy = match (&older.sorts, &self.sorts) {
            (Some(old), Some(new)) => Some(old.diff(new)?),
            (Some(_), None) => {
                changes.push(SchemaChange {
                    path: String::new(),
                    change: "the type hierarchy is gone".to_string(),
                    compatibility: Compatibility::Breaking,
                });
                None
            }
            _ => None,
        };
        Ok(SchemaDiff { changes, taxonomy })
    }

    /// `self` is the older Form, `newer` the one it is compared with.
    fn diff_attributes(&self, newer: &MeaningSchema, prefix: &str, out: &mut Vec<SchemaChange>) {
        let path = |attribute: &str| {
            if prefix.is_empty() {
                attribute.to_string()
            } else {
                format!("{prefix}.{attribute}")
            }
        };
        let change = |attribute: &str, text: String, compatibility: Compatibility| SchemaChange {
            path: path(attribute),
            change: text,
            compatibility,
        };
        for (attribute, was) in &self.attributes {
            let Some(now) = newer.attributes.get(attribute) else {
                out.push(change(
                    attribute,
                    "removed".to_string(),
                    Compatibility::Breaking,
                ));
                continue;
            };
            match (was, now) {
                _ if was == now => {}
                (Meaning::Atoms(old), Meaning::Atoms(new)) => {
                    let added: Vec<&String> = new.difference(old).collect();
                    let dropped: Vec<&String> = old.difference(new).collect();
                    if dropped.is_empty() {
                        out.push(change(
                            attribute,
                            format!("atoms +{added:?}"),
                            Compatibility::Widening,
                        ));
                    } else {
                        out.push(change(
                            attribute,
                            format!("atoms -{dropped:?}"),
                            Compatibility::Breaking,
                        ));
                    }
                }
                (Meaning::Sort(old), Meaning::Sort(new)) => {
                    let widened = newer
                        .sorts
                        .as_ref()
                        .is_some_and(|taxonomy| taxonomy.subsumes(new, old).unwrap_or(false));
                    out.push(change(
                        attribute,
                        format!("licenses `{new}`, was `{old}`"),
                        if widened {
                            Compatibility::Widening
                        } else {
                            Compatibility::Breaking
                        },
                    ));
                }
                (Meaning::Node(old), Meaning::Node(new)) => {
                    old.diff_attributes(new, &path(attribute), out);
                }
                _ => out.push(change(
                    attribute,
                    "holds a different kind of meaning".to_string(),
                    Compatibility::Breaking,
                )),
            }
        }
        for attribute in newer.attributes.keys() {
            if !self.attributes.contains_key(attribute) {
                out.push(change(
                    attribute,
                    "added".to_string(),
                    Compatibility::Conservative,
                ));
            }
        }
    }

    /// The sort or atom a mark says at a top-level attribute, if it says one.
    fn said(mark: Option<&FeatStruct>, attribute: &str) -> Option<String> {
        let FeatStruct::Dict(dict) = mark? else {
            return None;
        };
        match dict.get(attribute)? {
            FeatValue::Text(text) => Some(text.clone()),
            FeatValue::ReentranceDef { value, .. } => match &**value {
                FeatValue::Text(text) => Some(text.clone()),
                _ => None,
            },
            _ => None,
        }
    }

    /// Type a dependency: a Feature reads `column`, which another adds. The provider's mark
    /// is read as its promise about the column and the reader's as its requirement. Where
    /// the Form licenses `column` as a sort (or a closed set of atoms) and both marks say
    /// one, the edge is well typed when the provided sort is the required one or below it
    /// (for atoms, the same atom); otherwise it is ill typed. A column the Form does not
    /// have, or a mark that is silent about it, leaves the edge untyped.
    pub fn type_edge(
        &self,
        column: &str,
        provider_mark: Option<&FeatStruct>,
        reader_mark: Option<&FeatStruct>,
    ) -> EdgeTyping {
        let (Some(provides), Some(requires)) = (
            Self::said(provider_mark, column),
            Self::said(reader_mark, column),
        ) else {
            return EdgeTyping::Untyped;
        };
        let fits = match self.attributes.get(column) {
            Some(Meaning::Sort(_)) => match &self.sorts {
                Some(taxonomy) => taxonomy.subsumes(&requires, &provides).unwrap_or(false),
                None => return EdgeTyping::Untyped,
            },
            Some(Meaning::Atoms(_)) => requires == provides,
            _ => return EdgeTyping::Untyped,
        };
        if fits {
            EdgeTyping::WellTyped {
                column: column.to_string(),
            }
        } else {
            EdgeTyping::IllTyped {
                column: column.to_string(),
                requires,
                provides,
            }
        }
    }

    /// The sort or atom a mark promises or requires of `column`, if the Form licenses the
    /// column as a sort or atoms and the mark says one.
    pub fn sort_said_of(&self, mark: Option<&FeatStruct>, column: &str) -> Option<String> {
        match self.attributes.get(column) {
            Some(Meaning::Sort(_)) | Some(Meaning::Atoms(_)) => Self::said(mark, column),
            _ => None,
        }
    }

    /// Whether `value` is at or below `promised` for `column`: a sort below a sort, an
    /// atom equal to an atom. Used to hold the data to a provider's promise.
    pub fn keeps_promise(&self, column: &str, promised: &str, value: &str) -> bool {
        match self.attributes.get(column) {
            Some(Meaning::Sort(_)) => holds_sort(self.sorts.as_ref(), promised, value),
            Some(Meaning::Atoms(_)) => promised == value,
            _ => true,
        }
    }

    /// Unify two marks under the Form. NLTK's unifier compares atoms for equality, which
    /// is wrong for sorts: `NN` and `N` are not in conflict, `N` is simply more general.
    /// So at each [`Meaning::Sort`] the two values are first brought to the sort that
    /// is both (the Taxonomy's unifier; none is a clash), and then NLTK's unification
    /// does the rest, structure sharing included. `None` when the marks contradict.
    pub fn unify_marks(&self, left: &FeatStruct, right: &FeatStruct) -> Option<FeatStruct> {
        let (mut left, mut right) = (left.clone(), right.clone());
        if let Some(taxonomy) = &self.sorts {
            if !self.align_sorts(taxonomy, &mut left, &mut right) {
                return None;
            }
        }
        unify_featstruct(&left, &right, None)
    }

    /// Set each sort-valued leaf, in both marks, to the sort that is both; false if
    /// some pair has none.
    fn align_sorts(
        &self,
        taxonomy: &Taxonomy,
        left: &mut FeatStruct,
        right: &mut FeatStruct,
    ) -> bool {
        let (FeatStruct::Dict(left), FeatStruct::Dict(right)) = (left, right) else {
            return true;
        };
        for (attribute, meaning) in &self.attributes {
            match meaning {
                Meaning::Sort(_) => {
                    if let (Some(FeatValue::Text(x)), Some(FeatValue::Text(y))) =
                        (left.get(attribute), right.get(attribute))
                    {
                        let Ok(Some(both)) = taxonomy.unify(x, y) else {
                            return false;
                        };
                        left.insert(attribute.clone(), FeatValue::Text(both.clone()));
                        right.insert(attribute.clone(), FeatValue::Text(both));
                    }
                }
                Meaning::Node(inner) => {
                    if let (
                        Some(FeatValue::Struct(left_inner)),
                        Some(FeatValue::Struct(right_inner)),
                    ) = (left.get_mut(attribute), right.get_mut(attribute))
                    {
                        if !inner.align_sorts(taxonomy, left_inner, right_inner) {
                            return false;
                        }
                    }
                }
                _ => {}
            }
        }
        true
    }

    /// Hierarchical reflection of the Valuation: the sorts `attribute` realizes, and every
    /// sort above them up to the sort the Form licenses there. Where the Valuation says
    /// `NNP` and `NNS`, the Form's reflection also says `N`: the meaning at each level
    /// of the hierarchy that the data supports. `None` if `attribute` is not a sort
    /// attribute or the frame has no column for it.
    pub fn reflect(
        &self,
        realized: &RealizedMeanings,
        attribute: &str,
    ) -> Option<BTreeSet<String>> {
        let Some(Meaning::Sort(licensed)) = self.attributes.get(attribute) else {
            return None;
        };
        let taxonomy = self.sorts.as_ref()?;
        let mut reflected = BTreeSet::new();
        for value in realized.values(attribute)? {
            if !holds_sort(Some(taxonomy), licensed, value) {
                continue;
            }
            reflected.insert(value.clone());
            for above in taxonomy.ancestors(value).ok()? {
                if taxonomy.subsumes(licensed, &above).unwrap_or(false) {
                    reflected.insert(above);
                }
            }
        }
        Some(reflected)
    }

    fn check_attribute(
        &self,
        attribute: &str,
        value: &FeatValue,
        prefix: &str,
        sorts: Option<&Taxonomy>,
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
        check_value(meaning, value, path, sorts, found);
    }
}

fn check_value(
    meaning: &Meaning,
    value: &FeatValue,
    path: String,
    sorts: Option<&Taxonomy>,
    found: &mut Vec<Inappropriate>,
) {
    match value {
        // Underspecified: a meaning not yet determined says nothing against the schema.
        FeatValue::Variable(_) | FeatValue::Reentrant(_) | FeatValue::Null | FeatValue::Empty => {}
        FeatValue::ReentranceDef { value, .. } => check_value(meaning, value, path, sorts, found),
        FeatValue::Struct(FeatStruct::Dict(dict)) => match meaning {
            Meaning::Node(schema) => {
                for (attribute, inner) in dict {
                    schema.check_attribute(attribute, inner, &path, sorts, found);
                }
            }
            _ => found.push(Inappropriate::ExpectedValue { path }),
        },
        FeatValue::Struct(FeatStruct::List(_))
        | FeatValue::List(_)
        | FeatValue::BytesRange { .. } => found.push(Inappropriate::Unsupported { path }),
        FeatValue::Text(text) => match meaning {
            Meaning::Atoms(atoms) if atoms.contains(text) => {}
            Meaning::Sort(sort) if holds_sort(sorts, sort, text) => {}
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

/// Unify two marks the way the Model's Form says: by its type hierarchy where it has
/// one ([`MeaningSchema::unify_marks`]), by NLTK's unifier alone where it does not.
/// Every place that folds marks into an essence goes through this.
pub fn unify_under(
    schema: Option<&MeaningSchema>,
    left: &FeatStruct,
    right: &FeatStruct,
) -> Option<FeatStruct> {
    match schema.filter(|schema| schema.taxonomy().is_some()) {
        Some(schema) => schema.unify_marks(left, right),
        None => unify_featstruct(left, right, None),
    }
}

/// Whether `value` is `sort` or a sort below it in `sorts`. With no Taxonomy no sort is known.
fn holds_sort(sorts: Option<&Taxonomy>, sort: &str, value: &str) -> bool {
    sorts.is_some_and(|taxonomy| taxonomy.subsumes(sort, value).unwrap_or(false))
}

impl Relation {
    fn check(&self, schema: &MeaningSchema, mark: &FeatStruct, found: &mut Vec<Inappropriate>) {
        let Relation::Agree { left, right } = self;
        let defs = defs_of(mark);
        let (Some(a), Some(b)) = (lookup(mark, left, &defs), lookup(mark, right, &defs)) else {
            return;
        };
        if !specified(a) || !specified(b) {
            return;
        }
        if !schema.compatible_at(left, &normalized(a, &defs, 0), &normalized(b, &defs, 0)) {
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
            Self::UnknownSort { path, sort } => {
                write!(
                    f,
                    "`{path}` holds sort `{sort}`, which the taxonomy does not have"
                )
            }
        }
    }
}

/// One change between two Forms, at a path (`agr.num`, or empty for the whole).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaChange {
    pub path: String,
    /// What changed, briefly: `added`, `removed`, `atoms +x`, `licenses N, was word`, ...
    pub change: String,
    /// The change's own verdict on marks written under the older Form.
    pub compatibility: Compatibility,
}

/// What a newer Form changes about an older one; see [`MeaningSchema::diff`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaDiff {
    pub changes: Vec<SchemaChange>,
    /// The type hierarchy, when both Forms have one.
    pub taxonomy: Option<TaxonomyDiff>,
}

impl SchemaDiff {
    /// The verdict on marks written under the older Form: the worst of its changes and of
    /// the hierarchy's.
    pub fn compatibility(&self) -> Compatibility {
        self.changes
            .iter()
            .map(|change| change.compatibility)
            .chain(self.taxonomy.iter().map(TaxonomyDiff::compatibility))
            .max()
            .unwrap_or(Compatibility::Identical)
    }
}

/// How a dependency between two Features fares under the Model's Form.
///
/// A Feature that reads a column another adds is a link; the Form types it when it
/// licenses that column as an attribute and both marks say something about it. The
/// provider's mark is its promise about the column, the reader's its requirement: the
/// edge is well typed when what is provided is at least as specific as what is required.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EdgeTyping {
    /// The Form says nothing about the column, or one of the two marks does not.
    Untyped,
    /// The provider's sort is at or below the reader's.
    WellTyped { column: String },
    /// The reader requires `requires`, but the provider only provides `provides`.
    IllTyped {
        column: String,
        requires: String,
        provides: String,
    },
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
    use crate::collections::dataset::plan::prep::{prepare_model, JudgmentInput, Modality};
    use crate::collections::dataset::model::{ModelId, ModelKind, ModelSpec, ModelView};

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
            |name: &str| Feature::empty().named(name);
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
                .map(|(name, text)| JudgmentInput::optional(feature(name), mark(text)))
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
                schema.admits(marked.structure.as_ref().expect("mark")),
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
        use crate::collections::dataset::plan::prep::prepare_model_in;

        let feature =
            |name: &str| Feature::empty().named(name);
        let spec = ModelSpec {
            id: ModelId("experiment.tagger".to_string()),
            kind: ModelKind::Tagger,
            input: ModelView::Tokens,
            output: ModelView::Tags,
            description: None,
        };
        let marks = || {
            vec![
                JudgmentInput::optional(feature("nonsense"), mark("[pos='purple']")),
                JudgmentInput::optional(feature("fine"), mark("[pos='noun']")),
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

    // ---- a Form with a type hierarchy -------------------------------------------------

    /// A slice of the Penn tagset; NNPS is both proper and plural.
    fn tags() -> Taxonomy {
        Taxonomy::from_edges(
            [
                ("N", "word"),
                ("V", "word"),
                ("NN", "N"),
                ("NNS", "N"),
                ("NNP", "N"),
                ("NNPS", "NNP"),
                ("NNPS", "NNS"),
                ("VB", "V"),
                ("VBD", "V"),
            ]
            .map(|(a, b)| (a.to_string(), b.to_string())),
        )
        .expect("bounded complete")
    }

    /// A tagger whose `pos` is any word sort, and whose `agr.pos` is only a noun sort.
    fn hierarchical() -> MeaningSchema {
        MeaningSchema::new()
            .with_taxonomy(tags())
            .sort("pos", "word")
            .node("head", MeaningSchema::new().sort("pos", "N"))
            .flag("proper")
    }

    #[test]
    fn a_value_is_appropriate_when_its_sort_is_at_or_below_the_licensed_one() {
        let schema = hierarchical();

        for text in [
            "[pos='NNP']",
            "[pos='word']",
            "[pos='VBD']",
            "[head=[pos='NNS']]",
        ] {
            assert_eq!(schema.check(&mark(text)), [], "{text}");
        }
        // below `word` is anything; below `N` only the noun sorts
        assert_eq!(
            schema.check(&mark("[head=[pos='VB']]")),
            [Inappropriate::OutsideMeaning {
                path: "head.pos".into(),
                value: "VB".into()
            }]
        );
        assert_eq!(
            schema.check(&mark("[pos='purple']")),
            [Inappropriate::OutsideMeaning {
                path: "pos".into(),
                value: "purple".into()
            }]
        );
        assert!(schema.issues().is_empty());
    }

    #[test]
    fn a_sort_the_taxonomy_lacks_is_a_schema_issue() {
        let schema = MeaningSchema::new()
            .with_taxonomy(tags())
            .sort("pos", "word")
            .node("head", MeaningSchema::new().sort("pos", "ADJ"));
        let without = MeaningSchema::new().sort("pos", "word");

        assert_eq!(
            schema.issues(),
            [SchemaIssue::UnknownSort {
                path: "head.pos".into(),
                sort: "ADJ".into()
            }]
        );
        // no taxonomy: no sort is known, and nothing is appropriate
        assert_eq!(without.issues().len(), 1);
        assert!(!without.admits(&mark("[pos='word']")));
    }

    fn box_1(
        schema: Option<&MeaningSchema>,
        marks: &[(&str, &str)],
    ) -> Vec<(String, Modality, Option<FeatStruct>)> {
        use crate::collections::dataset::plan::prep::prepare_model_in;
        let feature =
            |name: &str| Feature::empty().named(name);
        let spec = ModelSpec {
            id: ModelId("experiment.tagger".to_string()),
            kind: ModelKind::Tagger,
            input: ModelView::Tokens,
            output: ModelView::Tags,
            description: None,
        };
        let essence = prepare_model_in(
            spec,
            None,
            marks
                .iter()
                .map(|(name, text)| JudgmentInput::optional(feature(name), mark(text)))
                .collect(),
            None,
            schema,
        )
        .expect("prepared");
        // Report each feature's modality and the essence after the last one.
        let last = essence.accumulated.clone();
        essence
            .features
            .iter()
            .map(|marked| {
                (
                    marked.feature.name().unwrap().to_string(),
                    marked.modality,
                    last.clone(),
                )
            })
            .collect()
    }

    #[test]
    fn box_1_refines_entails_and_contradicts_by_the_hierarchy() {
        let schema = hierarchical();
        let marks = [
            ("noun", "[pos='N']"),
            ("proper", "[pos='NNP']"), // below N: refines the essence to NNP
            ("plural", "[pos='NNS']"), // NNP and NNS unify to NNPS: refines again
            ("again", "[pos='N']"),    // N is above NNPS: already entailed
            ("verb", "[pos='V']"),     // no sort is both a noun and a verb: contradiction
        ];

        let typed = box_1(Some(&schema), &marks);
        let modality = |name: &str| typed.iter().find(|(n, _, _)| n == name).unwrap().1;

        // Optional marks that extend the essence are Contingent; one that adds nothing is Necessary.
        assert_eq!(modality("noun"), Modality::Contingent);
        assert_eq!(modality("proper"), Modality::Contingent);
        assert_eq!(modality("plural"), Modality::Contingent);
        assert_eq!(modality("again"), Modality::Necessary);
        assert_eq!(modality("verb"), Modality::Impossible);
        // The essence ends as the most specific sort the consistent marks reach.
        assert_eq!(typed[0].2, Some(mark("[pos='NNPS']")));
    }

    #[test]
    fn without_the_hierarchy_the_same_marks_all_clash() {
        // NLTK's unifier alone: N and NNP are different atoms.
        let flat = MeaningSchema::new().atoms("pos", ["N", "NNP", "NNS", "NNPS", "V"]);
        let marks = [("noun", "[pos='N']"), ("proper", "[pos='NNP']")];

        let blind = box_1(Some(&flat), &marks);

        assert_eq!(blind[0].1, Modality::Contingent);
        assert_eq!(blind[1].1, Modality::Impossible);
    }

    #[test]
    fn marks_at_different_levels_unify_through_nested_nodes_and_keep_sharing() {
        let schema = hierarchical();

        let unified = schema
            .unify_marks(
                &mark("[head=[pos='N'], pos=?x]"),
                &mark("[head=[pos='NNS'], proper=True]"),
            )
            .expect("consistent");

        assert_eq!(unified, mark("[head=[pos='NNS'], pos=?x, proper=True]"));
        assert!(schema
            .unify_marks(&mark("[head=[pos='NNP']]"), &mark("[head=[pos='NN']]"))
            .is_none());
    }

    #[test]
    fn agreement_between_sort_paths_meets_their_sorts() {
        let schema = MeaningSchema::new()
            .with_taxonomy(tags())
            .sort("left", "N")
            .sort("right", "N")
            .agree("left", "right");
        assert!(schema.issues().is_empty());

        // NNP and NNS agree (they meet at NNPS); NNP and NN do not.
        assert!(schema.check(&mark("[left='NNP', right='NNS']")).is_empty());
        assert_eq!(
            schema.check(&mark("[left='NNP', right='NN']")),
            [Inappropriate::Disagree {
                left: "left".into(),
                right: "right".into()
            }]
        );
        // the doing: where only one is specified the other takes it; both, their meeting
        let flowed = schema
            .propagate(&mark("[left='NNP', right='NNS']"))
            .expect("appropriate");
        assert_eq!(flowed, mark("[left='NNPS', right='NNPS']"));
    }

    #[test]
    fn the_valuation_is_checked_by_the_hierarchy_and_reflected_up_it() {
        use crate::tbl_def;
        let frame = tbl_def!(
            (pos: ["NN", "NNP", "VB", "NN", "purple"]),
            (n: i64 => [1, 2, 3, 4, 5]),
        )
        .expect("frame");
        let schema = MeaningSchema::new()
            .with_taxonomy(tags())
            .sort("pos", "word");

        let realized = schema.realized_in(&frame);

        // `purple` is no sort of the Taxonomy: the Valuation fails the Form there only.
        assert_eq!(
            schema.violations_of(&realized),
            [Inappropriate::OutsideMeaning {
                path: "pos".into(),
                value: "purple".into()
            }]
        );
        // Reflection: what the data supports at every level, up to the licensed sort.
        assert_eq!(
            schema.reflect(&realized, "pos"),
            Some(BTreeSet::from(
                ["NN", "NNP", "VB", "N", "V", "word"].map(String::from)
            ))
        );
        // Not a sort attribute: nothing to reflect.
        assert_eq!(
            MeaningSchema::new()
                .flag("proper")
                .reflect(&realized, "proper"),
            None
        );
    }

    #[test]
    fn a_form_with_a_hierarchy_survives_json() {
        let schema = hierarchical();

        let json = serde_json::to_string(&schema).expect("json");
        let back: MeaningSchema = serde_json::from_str(&json).expect("back");

        assert_eq!(back, schema);
        assert!(back.admits(&mark("[pos='NNPS']")));
        // A Form written before sorts existed has no taxonomy and loads as it was.
        let old = r#"{"attributes":{"pos":{"Atoms":["noun","verb"]}},"relations":[]}"#;
        let old: MeaningSchema = serde_json::from_str(old).expect("old form");
        assert!(old.taxonomy().is_none());
        assert!(old.admits(&mark("[pos='noun']")));
        // and a Form without sorts does not write the field
        assert!(!serde_json::to_string(&old).unwrap().contains("sorts"));
    }

    // ---- typing the dependency between two Features -----------------------------------

    #[test]
    fn a_dependency_is_typed_by_the_sorts_the_two_marks_say_of_the_column() {
        let form = hierarchical();
        let typing = |provider: Option<&str>, reader: Option<&str>| {
            form.type_edge(
                "pos",
                provider.map(mark).as_ref(),
                reader.map(mark).as_ref(),
            )
        };
        let well = EdgeTyping::WellTyped {
            column: "pos".into(),
        };

        // Provided at or below required: well typed, however far below.
        assert_eq!(typing(Some("[pos='NNP']"), Some("[pos='NNP']")), well);
        assert_eq!(typing(Some("[pos='NNPS']"), Some("[pos='N']")), well);
        assert_eq!(typing(Some("[pos='NN']"), Some("[pos='word']")), well);
        // Provided above required, or across: ill typed.
        assert_eq!(
            typing(Some("[pos='N']"), Some("[pos='NNP']")),
            EdgeTyping::IllTyped {
                column: "pos".into(),
                requires: "NNP".into(),
                provides: "N".into()
            }
        );
        assert!(matches!(
            typing(Some("[pos='VB']"), Some("[pos='N']")),
            EdgeTyping::IllTyped { .. }
        ));
        // Silent marks, an unlicensed column, a number: nothing to type.
        assert_eq!(typing(None, Some("[pos='N']")), EdgeTyping::Untyped);
        assert_eq!(typing(Some("[pos='N']"), None), EdgeTyping::Untyped);
        assert_eq!(
            form.type_edge(
                "elsewhere",
                Some(&mark("[pos='N']")),
                Some(&mark("[pos='N']"))
            ),
            EdgeTyping::Untyped
        );
        let counted = MeaningSchema::new().number("n");
        assert_eq!(
            counted.type_edge("n", Some(&mark("[n=1]")), Some(&mark("[n=2]"))),
            EdgeTyping::Untyped
        );
    }

    #[test]
    fn atoms_are_typed_by_equality() {
        let form = tagger();
        let typing = |provider: &str, reader: &str| {
            form.type_edge("pos", Some(&mark(provider)), Some(&mark(reader)))
        };

        assert!(matches!(
            typing("[pos='noun']", "[pos='noun']"),
            EdgeTyping::WellTyped { .. }
        ));
        assert!(matches!(
            typing("[pos='noun']", "[pos='verb']"),
            EdgeTyping::IllTyped { .. }
        ));
    }

    #[test]
    fn a_promise_is_kept_by_a_value_at_or_below_the_sort_promised() {
        let form = hierarchical();

        assert!(form.keeps_promise("pos", "N", "NNPS"));
        assert!(form.keeps_promise("pos", "N", "N"));
        assert!(!form.keeps_promise("pos", "N", "VB"));
        assert!(!form.keeps_promise("pos", "NNP", "N"));
        // A column the Form does not type promises nothing it could break.
        assert!(form.keeps_promise("elsewhere", "N", "VB"));
        assert_eq!(
            form.sort_said_of(Some(&mark("[pos='N']")), "pos"),
            Some("N".to_string())
        );
        assert_eq!(
            form.sort_said_of(Some(&mark("[proper=True]")), "proper"),
            None
        );
    }

    // ---- what a newer Form changes ------------------------------------------------------

    #[test]
    fn a_new_attribute_is_conservative_and_the_same_form_is_identical() {
        let older = hierarchical();
        let newer = hierarchical().number("length");

        let diff = newer.diff(&older).unwrap();

        assert_eq!(
            diff.changes,
            [SchemaChange {
                path: "length".into(),
                change: "added".into(),
                compatibility: Compatibility::Conservative
            }]
        );
        assert_eq!(diff.compatibility(), Compatibility::Conservative);
        assert_eq!(
            older.diff(&older).unwrap().compatibility(),
            Compatibility::Identical
        );
    }

    #[test]
    fn widening_atoms_or_the_licensed_sort_widens_and_narrowing_breaks() {
        let two = MeaningSchema::new().atoms("num", ["sg", "pl"]);
        let three = MeaningSchema::new().atoms("num", ["sg", "pl", "dual"]);
        assert_eq!(
            three.diff(&two).unwrap().compatibility(),
            Compatibility::Widening
        );
        assert_eq!(
            two.diff(&three).unwrap().compatibility(),
            Compatibility::Breaking
        );

        // `pos` licensed at N, then at word: wider. The other way: narrower.
        let nouns = MeaningSchema::new().with_taxonomy(tags()).sort("pos", "N");
        let words = MeaningSchema::new()
            .with_taxonomy(tags())
            .sort("pos", "word");
        let widened = words.diff(&nouns).unwrap();
        assert_eq!(widened.compatibility(), Compatibility::Widening);
        assert_eq!(widened.changes[0].change, "licenses `word`, was `N`");
        assert_eq!(
            nouns.diff(&words).unwrap().compatibility(),
            Compatibility::Breaking
        );
    }

    #[test]
    fn a_removed_attribute_or_an_added_agreement_breaks_and_a_dropped_agreement_widens() {
        let older = tagger();
        let without = MeaningSchema::new()
            .atoms("pos", ["noun", "verb", "adj", "det"])
            .flag("proper");
        let removed = without.diff(&older).unwrap();
        assert_eq!(removed.changes[0].path, "agr");
        assert_eq!(removed.compatibility(), Compatibility::Breaking);

        let plain = MeaningSchema::new()
            .with_taxonomy(tags())
            .sort("left", "N")
            .sort("right", "N");
        let agreeing = plain.clone().agree("left", "right");
        assert_eq!(
            agreeing.diff(&plain).unwrap().compatibility(),
            Compatibility::Breaking
        );
        assert_eq!(
            plain.diff(&agreeing).unwrap().compatibility(),
            Compatibility::Widening
        );
    }

    #[test]
    fn a_nested_change_is_reported_at_its_path_and_a_changed_hierarchy_counts() {
        let older = hierarchical();
        // head.pos licensed at N becomes licensed at NN: narrower, at `head.pos`.
        let narrowed = MeaningSchema::new()
            .with_taxonomy(tags())
            .sort("pos", "word")
            .node("head", MeaningSchema::new().sort("pos", "NN"))
            .flag("proper");
        let diff = narrowed.diff(&older).unwrap();
        assert_eq!(diff.changes.len(), 1);
        assert_eq!(diff.changes[0].path, "head.pos");
        assert_eq!(diff.compatibility(), Compatibility::Breaking);

        // The hierarchy itself widens: a clash becomes a unification.
        let wider_tags = Taxonomy::from_edges(tags().dag().edges().into_iter().chain([
            ("NNX".to_string(), "NN".to_string()),
            ("NNX".to_string(), "NNS".to_string()),
        ]))
        .unwrap();
        let newer = MeaningSchema::new()
            .with_taxonomy(wider_tags)
            .sort("pos", "word")
            .node("head", MeaningSchema::new().sort("pos", "N"))
            .flag("proper");
        let diff = newer.diff(&older).unwrap();
        assert!(diff.changes.is_empty());
        assert_eq!(diff.compatibility(), Compatibility::Widening);
        // Losing the hierarchy altogether breaks.
        let flat = MeaningSchema::new().flag("proper");
        assert_eq!(
            flat.diff(&older).unwrap().compatibility(),
            Compatibility::Breaking
        );
    }
}
