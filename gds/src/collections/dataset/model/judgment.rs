//! What does this mark determine under the Model’s Form?
//!
//! The Form checks the supplied paths and their relations. The resulting
//! [`TypedFormation`] retains the original mark and what follows from it.
//! A licensed path may still be open.

use super::concept::{holds_sort, Meaning, MeaningSchema, SchemaIssue};
use super::{seed::one_test, Model};
use crate::collections::dataset::core::frame::{Concept, Grounded, Judgment};
use crate::collections::dataset::core::taxonomy::Taxonomy;
use crate::collections::dataset::feature::{
    FeatReentranceId, FeatStruct, FeatValue, Feature, JudgmentInput,
};
use crate::collections::dataset::meta_frame::MetaFrameError;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;

impl<'s, 'p: 's> Judgment<'s, 'p> for Model {
    type Subject = &'s FeatStruct;
    type Predicate = &'p MeaningSchema;
    type Standing = TypedFormation<'s>;
    type Error = FormationError;

    fn judge(
        subject: Self::Subject,
        predicate: Self::Predicate,
    ) -> Result<Self::Standing, Self::Error> {
        predicate.discriminate(subject)
    }
}

impl<'a> Grounded<'a> for TypedFormation<'_> {
    type Scope = &'a MeaningSchema;
    type Ground = &'a FeatStruct;

    fn scope(&'a self) -> Self::Scope {
        self.form
    }

    fn ground(&'a self) -> Self::Ground {
        self.mark
    }
}

mod existence;
pub use existence::{InfiniteJudgment, JudgmentOfExistence};

/// Judgment of Existence for a sort Model. Hold the subject fixed and ask
/// whether its supplied value bears this mark. The same mark and extension
/// supply the executable row Feature.
#[derive(Debug)]
pub struct SortJudgment<'a> {
    pub(super) form: &'a MeaningSchema,
    mark: &'a FeatStruct,
    attribute: String,
    sort: String,
    sphere: &'a str,
    taxonomy: &'a Taxonomy,
    cases: BTreeSet<String>,
}

impl Model {
    /// Read a single licensed sort mark without executing a Plan.
    pub fn sort_judgment(&self) -> Result<SortJudgment<'_>, MetaFrameError> {
        let content = self.conceive();
        if content.spec.id.0.is_empty() {
            return Err(MetaFrameError::MissingModel);
        }
        let invalid = |reason: &str| MetaFrameError::InvalidPredicate {
            model: content.spec.id.0.clone(),
            reason: reason.into(),
        };
        let mark = content.mark.ok_or_else(|| invalid("missing essence"))?;
        let (attribute, sort) = one_test(mark)
            .ok_or_else(|| invalid("expected one attribute test such as [kind='cat']"))?;
        let form = content.form.ok_or_else(|| invalid("missing Form"))?;
        let sphere = match form.entries().get(&attribute) {
            Some(Meaning::Sort(limit)) if form.admits(mark) => limit,
            _ => return Err(invalid(&format!("the Form does not license {attribute} = {sort}"))),
        };
        let taxonomy = form
            .taxonomy()
            .filter(|t| t.contains(&sort))
            .ok_or_else(|| invalid(&format!("no hierarchy for sort `{sort}`")))?;
        Ok(SortJudgment {
            form,
            mark,
            attribute,
            sphere,
            taxonomy,
            cases: taxonomy.cases(&sort),
            sort,
        })
    }
}

impl SortJudgment<'_> {
    pub fn mark(&self) -> &FeatStruct {
        self.mark
    }

    /// An unlicensed value cannot witness a negative judgment.
    pub fn test(&self, value: &str) -> Result<bool, FormationError> {
        let observed = FeatStruct::dict([(self.attribute.clone(), FeatValue::text(value))].into());
        let errors = self.form.check(&observed);
        if !errors.is_empty() {
            return Err(FormationError::Mark(errors));
        }
        Ok(self.cases.contains(value))
    }

    /// Keep the predicate fixed and vary the subject over the rows of a stage.
    pub fn as_feature(&self, name: &str) -> JudgmentInput {
        let feature = Feature::membership(name, &self.attribute, &self.cases);
        JudgmentInput::optional(feature, self.mark.clone()).of_each_row()
    }
}

/// A doing: a relation among paths of a mark, in dotted form (`subj.agr`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Relation {
    /// The two paths must carry compatible meaning when both are specified.
    Agree { left: String, right: String },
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

/// A Feature's mark read under the Model's Form, before any rows are seen.
/// The authored mark remains intact even when agreement supplies a value
/// or narrows two different sorts to a common subsort.
#[derive(Debug)]
pub struct TypedFormation<'a> {
    form: &'a MeaningSchema,
    mark: &'a FeatStruct,
    determined: FeatStruct,
}

