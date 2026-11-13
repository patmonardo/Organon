//! The Model Builder: the Form of a Model, written one judged edit at a time.
//!
//! This is not a table builder with a CRUD surface. Every verb proposes an edit to the Form and
//! is judged by what the Form already has: a malformed result is refused with its grounds and the
//! Form is left as it was; an accepted one comes back with its [`Compatibility`] (do marks and
//! annotations made under the older Form still mean what they meant?), read off the same
//! [`MeaningSchema::diff`] a stored revision is judged by. So a sort can be added freely, a sort or
//! attribute removed is *Breaking*, and an attribute cannot license a sort the hierarchy does not
//! have yet: the Form comes before anything that is said under it.
//!
//! The builder edits the Form only. The Features marked under it are admitted by the MetaFrame
//! ([`MetaFrame::with_schema`](crate::collections::dataset::meta_frame::MetaFrame::with_schema)); what a built Form would do to
//! the Features already there is
//! [`MetaFrame::propose_form`](crate::collections::dataset::meta_frame::MetaFrame::propose_form).

use std::collections::BTreeSet;
use std::fmt;

use crate::collections::dataset::language::taxonomy::{
    Compatibility, Taxonomy, TaxonomyDiff, TaxonomyError, BOT,
};
use crate::collections::dataset::model::appropriateness::{MeaningSchema, SchemaChange, SchemaIssue};

/// What an accepted edit did to the Form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormJudgment {
    /// The edit, as it was asked: `sort NN under N`, `drop attribute pos`, ...
    pub edit: String,
    /// The verdict on marks written under the Form before the edit.
    pub compatibility: Compatibility,
    /// What changed, by path.
    pub changes: Vec<SchemaChange>,
    /// What changed in the type hierarchy (subsumptions gained and lost, sorts added and removed),
    /// when the Form had one before and has one now.
    pub taxonomy: Option<TaxonomyDiff>,
    /// Edges the hierarchy needed to stay bounded complete and the builder added on the
    /// proposer's behalf (`(sort, more general sort)`); empty when it asked for nothing it
    /// did not get.
    pub repairs: Vec<(String, String)>,
}

/// Why an edit was refused. The Form is unchanged.
#[derive(Debug)]
pub enum FormRefusal {
    /// The hierarchy would not be a Taxonomy.
    Taxonomy(TaxonomyError),
    /// The edit would leave the Form malformed.
    Malformed {
        edit: String,
        issues: Vec<SchemaIssue>,
    },
    /// The edit names something the Form does not have.
    Unknown { edit: String, what: String },
    /// The edit would put something where it already is.
    Duplicate { edit: String, what: String },
}

impl fmt::Display for FormRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Taxonomy(error) => write!(f, "form: {error}"),
            Self::Malformed { edit, issues } => {
                write!(f, "form: `{edit}` would leave the Form malformed: {issues:?}")
            }
            Self::Unknown { edit, what } => write!(f, "form: `{edit}`: no {what}"),
            Self::Duplicate { edit, what } => write!(f, "form: `{edit}`: {what} is already there"),
        }
    }
}

impl std::error::Error for FormRefusal {}

impl From<TaxonomyError> for FormRefusal {
    fn from(error: TaxonomyError) -> Self {
        Self::Taxonomy(error)
    }
}

/// The Form of a Model under construction.
#[derive(Debug, Clone, Default)]
pub struct FormBuilder {
    form: MeaningSchema,
    /// The hierarchy as `(sort, more general sort)`; a sort with nothing above it is `(sort, bot)`.
    edges: Vec<(String, String)>,
    log: Vec<FormJudgment>,
}

impl FormBuilder {
    /// An empty Form: nothing licensed, no sorts.
    pub fn new() -> Self {
        Self::default()
    }

    /// Revise a Form that exists: edits are judged against it.
    pub fn revising(form: MeaningSchema) -> Self {
        let edges = form
            .taxonomy()
            .map(|taxonomy| taxonomy.dag().edges())
            .unwrap_or_default();
        Self {
            form,
            edges,
            log: Vec::new(),
        }
    }

    /// A Form that starts with this hierarchy and licenses nothing: another table over the same sorts.
    pub fn with_hierarchy(taxonomy: &Taxonomy) -> Self {
        Self {
            form: MeaningSchema::new().with_taxonomy(taxonomy.clone()),
            edges: taxonomy.dag().edges(),
            log: Vec::new(),
        }
    }

