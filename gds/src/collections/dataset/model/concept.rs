//! Concept defines Model Form. A [`MeaningSchema`] declares the paths a
//! Faculty licenses and the [`Meaning`] each may hold. The Form also names
//! the relations that connect paths and the Taxonomy that orders sorts.
//!
//! [`MeaningSchema::issues`] checks these declarations without a Feature.
//! [`MeaningSchema::diff`] compares two Forms before a revision is adopted.

use super::judgment::Relation;
use super::{Model, ModelSpec, SeedForce};
use crate::collections::dataset::core::frame::Concept;
use crate::collections::dataset::core::taxonomy::{
    Compatibility, Taxonomy, TaxonomyDiff, TaxonomyError,
};
use crate::collections::dataset::feature::FeatStruct;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

impl Concept for Model {
    type Driver = super::ModelFrames;
    type Content<'a> = ModelContent<'a>;

    fn conceive(&self) -> Self::Content<'_> {
        ModelContent {
            spec: &self.spec,
            form: self.schema.as_ref(),
            mark: self.essence.as_ref(),
            seed_force: self.seed_force,
        }
    }
}

/// A declared Form and the mark held under it may each be absent.
#[derive(Clone, Copy)]
pub struct ModelContent<'a> {
    pub spec: &'a ModelSpec,
    pub form: Option<&'a MeaningSchema>,
    pub mark: Option<&'a FeatStruct>,
    pub seed_force: SeedForce,
}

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

    pub(super) fn meaning_at(&self, path: &str) -> Option<&Meaning> {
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
}

/// Whether `value` is `sort` or a sort below it in `sorts`. With no Taxonomy no sort is known.
pub(super) fn holds_sort(sorts: Option<&Taxonomy>, sort: &str, value: &str) -> bool {
    sorts.is_some_and(|taxonomy| taxonomy.subsumes(sort, value).unwrap_or(false))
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

#[cfg(test)]
pub(super) mod fixtures {
    use super::*;
    use crate::collections::dataset::feature::{parse_featstruct, FeatStruct};

    /// What a tagger faculty can disclose: a part of speech and its agreement.
    pub fn tagger() -> MeaningSchema {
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

    pub fn mark(text: &str) -> FeatStruct {
        parse_featstruct(text).expect("featstruct")
    }

    /// A schema with a doing: the subject's agreement and the verb's must agree.
    pub fn agreeing() -> MeaningSchema {
        let agr = || MeaningSchema::new().atoms("num", ["sg", "pl"]);
        MeaningSchema::new()
            .atoms("pos", ["noun", "verb"])
            .node("subj", MeaningSchema::new().node("agr", agr()))
            .node("agr", agr())
            .agree("subj.agr", "agr")
    }

    /// A slice of the Penn tagset; NNPS is both proper and plural.
    pub fn tags() -> Taxonomy {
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

    /// A tagger whose `pos` is any word sort, and whose `head.pos` is only a noun sort.
    pub fn hierarchical() -> MeaningSchema {
        MeaningSchema::new()
            .with_taxonomy(tags())
            .sort("pos", "word")
            .node("head", MeaningSchema::new().sort("pos", "N"))
            .flag("proper")
    }
}

#[cfg(test)]
mod tests {
    use super::fixtures::*;
    use super::*;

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