/// The Form licenses a meaning even when the mark leaves the value open.
#[derive(Debug, PartialEq, Eq)]
pub struct PathMeaning<'a> {
    pub licensed: &'a Meaning,
    pub stated: Option<&'a FeatValue>,
    pub determined: Option<&'a FeatValue>,
    /// All warranted sorts from the determined value up to the licensed sort.
    /// Empty for an open value or a path without a sort.
    pub sorts: BTreeSet<String>,
}

impl TypedFormation<'_> {
    pub fn mark(&self) -> &FeatStruct {
        self.mark
    }

    pub fn determined(&self) -> &FeatStruct {
        &self.determined
    }

    /// Inspect a dotted path. Only an unlicensed path returns `None`.
    pub fn at(&self, path: &str) -> Option<PathMeaning<'_>> {
        let licensed = self.form.meaning_at(path)?;
        let stated = lookup(self.mark, path, &defs_of(self.mark));
        let determined = determined_at(&self.determined, path);
        let mut sorts = BTreeSet::new();
        if let (Meaning::Sort(limit), Some(FeatValue::Text(value))) = (licensed, determined) {
            self.form.include_sorts(limit, value, &mut sorts);
        }
        Some(PathMeaning {
            licensed,
            stated,
            determined,
            sorts,
        })
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum FormationError {
    #[error("unknown Feature `{0}`")]
    UnknownFeature(String),
    #[error("the Model has no Form")]
    MissingForm,
    #[error("judgment requires a common Model Form")]
    DifferentForms,
    #[error("Feature `{0}` has no mark")]
    MissingMark(String),
    #[error("invalid Model Form: {0:?}")]
    Form(Vec<SchemaIssue>),
    #[error("inappropriate mark: {0:?}")]
    Mark(Vec<Inappropriate>),
}

/// The meanings a dataset actually realizes for a schema's attributes: the
/// Valuation, the right-hand side, the Arthas. The schema says which meanings are
/// possible; this says which occur. The map records only atom and sort
/// attributes for which evidence was supplied.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RealizedMeanings {
    realized: BTreeMap<String, BTreeSet<String>>,
}

impl RealizedMeanings {
    /// The distinct meanings realized for `attribute`, if evidence was supplied.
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

impl EdgeTyping {
    /// The same judgment is visible in Model preview and on a live dependency.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Untyped => "untyped",
            Self::WellTyped { .. } => "well-typed",
            Self::IllTyped { .. } => "ill-typed",
        }
    }
}

impl MeaningSchema {
    /// Every way `mark` fails to be appropriate; empty when it is appropriate.
    pub fn check(&self, mark: &FeatStruct) -> Vec<Inappropriate> {
        let mut found = Vec::new();
        match mark {
            FeatStruct::Dict(dict) => {
                for (attribute, value) in dict {
                    self.check_attribute(attribute, value, "", self.taxonomy(), &mut found);
                }
            }
            FeatStruct::List(_) => found.push(Inappropriate::ExpectedNode {
                path: String::new(),
            }),
        }
        for relation in self.relations() {
            relation.check(self, mark, &mut found);
        }
        found
    }

    pub fn admits(&self, mark: &FeatStruct) -> bool {
        self.check(mark).is_empty()
    }