    /// The Form as it stands.
    pub fn form(&self) -> &MeaningSchema {
        &self.form
    }

    /// Every edit accepted so far, in order, with its verdict.
    pub fn judgments(&self) -> &[FormJudgment] {
        &self.log
    }

    /// The worst verdict among the accepted edits: what the whole revision does to marks made
    /// under the Form this builder started from.
    pub fn compatibility(&self) -> Compatibility {
        self.log
            .iter()
            .map(|judgment| judgment.compatibility)
            .max()
            .unwrap_or(Compatibility::Identical)
    }

    /// The Form, once it is well formed. Edits keep it so, so this cannot fail on edits alone;
    /// it fails if the builder was started from a Form that was not.
    pub fn build(&self) -> Result<MeaningSchema, FormRefusal> {
        let issues = self.form.issues();
        if issues.is_empty() {
            Ok(self.form.clone())
        } else {
            Err(FormRefusal::Malformed {
                edit: "build".to_string(),
                issues,
            })
        }
    }

    // --- the hierarchy -------------------------------------------------------------------

    /// A sort with nothing more general above it.
    pub fn root_sort(&mut self, sort: &str) -> Result<FormJudgment, FormRefusal> {
        self.sort_edge(format!("sort {sort}"), sort, BOT)
    }

    /// A sort below one the hierarchy has: `NN` under `N`. The general sort must already be
    /// there (a root, or declared before).
    pub fn sort_under(&mut self, sort: &str, general: &str) -> Result<FormJudgment, FormRefusal> {
        let edit = format!("sort {sort} under {general}");
        if !self.has_sort(general) {
            return Err(FormRefusal::Unknown {
                edit,
                what: format!("sort `{general}`"),
            });
        }
        self.sort_edge(edit, sort, general)
    }

    /// Remove a sort. What was directly below it is promoted to a root, which the verdict says
    /// is *Breaking*: those sorts no longer sit under what they sat under. An attribute that
    /// licenses the sort refuses the edit.
    pub fn drop_sort(&mut self, sort: &str) -> Result<FormJudgment, FormRefusal> {
        let edit = format!("drop sort {sort}");
        if !self.has_sort(sort) {
            return Err(FormRefusal::Unknown {
                edit,
                what: format!("sort `{sort}`"),
            });
        }
        let orphans: Vec<String> = self
            .edges
            .iter()
            .filter(|(_, above)| above == sort)
            .map(|(below, _)| below.clone())
            .collect();
        let mut edges: Vec<(String, String)> = self
            .edges
            .iter()
            .filter(|(below, above)| below != sort && above != sort)
            .cloned()
            .collect();
        for orphan in orphans {
            if !edges.iter().any(|(below, _)| *below == orphan) {
                edges.push((orphan, BOT.to_string()));
            }
        }
        self.retax(edit, edges)
    }

    /// Reclassify a branch: `sort` leaves its place under `from` and goes under `to`. Whatever was
    /// said of `sort` as a kind of `from` no longer follows, which the verdict says (*Breaking*, the
    /// Taxonomy's own diff). A move that would put a sort under one of its own descendants is refused.
    pub fn move_sort(&mut self, sort: &str, from: &str, to: &str) -> Result<FormJudgment, FormRefusal> {
        let edit = format!("move sort {sort} from {from} to {to}");
        let old = (sort.to_string(), from.to_string());
        if !self.edges.contains(&old) {
            return Err(FormRefusal::Unknown {
                edit,
                what: format!("`{sort}` under `{from}`"),
            });
        }
        if !self.has_sort(to) {
            return Err(FormRefusal::Unknown {
                edit,
                what: format!("sort `{to}`"),
            });
        }
        let mut edges: Vec<(String, String)> = self.edges.iter().filter(|edge| **edge != old).cloned().collect();
        let new = (sort.to_string(), to.to_string());
        if !edges.contains(&new) {
            edges.push(new);
        }
        self.retax(edit, edges)
    }