    /// Discriminate a partial mark under the Form. A malformed Form and
    /// an inappropriate mark have different grounds for refusal.
    pub fn discriminate<'a>(
        &'a self,
        mark: &'a FeatStruct,
    ) -> Result<TypedFormation<'a>, FormationError> {
        self.validate()?;
        self.determine(mark)
    }

    pub(super) fn validate(&self) -> Result<(), FormationError> {
        let issues = self.issues();
        if issues.is_empty() {
            Ok(())
        } else {
            Err(FormationError::Form(issues))
        }
    }

    /// The caller has already checked the Form.
    pub(super) fn determine<'a>(&'a self, mark: &'a FeatStruct) -> Result<TypedFormation<'a>, FormationError> {
        let determined = self.propagate(mark).map_err(FormationError::Mark)?;
        Ok(TypedFormation {
            form: self,
            mark,
            determined,
        })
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
        let Some(meaning) = self.entries().get(attribute) else {
            found.push(Inappropriate::Unlicensed { path });
            return;
        };
        check_value(meaning, value, path, sorts, found);
    }

    /// Read the distinct text meanings supplied for the Form's atom and sort attributes.
    /// `None` means no evidence was supplied; an empty set means evidence was read
    /// and contained no values.
    pub fn realized_from(
        &self,
        mut observed: impl FnMut(&str) -> Option<BTreeSet<String>>,
    ) -> RealizedMeanings {
        let mut realized = BTreeMap::new();
        for (attribute, meaning) in self.entries() {
            if matches!(meaning, Meaning::Atoms(_) | Meaning::Sort(_)) {
                if let Some(values) = observed(attribute) {
                    realized.insert(attribute.clone(), values);
                }
            }
        }
        RealizedMeanings { realized }
    }

    /// Every realized meaning the schema does not license: the Valuation failing
    /// the Form.
    pub fn violations_of(&self, realized: &RealizedMeanings) -> Vec<Inappropriate> {
        let mut found = Vec::new();
        for (attribute, values) in &realized.realized {
            match self.entries().get(attribute) {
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
                        .filter(|value| !holds_sort(self.taxonomy(), sort, value))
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
        let fits = match self.entries().get(column) {
            Some(Meaning::Sort(_)) => match self.taxonomy() {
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
        match self.entries().get(column) {
            Some(Meaning::Sort(_)) | Some(Meaning::Atoms(_)) => Self::said(mark, column),
            _ => None,
        }
    }

    /// Whether `value` is at or below `promised` for `column`: a sort below a sort, an
    /// atom equal to an atom. Used to hold the data to a provider's promise.
    pub fn keeps_promise(&self, column: &str, promised: &str, value: &str) -> bool {
        match self.entries().get(column) {
            Some(Meaning::Sort(_)) => holds_sort(self.taxonomy(), promised, value),
            Some(Meaning::Atoms(_)) => promised == value,
            _ => true,
        }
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
        if schema
            .merge_at(left, &normalized(a, &defs, 0), &normalized(b, &defs, 0))
            .is_none()
        {
            found.push(Inappropriate::Disagree {
                left: left.clone(),
                right: right.clone(),
            });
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

/// Read a value after normalization has expanded the mark's reentrances.
pub(super) fn determined_at<'a>(mark: &'a FeatStruct, path: &str) -> Option<&'a FeatValue> {
    lookup(mark, path, &Defs::new()).filter(|v| specified(v))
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

pub(super) fn normalized_struct(mark: &FeatStruct) -> FeatStruct {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataset::feature::{subsumes_featstruct, Feature};
    use crate::collections::dataset::model::concept::fixtures::{
        agreeing, hierarchical, mark, tagger,
    };
    use crate::collections::dataset::model::ModelSpec;
    use crate::collections::dataset::plan::{prepare_model, JudgmentInput, Modality};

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
        let feature = |name: &str| Feature::empty().named(name);
        let spec = ModelSpec::features("experiment.pos");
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
                schema.admits(marked.featstruct.as_ref().expect("mark")),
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
        let schema = tagger();

        let realized = schema.realized_from(|attribute| {
            (attribute == "pos").then(|| {
                ["noun", "verb", "purple"]
                    .map(String::from)
                    .into_iter()
                    .collect()
            })
        });

        // Only atom or sort attributes with evidence are read.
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

        let feature = |name: &str| Feature::empty().named(name);
        let spec = ModelSpec::features("experiment.pos");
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
    fn discrimination_keeps_the_mark_and_all_licensed_readings_of_a_sort() {
        let form = hierarchical().agree("pos", "head.pos");
        let proposed = mark("[pos='NNP', head=[pos='NNS']]");
        let typed = form.discriminate(&proposed).unwrap();
        assert_eq!(typed.mark(), &proposed);
        assert_eq!(typed.determined(), &mark("[pos='NNPS', head=[pos='NNPS']]"));
        let head = typed.at("head.pos").unwrap();
        assert_eq!(head.licensed, &Meaning::Sort("N".into()));
        assert_eq!(head.stated, Some(&FeatValue::text("NNS")));
        assert_eq!(head.determined, Some(&FeatValue::text("NNPS")));
        assert_eq!(
            head.sorts,
            BTreeSet::from(["N", "NNP", "NNS", "NNPS"].map(String::from))
        );
        assert!(typed.at("pos").unwrap().sorts.contains("word"));
        assert_eq!(typed.at("proper").unwrap().determined, None);
        assert!(typed.at("head.proper").is_none());
    }

    #[test]
    fn discrimination_distinguishes_a_bad_form_from_a_bad_mark() {
        let bad_form = hierarchical().agree("pos", "missing");
        assert!(matches!(
            bad_form.discriminate(&mark("[]")),
            Err(FormationError::Form(issues)) if issues == bad_form.issues()
        ));
        let form = hierarchical();
        let bad_mark = mark("[head=[pos='VB']]");
        assert!(matches!(
            form.discriminate(&bad_mark),
            Err(FormationError::Mark(grounds)) if grounds == form.check(&bad_mark)
        ));
    }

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
}