    fn sort_edge(
        &mut self,
        edit: String,
        sort: &str,
        general: &str,
    ) -> Result<FormJudgment, FormRefusal> {
        let edge = (sort.to_string(), general.to_string());
        if self.edges.contains(&edge) {
            return Err(FormRefusal::Duplicate {
                edit,
                what: format!("`{sort}` under `{general}`"),
            });
        }
        let mut edges = self.edges.clone();
        edges.push(edge);
        self.retax(edit, edges)
    }

    fn has_sort(&self, sort: &str) -> bool {
        self.edges
            .iter()
            .any(|(below, above)| below == sort || above == sort)
    }

    /// Replace the hierarchy by `edges`, made bounded complete, and judge the result.
    fn retax(
        &mut self,
        edit: String,
        edges: Vec<(String, String)>,
    ) -> Result<FormJudgment, FormRefusal> {
        let (taxonomy, added) = if edges.is_empty() {
            (None, Vec::new())
        } else {
            let (taxonomy, added) = Taxonomy::from_edges_repaired(edges.clone())?;
            (Some(taxonomy), added)
        };
        let mut candidate = self.form.clone();
        candidate = match taxonomy {
            Some(taxonomy) => candidate.with_taxonomy(taxonomy),
            None => MeaningSchema::from_parts(
                candidate.entries().clone(),
                candidate.relations().to_vec(),
                None,
            ),
        };
        let mut all_edges = edges;
        all_edges.extend(added.iter().cloned());
        self.accept(edit, candidate, Some(all_edges), added)
    }

    // --- the attributes and the doings ---------------------------------------------------

    /// License `attribute` holding a sort of the hierarchy, or any sort below it. The sort must
    /// already be declared.
    pub fn license_sort(&mut self, attribute: &str, sort: &str) -> Result<FormJudgment, FormRefusal> {
        let edit = format!("license {attribute} as sort {sort}");
        self.attribute(edit, attribute, |form| form.sort(attribute, sort))
    }

    /// License `attribute` with a closed set of atomic meanings.
    pub fn license_atoms<I, S>(&mut self, attribute: &str, atoms: I) -> Result<FormJudgment, FormRefusal>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let atoms: BTreeSet<String> = atoms.into_iter().map(Into::into).collect();
        let edit = format!(
            "license {attribute} as atoms {{{}}}",
            atoms.iter().cloned().collect::<Vec<_>>().join(", ")
        );
        self.attribute(edit, attribute, |form| form.atoms(attribute, atoms))
    }

    /// License `attribute` holding any integer.
    pub fn license_number(&mut self, attribute: &str) -> Result<FormJudgment, FormRefusal> {
        let edit = format!("license {attribute} as number");
        self.attribute(edit, attribute, |form| form.number(attribute))
    }

    /// License `attribute` holding any boolean.
    pub fn license_flag(&mut self, attribute: &str) -> Result<FormJudgment, FormRefusal> {
        let edit = format!("license {attribute} as flag");
        self.attribute(edit, attribute, |form| form.flag(attribute))
    }

    /// License `attribute` as a node with its own Form.
    pub fn license_node(&mut self, attribute: &str, beneath: MeaningSchema) -> Result<FormJudgment, FormRefusal> {
        let edit = format!("license {attribute} as node");
        self.attribute(edit, attribute, |form| form.node(attribute, beneath))
    }

    /// Stop licensing `attribute`: *Breaking*, and refused while a doing still relates it.
    pub fn drop_attribute(&mut self, attribute: &str) -> Result<FormJudgment, FormRefusal> {
        let edit = format!("drop attribute {attribute}");
        if !self.form.entries().contains_key(attribute) {
            return Err(FormRefusal::Unknown {
                edit,
                what: format!("attribute `{attribute}`"),
            });
        }
        let mut attributes = self.form.entries().clone();
        attributes.remove(attribute);
        let candidate = MeaningSchema::from_parts(
            attributes,
            self.form.relations().to_vec(),
            self.form.taxonomy().cloned(),
        );
        self.accept(edit, candidate, None, Vec::new())
    }

    /// The paths `left` and `right` must agree. Both must be licensed, and of the same kind.
    pub fn agree(&mut self, left: &str, right: &str) -> Result<FormJudgment, FormRefusal> {
        let edit = format!("agree {left} {right}");
        let candidate = self.form.clone().agree(left, right);
        self.accept(edit, candidate, None, Vec::new())
    }

    fn attribute(
        &mut self,
        edit: String,
        attribute: &str,
        license: impl FnOnce(MeaningSchema) -> MeaningSchema,
    ) -> Result<FormJudgment, FormRefusal> {
        if attribute.is_empty() {
            return Err(FormRefusal::Unknown {
                edit,
                what: "attribute name".to_string(),
            });
        }
        let candidate = license(self.form.clone());
        self.accept(edit, candidate, None, Vec::new())
    }

    /// Judge `candidate` against the Form as it stands; take it only if it is well formed.
    fn accept(
        &mut self,
        edit: String,
        candidate: MeaningSchema,
        edges: Option<Vec<(String, String)>>,
        repairs: Vec<(String, String)>,
    ) -> Result<FormJudgment, FormRefusal> {
        let issues = candidate.issues();
        if !issues.is_empty() {
            return Err(FormRefusal::Malformed { edit, issues });
        }
        let diff = candidate.diff(&self.form)?;
        // The diff compares what the two Forms share; making something where there was nothing is
        // an addition, not "nothing changed".
        let compatibility = match diff.compatibility() {
            Compatibility::Identical if candidate != self.form => Compatibility::Conservative,
            verdict => verdict,
        };
        let judgment = FormJudgment {
            edit,
            compatibility,
            changes: diff.changes,
            taxonomy: diff.taxonomy,
            repairs,
        };
        self.form = candidate;
        if let Some(edges) = edges {
            self.edges = edges;
        }
        self.log.push(judgment.clone());
        Ok(judgment)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pos() -> FormBuilder {
        let mut builder = FormBuilder::new();
        builder.root_sort("word").unwrap();
        builder.sort_under("N", "word").unwrap();
        builder.sort_under("NN", "N").unwrap();
        builder
    }

    #[test]
    fn a_sort_is_added_conservatively_and_an_attribute_licenses_it() {
        let mut builder = pos();
        let sort = builder.sort_under("VBZ", "word").unwrap();
        assert_eq!(sort.compatibility, Compatibility::Conservative);
        let licensed = builder.license_sort("pos", "N").unwrap();
        assert_eq!(licensed.compatibility, Compatibility::Conservative);
        assert!(builder.build().unwrap().taxonomy().unwrap().contains("NN"));
    }

    #[test]
    fn an_attribute_cannot_license_a_sort_the_hierarchy_has_not_declared() {
        let mut builder = pos();
        let refused = builder.license_sort("pos", "ADJ").unwrap_err();
        assert!(matches!(refused, FormRefusal::Malformed { .. }), "{refused}");
        assert!(builder.form().entries().is_empty(), "the Form is left as it was");
    }

    #[test]
    fn a_sort_must_hang_under_one_that_exists() {
        let mut builder = pos();
        let refused = builder.sort_under("JJ", "modifier").unwrap_err();
        assert!(matches!(refused, FormRefusal::Unknown { .. }), "{refused}");
        let twice = builder.sort_under("NN", "N").unwrap_err();
        assert!(matches!(twice, FormRefusal::Duplicate { .. }), "{twice}");
    }

    #[test]
    fn dropping_a_sort_is_breaking_and_refused_while_an_attribute_licenses_it() {
        let mut builder = pos();
        builder.license_sort("pos", "N").unwrap();
        let refused = builder.drop_sort("N").unwrap_err();
        assert!(matches!(refused, FormRefusal::Malformed { .. }), "{refused}");

        builder.drop_attribute("pos").unwrap();
        let dropped = builder.drop_sort("N").unwrap();
        assert_eq!(dropped.compatibility, Compatibility::Breaking);
        let form = builder.build().unwrap();
        assert!(!form.taxonomy().unwrap().contains("N"));
        assert!(form.taxonomy().unwrap().contains("NN"), "NN is promoted, not lost");
    }

    #[test]
    fn dropping_an_attribute_is_breaking_and_a_relation_keeps_it() {
        let mut builder = FormBuilder::new();
        builder.license_number("left").unwrap();
        builder.license_number("right").unwrap();
        builder.agree("left", "right").unwrap();
        let refused = builder.drop_attribute("left").unwrap_err();
        assert!(matches!(refused, FormRefusal::Malformed { .. }), "{refused}");
        assert!(builder.form().entries().contains_key("left"));
    }

    #[test]
    fn the_whole_revision_is_as_bad_as_its_worst_edit() {
        let mut builder = FormBuilder::revising(pos().build().unwrap());
        builder.sort_under("V", "word").unwrap();
        assert_eq!(builder.compatibility(), Compatibility::Conservative);
        builder.drop_sort("NN").unwrap();
        assert_eq!(builder.compatibility(), Compatibility::Breaking);
        assert_eq!(builder.judgments().len(), 2);
    }

    #[test]
    fn a_branch_moved_to_another_is_breaking_and_cannot_be_put_under_its_own_descendant() {
        let mut builder = FormBuilder::new();
        builder.root_sort("animal").unwrap();
        for (sort, under) in [("mammal", "animal"), ("fish", "animal"), ("dog", "mammal"), ("whale", "fish")] {
            builder.sort_under(sort, under).unwrap();
        }
        builder.license_sort("kind", "animal").unwrap();

        let moved = builder.move_sort("whale", "fish", "mammal").unwrap();
        assert_eq!(moved.compatibility, Compatibility::Breaking);
        let diff = moved.taxonomy.as_ref().unwrap();
        assert!(diff.lost_subsumptions.contains(&("fish".to_string(), "whale".to_string())));
        assert!(diff.gained_subsumptions.contains(&("mammal".to_string(), "whale".to_string())));
        let hierarchy = builder.form().taxonomy().unwrap();
        assert!(hierarchy.subsumes("mammal", "whale").unwrap());
        assert!(!hierarchy.subsumes("fish", "whale").unwrap());

        assert!(matches!(builder.move_sort("whale", "fish", "mammal"), Err(FormRefusal::Unknown { .. })));
        assert!(matches!(builder.move_sort("mammal", "animal", "dog"), Err(FormRefusal::Taxonomy(_))));
        assert!(matches!(builder.move_sort("dog", "mammal", "reptile"), Err(FormRefusal::Unknown { .. })));
        // the licensed root is not a branch: it cannot be dropped while an attribute licenses it
        assert!(matches!(builder.drop_sort("animal"), Err(FormRefusal::Malformed { .. })));
    }

    /// The author's example (2026-11-13). What this executes: subsumption and unification of two feature
    /// structures, the Form's admission of each (`admits`, `check`), and subsumption in the Taxonomy. Reading
    /// the marks as judgments, the Form as supplying the Artha, and the sorts as Concepts is our interpretation
    /// of this fixture; the test does not assert it (see the ADR, section "2026-11-13", provisional).
    #[test]
    fn a_barking_dog_and_a_small_barking_dog_are_two_judgments_under_one_form() {
        use crate::collections::dataset::feature::featstruct::{
            parse_featstruct, subsumes_featstruct, unify_featstruct,
        };
        use crate::collections::dataset::model::appropriateness::Inappropriate;

        let mut concepts = FormBuilder::new();
        concepts.root_sort("animal").unwrap();
        concepts.sort_under("dog", "animal").unwrap();
        concepts.root_sort("noise").unwrap();
        concepts.sort_under("bark", "noise").unwrap();
        concepts.license_sort("kind", "animal").unwrap();
        concepts.license_sort("sound", "noise").unwrap();
        let without_size = concepts.build().unwrap();
        concepts.license_atoms("size", ["small", "large"]).unwrap();
        let with_size = concepts.build().unwrap();

        let barking = parse_featstruct("[kind='dog', sound='bark']").unwrap();
        let small = parse_featstruct("[kind='dog', sound='bark', size='small']").unwrap();

        // the first mark subsumes the second, and unifying them gives the more specific one
        assert!(subsumes_featstruct(&barking, &small));
        assert!(!subsumes_featstruct(&small, &barking));
        assert_eq!(unify_featstruct(&barking, &small, None), Some(small.clone()));

        // admission: with `size` licensed both marks are admitted; without it only the first
        assert!(with_size.admits(&barking) && with_size.admits(&small));
        assert!(without_size.admits(&barking));
        assert_eq!(
            without_size.check(&small),
            vec![Inappropriate::Unlicensed { path: "size".to_string() }]
        );

        // subsumption in the Taxonomy
        let hierarchy = with_size.taxonomy().unwrap();
        assert!(hierarchy.subsumes("animal", "dog").unwrap());
        assert!(!hierarchy.subsumes("noise", "dog").unwrap());
    }
}
