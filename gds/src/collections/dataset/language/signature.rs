//! `Signature`: a [`Taxonomy`] with appropriateness, the typed half of a feature logic.
//!
//! A Taxonomy says which sorts there are and how they are ordered. A Signature says
//! which *features* each sort can carry and what sort of value each feature may hold:
//! Carpenter's appropriateness conditions, written in ALE as
//! `type sub [subtypes] intro [feature:restriction, ...]` (see `doc/ALE-MAPPING.md`).
//! The declarations are a table, `(type, feature, restriction)`; everything else is
//! derived from it with the closure table.
//!
//! - **Inheritance.** A feature appropriate for a sort is appropriate for every sort
//!   below it, with the value restrictions inherited and unified: `approp(F, T)` is
//!   the unifier of the restrictions every sort at or above `T` declares for `F`. A
//!   subsort can only narrow a value. If a sort's inherited restrictions have no
//!   unifier, that is [`SignatureError::IncompatibleRestrictions`].
//! - **Unique introduction.** Each feature is introduced at one most general sort: the
//!   sorts that declare it must have a top one, or its appropriateness would be a
//!   choice. [`SignatureError::MultiplyIntroduced`] names the rival introducers; the
//!   repair is a sort above them that introduces the feature with the restriction `bot`.
//! - **Acyclic appropriateness.** Draw an edge from each sort to the sorts above it and
//!   to the sorts its features are restricted to. A cycle means a sort that needs a
//!   value of itself or a more specific sort: `person intro [father:male]` with `male`
//!   below `person`, where every person would need an endless line of fathers.
//!   [`SignatureError::CyclicAppropriateness`]. Lists are fine: only a non-empty list
//!   has a tail, so the cycle is cut at `ne_list`, a sort below `list`.
//!
//! The first two checks and the derivation of `approp` are joins over the closure table,
//! with the fold of several restrictions into one done as rounds of joins against the
//! Taxonomy's unify table; they are tested against a plain loop. The result is data:
//! [`Signature::intro_frame`] and [`Signature::approp_frame`] are DataFrames, and
//! [`Signature::fingerprint`] pins the Taxonomy and the declarations together.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use sha2::{Digest, Sha256};

use crate::collections::dataframe::pl::{DataFrame, NamedFrom, PolarsError, Series};
use crate::collections::dataframe::{
    col, GDSDataFrame, JoinType, PolarsSortMultipleOptions, UniqueKeepStrategy,
};
use crate::collections::dataset::core::dag::{Dag, DagError, DagFrameError, DAG_NODE_COLUMN};
use crate::collections::dataset::core::dag_frame::{
    closure, reflexive_closure, DAG_ANCESTOR_COLUMN,
};
use crate::collections::dataset::language::description::Description;
use crate::collections::dataset::language::structure::{StructureError, Workspace};
use crate::collections::dataset::language::taxonomy::{
    Compatibility, Taxonomy, TaxonomyDiff, TaxonomyError, BOT, UNIFY_A_COLUMN, UNIFY_B_COLUMN,
    UNIFY_UNIFIER_COLUMN,
};

/// The sort of an [`intro`](Signature::intro_frame) row: the sort that declares the feature.
pub const INTRO_TYPE_COLUMN: &str = "type";
/// The feature of an intro or approp row.
pub const FEATURE_COLUMN: &str = "feature";
/// The value restriction an intro row declares.
pub const INTRO_RESTRICTION_COLUMN: &str = "restriction";
/// The value restriction an approp row derives.
pub const APPROP_VALUE_COLUMN: &str = "value";

const NODE: &str = DAG_NODE_COLUMN;
const ANCESTOR: &str = DAG_ANCESTOR_COLUMN;
const R: &str = "r";
const R1: &str = "r1";
const R2: &str = "r2";
const COVERED_BY: &str = "covered_by";

/// A declaration that cannot be in a Signature.
#[derive(Debug)]
pub enum SignatureError {
    Taxonomy(TaxonomyError),
    Frame(DagFrameError),
    /// A declaration names a sort the Taxonomy does not have.
    UnknownSort {
        sort: String,
    },
    /// One sort declares one feature with two restrictions.
    ConflictingIntro {
        sort: String,
        feature: String,
        restrictions: Vec<String>,
    },
    /// A feature is introduced at several sorts, none of them above the rest.
    MultiplyIntroduced {
        feature: String,
        introducers: Vec<String>,
    },
    /// `bot` is every sort; a constraint on it would be a constraint on everything.
    ConstraintOnBot,
    /// A type constraint with a disjunction in it. A constraint must be vague, not
    /// ambiguous: state the sort that covers the alternatives.
    DisjunctiveConstraint {
        sort: String,
    },
    /// A type constraint names a sort or feature the Signature does not have.
    Constraint {
        sort: String,
        error: StructureError,
    },
    /// No structure of `sort` can satisfy its constraints (with those it inherits).
    UnsatisfiableConstraint {
        sort: String,
        reason: String,
    },
    /// Making a structure of `sort` makes structures that make structures, without end.
    ConstraintsDiverge {
        sort: String,
    },
    /// The restrictions a sort inherits for a feature have no unifier.
    IncompatibleRestrictions {
        sort: String,
        feature: String,
        restrictions: Vec<String>,
    },
    /// A sort requires a value of itself or of a more specific sort; the path
    /// leads from the sort back to itself.
    CyclicAppropriateness {
        path: Vec<String>,
    },
}

impl fmt::Display for SignatureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Taxonomy(e) => write!(f, "signature: {e}"),
            Self::Frame(e) => write!(f, "signature: {e}"),
            Self::UnknownSort { sort } => write!(f, "signature: no sort `{sort}` in the taxonomy"),
            Self::ConflictingIntro {
                sort,
                feature,
                restrictions,
            } => write!(
                f,
                "signature: `{sort}` declares `{feature}` with several restrictions {restrictions:?}"
            ),
            Self::MultiplyIntroduced {
                feature,
                introducers,
            } => write!(
                f,
                "signature: feature `{feature}` is introduced at {introducers:?}, with no sort above \
                 them all; introduce it once, above them"
            ),
            Self::IncompatibleRestrictions {
                sort,
                feature,
                restrictions,
            } => write!(
                f,
                "signature: the restrictions on `{feature}` at `{sort}` are incompatible: {restrictions:?}"
            ),
            Self::CyclicAppropriateness { path } => {
                write!(f, "signature: appropriateness is cyclic: {path:?}")
            }
            Self::ConstraintOnBot => write!(f, "signature: `bot` may not have a type constraint"),
            Self::DisjunctiveConstraint { sort } => write!(
                f,
                "signature: the constraint on `{sort}` has a disjunction; a constraint must be \
                 vague, so name a sort that covers the alternatives"
            ),
            Self::Constraint { sort, error } => {
                write!(f, "signature: the constraint on `{sort}`: {error}")
            }
            Self::UnsatisfiableConstraint { sort, reason } => write!(
                f,
                "signature: no structure of sort `{sort}` can satisfy its constraints: {reason}"
            ),
            Self::ConstraintsDiverge { sort } => write!(
                f,
                "signature: the constraints on `{sort}` and the sorts it needs do not terminate"
            ),
        }
    }
}

impl std::error::Error for SignatureError {}

impl From<TaxonomyError> for SignatureError {
    fn from(e: TaxonomyError) -> Self {
        Self::Taxonomy(e)
    }
}

impl From<DagFrameError> for SignatureError {
    fn from(e: DagFrameError) -> Self {
        Self::Frame(e)
    }
}

impl From<PolarsError> for SignatureError {
    fn from(e: PolarsError) -> Self {
        Self::Frame(DagFrameError::Frame(e))
    }
}

/// What changed between two Signatures, stated over the sorts they share; see
/// [`Signature::diff`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SignatureDiff {
    /// What changed in the type hierarchy.
    pub taxonomy: TaxonomyDiff,
    /// `(sort, feature)` appropriate now for a sort that existed, and not before.
    pub features_gained: BTreeSet<(String, String)>,
    /// Appropriate before, and no longer.
    pub features_lost: BTreeSet<(String, String)>,
    /// A value restriction moved to a more general sort: `(sort, feature, was, now)`.
    pub restrictions_widened: Vec<(String, String, String, String)>,
    /// A value restriction narrowed, or moved to an unrelated sort.
    pub restrictions_changed: Vec<(String, String, String, String)>,
    pub constraints_added: BTreeSet<String>,
    pub constraints_removed: BTreeSet<String>,
    pub constraints_changed: BTreeSet<String>,
}

impl SignatureDiff {
    /// The verdict on marks written under the older Signature: does a mark that was appropriate
    /// still mean the same? A new feature on an old sort widens (a partial mark need not
    /// mention it); a narrowed restriction or an added constraint breaks (what a mark said may
    /// no longer be allowed); a removed constraint widens.
    pub fn compatibility(&self) -> Compatibility {
        let taxonomy = self.taxonomy.compatibility();
        if taxonomy == Compatibility::Breaking
            || !self.features_lost.is_empty()
            || !self.restrictions_changed.is_empty()
            || !self.constraints_added.is_empty()
            || !self.constraints_changed.is_empty()
        {
            Compatibility::Breaking
        } else if taxonomy == Compatibility::Widening
            || !self.features_gained.is_empty()
            || !self.restrictions_widened.is_empty()
            || !self.constraints_removed.is_empty()
        {
            Compatibility::Widening
        } else {
            taxonomy
        }
    }
}

/// How strictly a feature must be introduced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Introduction {
    /// ALE's rule: each feature is introduced at one most general sort, or the
    /// Signature is refused. Type inference can then say which sort a feature belongs to.
    Unique,
    /// A feature may be appropriate for sorts none of which is above the others (a
    /// feature name reused in unrelated records, as a nested form does). Nothing is
    /// refused; such a feature has no introducer, so it cannot be used to infer a sort and
    /// must be added to a node whose sort already carries it.
    Contextual,
}

/// A Taxonomy and the appropriateness conditions on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signature {
    taxonomy: Taxonomy,
    /// What each sort declares: `(sort, feature) -> restriction`.
    intro: BTreeMap<(String, String), String>,
    /// What each sort inherits, unified: `(sort, feature) -> value sort`.
    approp: BTreeMap<(String, String), String>,
    /// The sort each feature is introduced at.
    introducer: BTreeMap<String, String>,
    /// Type constraints: a description every structure of the sort must satisfy.
    constraints: BTreeMap<String, Description>,
    /// For each sort, the constrained sorts at or above it (empty ones left out).
    constrained_above: BTreeMap<String, Vec<String>>,
}

impl Signature {
    /// A Signature from a Taxonomy and `(sort, feature, restriction)` declarations,
    /// each feature introduced at one most general sort ([`Introduction::Unique`]).
    pub fn new(
        taxonomy: Taxonomy,
        declarations: impl IntoIterator<Item = (String, String, String)>,
    ) -> Result<Self, SignatureError> {
        Self::with_introduction(taxonomy, declarations, Introduction::Unique)
    }

    /// As [`Signature::new`], under the given [`Introduction`] rule.
    pub fn with_introduction(
        taxonomy: Taxonomy,
        declarations: impl IntoIterator<Item = (String, String, String)>,
        introduction: Introduction,
    ) -> Result<Self, SignatureError> {
        let mut intro: BTreeMap<(String, String), String> = BTreeMap::new();
        for (sort, feature, restriction) in declarations {
            for named in [&sort, &restriction] {
                if !taxonomy.contains(named) {
                    return Err(SignatureError::UnknownSort {
                        sort: named.clone(),
                    });
                }
            }
            match intro.get(&(sort.clone(), feature.clone())) {
                Some(existing) if *existing != restriction => {
                    let mut restrictions = vec![existing.clone(), restriction];
                    restrictions.sort();
                    return Err(SignatureError::ConflictingIntro {
                        sort,
                        feature,
                        restrictions,
                    });
                }
                _ => {
                    intro.insert((sort, feature), restriction);
                }
            }
        }

        check_acyclic(&taxonomy, &intro)?;

        let edges = taxonomy.to_frame()?;
        let strict = closure(&edges)?;
        let below = reflexive_closure(&edges, &strict)?;
        let declared = intro_frame_of(&intro)?;

        let introducer = introducers(&declared, &strict, introduction)?;
        let approp = derive_approp(&taxonomy, &declared, &below)?;
        Ok(Self {
            taxonomy,
            intro,
            approp,
            introducer,
            constraints: BTreeMap::new(),
            constrained_above: BTreeMap::new(),
        })
    }

    /// The Signature with type constraints: ALE's `Type cons Description`. Every structure
    /// of the sort, and of any sort below it, must satisfy the description; it is enforced
    /// whenever a node comes to have the sort, however it got there. Constraints say what
    /// appropriateness cannot: sharing (`[subj]==[obj]`), conditions across features, and
    /// sorts of values that depend on the sort of the whole.
    ///
    /// Each is checked as it is declared: it must have no disjunction, name only sorts and
    /// features the Signature has, and be satisfiable, together with the constraints its
    /// sort inherits, by a structure that exists: one the constraints do not keep
    /// extending without end ([`SignatureError::ConstraintsDiverge`]; ALE would hang).
    /// This replaces any constraints the Signature had.
    pub fn with_constraints(
        mut self,
        constraints: impl IntoIterator<Item = (String, Description)>,
    ) -> Result<Self, SignatureError> {
        let mut declared: BTreeMap<String, Description> = BTreeMap::new();
        for (sort, description) in constraints {
            if sort == BOT {
                return Err(SignatureError::ConstraintOnBot);
            }
            if !self.taxonomy.contains(&sort) {
                return Err(SignatureError::UnknownSort { sort });
            }
            if description.has_disjunction() {
                return Err(SignatureError::DisjunctiveConstraint { sort });
            }
            // Two constraints on one sort are both required.
            let merged = match declared.remove(&sort) {
                Some(existing) => Description::and([existing, description]),
                None => description,
            };
            declared.insert(sort, merged);
        }

        let mut constrained_above = BTreeMap::new();
        for sort in self.taxonomy.sorts() {
            let mut at_or_above = self.taxonomy.ancestors(sort)?;
            at_or_above.insert(sort.clone());
            let due: Vec<String> = at_or_above
                .into_iter()
                .filter(|above| declared.contains_key(above))
                .collect();
            if !due.is_empty() {
                constrained_above.insert(sort.clone(), due);
            }
        }
        self.constraints = declared;
        self.constrained_above = constrained_above;

        // Make a structure of every constrained sort: this is where an unknown name, a
        // clash, or a constraint that never ends shows.
        let sorts: Vec<String> = self.constrained_above.keys().cloned().collect();
        for sort in sorts {
            match Workspace::new(&self).node(&sort) {
                Ok(_) => {}
                Err(StructureError::Diverges { .. }) => {
                    return Err(SignatureError::ConstraintsDiverge { sort })
                }
                Err(error) if error.is_clash() => {
                    return Err(SignatureError::UnsatisfiableConstraint {
                        sort,
                        reason: error.to_string(),
                    })
                }
                Err(error) => return Err(SignatureError::Constraint { sort, error }),
            }
        }
        Ok(self)
    }

    /// What `newer` changes about this Signature, over the sorts they share: the hierarchy
    /// ([`TaxonomyDiff`]), the features appropriate for each sort and their value
    /// restrictions, and the type constraints. A sort that is only in one of them is the
    /// hierarchy's business, not the features'. The verdict is
    /// [`SignatureDiff::compatibility`].
    pub fn diff(&self, newer: &Signature) -> Result<SignatureDiff, SignatureError> {
        let taxonomy = self.taxonomy.diff(&newer.taxonomy)?;
        let shared = |sort: &String| self.taxonomy.contains(sort) && newer.taxonomy.contains(sort);
        let mut diff = SignatureDiff {
            taxonomy,
            ..SignatureDiff::default()
        };
        for ((sort, feature), was) in self.approp.iter().filter(|((sort, _), _)| shared(sort)) {
            match newer.approp.get(&(sort.clone(), feature.clone())) {
                None => {
                    diff.features_lost.insert((sort.clone(), feature.clone()));
                }
                Some(now) if now != was => {
                    let entry = (sort.clone(), feature.clone(), was.clone(), now.clone());
                    // Widened: the old value sort is at or below the new one.
                    if newer.taxonomy.subsumes(now, was).unwrap_or(false) {
                        diff.restrictions_widened.push(entry);
                    } else {
                        diff.restrictions_changed.push(entry);
                    }
                }
                Some(_) => {}
            }
        }
        for (sort, feature) in newer.approp.keys().filter(|(sort, _)| shared(sort)) {
            if !self.approp.contains_key(&(sort.clone(), feature.clone())) {
                diff.features_gained.insert((sort.clone(), feature.clone()));
            }
        }
        for (sort, constraint) in self.constraints.iter().filter(|(sort, _)| shared(sort)) {
            match newer.constraints.get(sort) {
                None => {
                    diff.constraints_removed.insert(sort.clone());
                }
                Some(now) if now != constraint => {
                    diff.constraints_changed.insert(sort.clone());
                }
                Some(_) => {}
            }
        }
        for sort in newer.constraints.keys().filter(|sort| shared(sort)) {
            if !self.constraints.contains_key(sort) {
                diff.constraints_added.insert(sort.clone());
            }
        }
        Ok(diff)
    }

    /// The `(sort, feature, restriction)` declarations, as they were given.
    pub fn declarations(&self) -> Vec<(String, String, String)> {
        self.intro
            .iter()
            .map(|((sort, feature), restriction)| {
                (sort.clone(), feature.clone(), restriction.clone())
            })
            .collect()
    }

    /// The type constraints as `(sort, description text)`, to store and read back.
    pub fn constraint_texts(&self) -> Vec<(String, String)> {
        self.constraints
            .iter()
            .map(|(sort, description)| (sort.clone(), description.to_string()))
            .collect()
    }

    /// The type constraint a sort itself declares, if any.
    pub fn constraint(&self, sort: &str) -> Option<&Description> {
        self.constraints.get(sort)
    }

    /// The sorts at or above `sort` that have constraints: all of which a structure of
    /// `sort` must satisfy.
    pub fn constrained_at_or_above(&self, sort: &str) -> &[String] {
        self.constrained_above
            .get(sort)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    /// A Signature from a Taxonomy and an `(type, feature, restriction)` table, as
    /// [`Signature::intro_frame`] writes it.
    pub fn from_frame(taxonomy: Taxonomy, intro: &GDSDataFrame) -> Result<Self, SignatureError> {
        let column = |name: &str| intro.get_column(name);
        let (types, features, restrictions) = (
            column(INTRO_TYPE_COLUMN)?,
            column(FEATURE_COLUMN)?,
            column(INTRO_RESTRICTION_COLUMN)?,
        );
        let mut declarations = Vec::new();
        for ((sort, feature), restriction) in types
            .str()?
            .iter()
            .zip(features.str()?.iter())
            .zip(restrictions.str()?.iter())
        {
            if let (Some(sort), Some(feature), Some(restriction)) = (sort, feature, restriction) {
                declarations.push((
                    sort.to_string(),
                    feature.to_string(),
                    restriction.to_string(),
                ));
            }
        }
        Self::new(taxonomy, declarations)
    }

    pub fn taxonomy(&self) -> &Taxonomy {
        &self.taxonomy
    }

    /// The restriction `sort` itself declares for `feature`, if it does.
    pub fn declared(&self, sort: &str, feature: &str) -> Option<&str> {
        self.intro
            .get(&(sort.to_string(), feature.to_string()))
            .map(String::as_str)
    }

    /// The sort `feature` is introduced at: the most general sort it is appropriate for.
    pub fn introducer(&self, feature: &str) -> Option<&str> {
        self.introducer.get(feature).map(String::as_str)
    }

    /// The value sort of `feature` at `sort`, inherited and unified: ALE's `approp`.
    /// `None` when `feature` is not appropriate for `sort`.
    pub fn approp(&self, sort: &str, feature: &str) -> Option<&str> {
        self.approp
            .get(&(sort.to_string(), feature.to_string()))
            .map(String::as_str)
    }

    /// The features appropriate for `sort`, in order, with their value sorts.
    pub fn features(&self, sort: &str) -> Vec<(&str, &str)> {
        self.approp
            .iter()
            .filter(|((s, _), _)| s == sort)
            .map(|((_, feature), value)| (feature.as_str(), value.as_str()))
            .collect()
    }

    /// Whether a value of sort `value` may be the `feature` of a structure of sort
    /// `sort`: the feature is appropriate for `sort` and `value` is at or below the
    /// value sort `approp` gives. A sort that is not in the Taxonomy is an error.
    pub fn admits(&self, sort: &str, feature: &str, value: &str) -> Result<bool, SignatureError> {
        for named in [sort, value] {
            if !self.taxonomy.contains(named) {
                return Err(SignatureError::UnknownSort {
                    sort: named.to_string(),
                });
            }
        }
        match self.approp(sort, feature) {
            Some(restriction) => Ok(self.taxonomy.subsumes(restriction, value)?),
            None => Ok(false),
        }
    }

    /// The declarations as a table: `(type, feature, restriction)`.
    pub fn intro_frame(&self) -> Result<GDSDataFrame, SignatureError> {
        intro_frame_of(&self.intro)
    }

    /// What is derived, as a table: `(type, feature, value)` for every sort and every
    /// feature appropriate for it, inherited ones included.
    pub fn approp_frame(&self) -> Result<GDSDataFrame, SignatureError> {
        triples_frame(
            &self.approp,
            [INTRO_TYPE_COLUMN, FEATURE_COLUMN, APPROP_VALUE_COLUMN],
        )
    }

    /// The content hash of the Taxonomy and the declarations together: equal exactly
    /// when both are. A Model pins this.
    pub fn fingerprint(&self) -> Result<String, SignatureError> {
        let mut hasher = Sha256::new();
        hasher.update(self.taxonomy.fingerprint()?.as_bytes());
        hasher.update(b"\n");
        hasher.update(self.intro_frame()?.fingerprint().as_bytes());
        // Constraints are part of what a Model pins; none leaves the hash as it was.
        for (sort, description) in &self.constraints {
            hasher.update(format!("\ncons {sort}: {description}").as_bytes());
        }
        Ok(hasher
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect())
    }
}

fn triples_frame(
    triples: &BTreeMap<(String, String), String>,
    names: [&str; 3],
) -> Result<GDSDataFrame, SignatureError> {
    let first: Vec<&str> = triples.keys().map(|(a, _)| a.as_str()).collect();
    let second: Vec<&str> = triples.keys().map(|(_, b)| b.as_str()).collect();
    let third: Vec<&str> = triples.values().map(String::as_str).collect();
    let frame = DataFrame::new(
        triples.len(),
        vec![
            Series::new(names[0].into(), first).into(),
            Series::new(names[1].into(), second).into(),
            Series::new(names[2].into(), third).into(),
        ],
    )?;
    Ok(GDSDataFrame::new(frame))
}

fn intro_frame_of(
    intro: &BTreeMap<(String, String), String>,
) -> Result<GDSDataFrame, SignatureError> {
    triples_frame(
        intro,
        [INTRO_TYPE_COLUMN, FEATURE_COLUMN, INTRO_RESTRICTION_COLUMN],
    )
}

/// Reject a hierarchy in which a sort requires a value of itself or a more specific
/// sort. The graph has an edge from each sort to the sorts directly above it and to
/// the sorts its declared features are restricted to; it must be acyclic.
fn check_acyclic(
    taxonomy: &Taxonomy,
    intro: &BTreeMap<(String, String), String>,
) -> Result<(), SignatureError> {
    let mut edges = taxonomy.dag().edges();
    edges.extend(
        intro
            .iter()
            .map(|((sort, _), restriction)| (sort.clone(), restriction.clone())),
    );
    match Dag::from_edges(edges) {
        Ok(_) => Ok(()),
        Err(DagError::Cycle(path)) => Err(SignatureError::CyclicAppropriateness { path }),
        Err(DagError::SelfLoop(sort)) => Err(SignatureError::CyclicAppropriateness {
            path: vec![sort.clone(), sort],
        }),
    }
}

/// The sort each feature is introduced at, or [`SignatureError::MultiplyIntroduced`].
///
/// A sort `t` is *covered* for a feature `f` when some other sort strictly above `t`
/// also declares `f`. The introducers of `f` are the declarers that are not covered,
/// and there must be exactly one.
fn introducers(
    declared: &GDSDataFrame,
    strict: &GDSDataFrame,
    introduction: Introduction,
) -> Result<BTreeMap<String, String>, SignatureError> {
    let declares = declared.select_columns(&[INTRO_TYPE_COLUMN, FEATURE_COLUMN])?;
    let above_declares = declares.rename_columns(&[(INTRO_TYPE_COLUMN, COVERED_BY)])?;
    let covered = declares
        .join(
            &strict
                .select_columns(&[NODE, ANCESTOR])?
                .rename_columns(&[(NODE, INTRO_TYPE_COLUMN), (ANCESTOR, COVERED_BY)])?,
            &[INTRO_TYPE_COLUMN],
            &[INTRO_TYPE_COLUMN],
            crate::collections::dataframe::pl::JoinArgs::new(JoinType::Inner),
            None,
        )?
        .join_on(
            &above_declares,
            &[COVERED_BY, FEATURE_COLUMN],
            JoinType::Inner,
            None,
        )?
        .select_columns(&[INTRO_TYPE_COLUMN, FEATURE_COLUMN])?
        .unique(None, UniqueKeepStrategy::Any)?;
    let maximal = declares.join_on(
        &covered,
        &[INTRO_TYPE_COLUMN, FEATURE_COLUMN],
        JoinType::Anti,
        None,
    )?;

    let mut by_feature: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let (types, features) = (
        maximal.get_column(INTRO_TYPE_COLUMN)?,
        maximal.get_column(FEATURE_COLUMN)?,
    );
    for (sort, feature) in types.str()?.iter().zip(features.str()?.iter()) {
        if let (Some(sort), Some(feature)) = (sort, feature) {
            by_feature
                .entry(feature.to_string())
                .or_default()
                .push(sort.to_string());
        }
    }
    let mut introducer = BTreeMap::new();
    for (feature, mut sorts) in by_feature {
        sorts.sort();
        if sorts.len() > 1 {
            match introduction {
                Introduction::Unique => {
                    return Err(SignatureError::MultiplyIntroduced {
                        feature,
                        introducers: sorts,
                    })
                }
                // No single sort to infer from: the feature has no introducer.
                Introduction::Contextual => continue,
            }
        }
        introducer.insert(feature, sorts.remove(0));
    }
    Ok(introducer)
}

/// `approp(F, T)` for every sort `T` and feature `F` appropriate for it.
///
/// Every sort at or below a declarer inherits the declaration, so joining the
/// declarations to the reflexive closure gives, for each `(T, F)`, the restrictions
/// to unify. They are folded in rounds: each round takes, per `(T, F)`, the two
/// smallest distinct restrictions, replaces them by their unifier from the Taxonomy's
/// unify table, and finishes the groups with one restriction left. A round that finds
/// a pair with no unifier is the error.
fn derive_approp(
    taxonomy: &Taxonomy,
    declared: &GDSDataFrame,
    below: &GDSDataFrame,
) -> Result<BTreeMap<(String, String), String>, SignatureError> {
    let unify = taxonomy
        .unify_table()?
        .rename_columns(&[(UNIFY_UNIFIER_COLUMN, R)])?;
    let key = [NODE, FEATURE_COLUMN];
    let key_and_value = [NODE, FEATURE_COLUMN, R];

    // (node, feature, r): `node` is at or below the sort that declared `feature: r`.
    let mut rows = declared
        .rename_columns(&[(INTRO_TYPE_COLUMN, ANCESTOR), (INTRO_RESTRICTION_COLUMN, R)])?
        .join_on(below, &[ANCESTOR], JoinType::Inner, None)?
        .select_columns(&key_and_value)?
        .unique(None, UniqueKeepStrategy::Any)?;

    let mut approp = BTreeMap::new();
    while !rows.is_empty() {
        // The smallest restriction of each group, and the smallest of the others.
        let first = rows.group_by(&key, &[col(R).min().alias(R1)])?;
        let rest = rows.join_on(
            &first.rename_columns(&[(R1, R)])?,
            &key_and_value,
            JoinType::Anti,
            None,
        )?;
        let second = rest.group_by(&key, &[col(R).min().alias(R2)])?;

        // Groups with one restriction left are done.
        let settled = first.join_on(&second.select_columns(&key)?, &key, JoinType::Anti, None)?;
        collect_triples(&settled, R1, &mut approp)?;
        if second.is_empty() {
            break;
        }

        // The others: unify the two smallest, via the unify table (r1 < r2 here).
        let pairs = first.join_on(&second, &key, JoinType::Inner, None)?;
        let merged = pairs
            .join(
                &unify,
                &[R1, R2],
                &[UNIFY_A_COLUMN, UNIFY_B_COLUMN],
                crate::collections::dataframe::pl::JoinArgs::new(JoinType::Inner),
                None,
            )?
            .select_columns(&key_and_value)?;
        if merged.height() < pairs.height() {
            let stuck = pairs
                .join_on(&merged.select_columns(&key)?, &key, JoinType::Anti, None)?
                .sort(&key, PolarsSortMultipleOptions::default())?;
            let sort = first_string(&stuck, NODE)?;
            let feature = first_string(&stuck, FEATURE_COLUMN)?;
            return Err(SignatureError::IncompatibleRestrictions {
                restrictions: declared_restrictions(taxonomy, declared, &sort, &feature)?,
                sort,
                feature,
            });
        }

        let unsettled_rest = rest.join_on(
            &second.rename_columns(&[(R2, R)])?,
            &key_and_value,
            JoinType::Anti,
            None,
        )?;
        rows = unsettled_rest
            .vstack(&merged)?
            .unique(None, UniqueKeepStrategy::Any)?;
    }
    Ok(approp)
}

/// Every restriction `sort` inherits for `feature`, sorted, for an error message.
fn declared_restrictions(
    taxonomy: &Taxonomy,
    declared: &GDSDataFrame,
    sort: &str,
    feature: &str,
) -> Result<Vec<String>, SignatureError> {
    let mut at_or_above: BTreeSet<String> = taxonomy.ancestors(sort)?;
    at_or_above.insert(sort.to_string());
    let (types, features, restrictions) = (
        declared.get_column(INTRO_TYPE_COLUMN)?,
        declared.get_column(FEATURE_COLUMN)?,
        declared.get_column(INTRO_RESTRICTION_COLUMN)?,
    );
    let mut found: Vec<String> = types
        .str()?
        .iter()
        .zip(features.str()?.iter())
        .zip(restrictions.str()?.iter())
        .filter_map(|((t, f), r)| match (t, f, r) {
            (Some(t), Some(f), Some(r)) if f == feature && at_or_above.contains(t) => {
                Some(r.to_string())
            }
            _ => None,
        })
        .collect();
    found.sort();
    found.dedup();
    Ok(found)
}

fn collect_triples(
    frame: &GDSDataFrame,
    value: &str,
    into: &mut BTreeMap<(String, String), String>,
) -> Result<(), SignatureError> {
    let (sorts, features, values) = (
        frame.get_column(NODE)?,
        frame.get_column(FEATURE_COLUMN)?,
        frame.get_column(value)?,
    );
    for ((sort, feature), value) in sorts
        .str()?
        .iter()
        .zip(features.str()?.iter())
        .zip(values.str()?.iter())
    {
        if let (Some(sort), Some(feature), Some(value)) = (sort, feature, value) {
            into.insert((sort.to_string(), feature.to_string()), value.to_string());
        }
    }
    Ok(())
}

fn first_string(frame: &GDSDataFrame, column: &str) -> Result<String, SignatureError> {
    Ok(frame
        .get_column(column)?
        .str()?
        .get(0)
        .unwrap_or_default()
        .to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(text: &str) -> String {
        text.to_string()
    }

    fn taxonomy(pairs: &[(&str, &str)]) -> Taxonomy {
        Taxonomy::from_edges(pairs.iter().map(|(a, b)| (s(a), s(b)))).expect("taxonomy")
    }

    fn declarations(rows: &[(&str, &str, &str)]) -> Vec<(String, String, String)> {
        rows.iter().map(|(a, b, c)| (s(a), s(b), s(c))).collect()
    }

    /// The guide's lists: `bot sub [list, atom]. list sub [e_list, ne_list].
    /// ne_list intro [hd:bot, tl:list]. atom sub [a, b].`
    fn lists() -> Signature {
        Signature::new(
            taxonomy(&[
                ("list", "bot"),
                ("atom", "bot"),
                ("e_list", "list"),
                ("ne_list", "list"),
                ("a", "atom"),
                ("b", "atom"),
            ]),
            declarations(&[("ne_list", "hd", "bot"), ("ne_list", "tl", "list")]),
        )
        .expect("the guide's list signature")
    }

    #[test]
    fn appropriateness_says_which_features_a_sort_carries_and_their_value_sorts() {
        let lists = lists();

        assert_eq!(lists.features("ne_list"), [("hd", "bot"), ("tl", "list")]);
        // An empty list, a list in general, and atoms have no features at all.
        assert!(lists.features("e_list").is_empty());
        assert!(lists.features("list").is_empty());
        assert!(lists.features("a").is_empty());
        assert_eq!(lists.approp("ne_list", "tl"), Some("list"));
        assert_eq!(lists.approp("e_list", "tl"), None);
        assert_eq!(lists.introducer("hd"), Some("ne_list"));
    }

    #[test]
    fn a_value_is_admitted_when_its_sort_is_at_or_below_the_restriction() {
        let lists = lists();

        // the tail of a non-empty list must be a list: e_list is one, `a` is not
        assert!(lists.admits("ne_list", "tl", "e_list").unwrap());
        assert!(lists.admits("ne_list", "tl", "ne_list").unwrap());
        assert!(!lists.admits("ne_list", "tl", "a").unwrap());
        // the head may be anything (bot)
        assert!(lists.admits("ne_list", "hd", "a").unwrap());
        // a feature that is not appropriate admits nothing
        assert!(!lists.admits("e_list", "hd", "a").unwrap());
        assert!(matches!(
            lists.admits("ne_list", "hd", "nope"),
            Err(SignatureError::UnknownSort { .. })
        ));
    }

    #[test]
    fn appropriateness_is_inherited_by_subsorts() {
        // functional sub [forward, backward] intro [arg:synsem, res:synsem]
        let signature = Signature::new(
            taxonomy(&[
                ("functional", "bot"),
                ("synsem", "bot"),
                ("forward", "functional"),
                ("backward", "functional"),
            ]),
            declarations(&[
                ("functional", "arg", "synsem"),
                ("functional", "res", "synsem"),
            ]),
        )
        .expect("signature");

        for sort in ["functional", "forward", "backward"] {
            assert_eq!(signature.approp(sort, "arg"), Some("synsem"), "{sort}");
            assert_eq!(signature.approp(sort, "res"), Some("synsem"), "{sort}");
        }
        assert_eq!(signature.declared("forward", "arg"), None);
        assert_eq!(signature.introducer("arg"), Some("functional"));
    }

    #[test]
    fn a_subsort_may_only_narrow_an_inherited_restriction() {
        // e introduces f:bot; b narrows it to w, c to y. (The guide's repaired example.)
        let signature = Signature::new(
            taxonomy(&[
                ("a", "bot"),
                ("d", "a"),
                ("e", "a"),
                ("b", "e"),
                ("c", "e"),
                ("w", "bot"),
                ("x", "bot"),
                ("y", "bot"),
                ("z", "bot"),
            ]),
            declarations(&[
                ("e", "f", "bot"),
                ("b", "f", "w"),
                ("b", "g", "x"),
                ("c", "f", "y"),
                ("c", "h", "z"),
            ]),
        )
        .expect("signature");

        assert_eq!(signature.approp("e", "f"), Some("bot"));
        assert_eq!(signature.approp("b", "f"), Some("w"));
        assert_eq!(signature.approp("c", "f"), Some("y"));
        assert_eq!(signature.approp("d", "f"), None);
        assert_eq!(signature.introducer("f"), Some("e"));
        assert_eq!(signature.introducer("g"), Some("b"));
    }

    #[test]
    fn inherited_restrictions_unify_and_a_clash_is_an_error() {
        // p restricts f to m; its subsort q restricts it to n; m and n unify to mn.
        let tax = taxonomy(&[
            ("p", "bot"),
            ("q", "p"),
            ("m", "bot"),
            ("n", "bot"),
            ("mn", "m"),
            ("mn", "n"),
            ("k", "m"),
        ]);
        let signature = Signature::new(
            tax.clone(),
            declarations(&[("p", "f", "m"), ("q", "f", "n")]),
        )
        .expect("m and n unify");
        assert_eq!(signature.approp("p", "f"), Some("m"));
        assert_eq!(signature.approp("q", "f"), Some("mn"));

        // k (below m only) and n have no common subsort: incompatible.
        let error = Signature::new(tax, declarations(&[("p", "f", "k"), ("q", "f", "n")]))
            .expect_err("k and n clash");
        match error {
            SignatureError::IncompatibleRestrictions {
                sort,
                feature,
                restrictions,
            } => {
                assert_eq!((sort.as_str(), feature.as_str()), ("q", "f"));
                assert_eq!(restrictions, [s("k"), s("n")]);
            }
            other => panic!("expected IncompatibleRestrictions, got {other}"),
        }
    }

    #[test]
    fn several_inherited_restrictions_fold_to_one_unifier() {
        // Three restrictions at three levels: bot, then u, then v; v is below u.
        let tax = taxonomy(&[
            ("t1", "bot"),
            ("t2", "t1"),
            ("t3", "t2"),
            ("u", "bot"),
            ("v", "u"),
        ]);
        let signature = Signature::new(
            tax,
            declarations(&[("t1", "f", "bot"), ("t2", "f", "u"), ("t3", "f", "v")]),
        )
        .expect("signature");

        assert_eq!(signature.approp("t1", "f"), Some("bot"));
        assert_eq!(signature.approp("t2", "f"), Some("u"));
        assert_eq!(signature.approp("t3", "f"), Some("v"));
    }

    #[test]
    fn a_feature_introduced_at_unrelated_sorts_is_refused() {
        // The guide's invalid fragment: f is appropriate for b and for c, neither above the other.
        let error = Signature::new(
            taxonomy(&[
                ("a", "bot"),
                ("b", "a"),
                ("c", "a"),
                ("d", "a"),
                ("w", "bot"),
                ("x", "bot"),
                ("y", "bot"),
                ("z", "bot"),
            ]),
            declarations(&[
                ("b", "f", "w"),
                ("b", "g", "x"),
                ("c", "f", "y"),
                ("c", "h", "z"),
            ]),
        )
        .expect_err("f is multiply introduced");

        assert!(matches!(
            error,
            SignatureError::MultiplyIntroduced { feature, introducers }
                if feature == "f" && introducers == [s("b"), s("c")]
        ));
    }

    #[test]
    fn a_sort_that_needs_a_value_of_itself_or_a_subsort_is_refused() {
        // The guide's person: father:male, mother:female, with male and female below person.
        let error = Signature::new(
            taxonomy(&[("person", "bot"), ("male", "person"), ("female", "person")]),
            declarations(&[("person", "father", "male"), ("person", "mother", "female")]),
        )
        .expect_err("every person needs a father who is a person");

        match error {
            SignatureError::CyclicAppropriateness { path } => {
                assert_eq!(path.first(), path.last());
                assert!(path.contains(&s("person")) && path.contains(&s("male")));
            }
            other => panic!("expected CyclicAppropriateness, got {other}"),
        }

        // A sort that requires itself is the shortest cycle.
        assert!(matches!(
            Signature::new(
                taxonomy(&[("n", "bot")]),
                declarations(&[("n", "next", "n")])
            ),
            Err(SignatureError::CyclicAppropriateness { .. })
        ));
    }

    #[test]
    fn declarations_must_name_sorts_the_taxonomy_has_and_not_contradict_themselves() {
        let tax = taxonomy(&[("t", "bot"), ("u", "bot")]);

        assert!(matches!(
            Signature::new(tax.clone(), declarations(&[("t", "f", "nope")])),
            Err(SignatureError::UnknownSort { sort }) if sort == "nope"
        ));
        assert!(matches!(
            Signature::new(
                tax.clone(),
                declarations(&[("t", "f", "t"), ("t", "f", "u")])
            ),
            Err(SignatureError::ConflictingIntro { .. })
        ));
        // The same declaration twice is just the declaration.
        assert!(Signature::new(tax, declarations(&[("t", "f", "u"), ("t", "f", "u")])).is_ok());
    }

    #[test]
    fn a_signature_is_two_dataframes_and_a_fingerprint() {
        let lists = lists();

        let intro = lists.intro_frame().unwrap();
        assert_eq!(intro.shape(), (2, 3));
        assert_eq!(
            Signature::from_frame(lists.taxonomy().clone(), &intro).unwrap(),
            lists
        );
        // approp holds what is inherited too: two rows for ne_list only here.
        assert_eq!(lists.approp_frame().unwrap().shape(), (2, 3));

        let fingerprint = lists.fingerprint().unwrap();
        assert_eq!(fingerprint, lists.fingerprint().unwrap());
        let wider = Signature::new(
            lists.taxonomy().clone(),
            declarations(&[
                ("ne_list", "hd", "bot"),
                ("ne_list", "tl", "list"),
                ("ne_list", "len", "bot"),
            ]),
        )
        .unwrap();
        assert_ne!(wider.fingerprint().unwrap(), fingerprint);
    }

    // ---- the joins against a plain loop ------------------------------------------

    /// `approp` by the definition: unify, per feature, the restrictions of every
    /// declarer at or above the sort, with the Taxonomy's own `unify`.
    fn approp_by_loop(
        tax: &Taxonomy,
        intro: &BTreeMap<(String, String), String>,
    ) -> Option<BTreeMap<(String, String), String>> {
        let mut out = BTreeMap::new();
        for sort in tax.sorts() {
            let mut at_or_above = tax.ancestors(sort).unwrap();
            at_or_above.insert(sort.clone());
            let mut by_feature: BTreeMap<&String, Vec<&String>> = BTreeMap::new();
            for ((declarer, feature), restriction) in intro {
                if at_or_above.contains(declarer) {
                    by_feature.entry(feature).or_default().push(restriction);
                }
            }
            for (feature, restrictions) in by_feature {
                let mut value = restrictions[0].clone();
                for other in &restrictions[1..] {
                    value = tax.unify(&value, other).unwrap()?;
                }
                out.insert((sort.clone(), feature.clone()), value);
            }
        }
        Some(out)
    }

    /// The features with more than one maximal declarer, by the definition.
    fn multiply_introduced_by_loop(
        tax: &Taxonomy,
        intro: &BTreeMap<(String, String), String>,
    ) -> BTreeSet<String> {
        let mut declarers: BTreeMap<&String, BTreeSet<&String>> = BTreeMap::new();
        for (declarer, feature) in intro.keys() {
            declarers.entry(feature).or_default().insert(declarer);
        }
        declarers
            .into_iter()
            .filter(|(_, sorts)| {
                sorts
                    .iter()
                    .filter(|t| {
                        !sorts
                            .iter()
                            .any(|other| tax.ancestors(t).unwrap().contains(*other))
                    })
                    .count()
                    > 1
            })
            .map(|(feature, _)| feature.clone())
            .collect()
    }

    fn lcg(seed: &mut u64) -> usize {
        *seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (*seed >> 33) as usize
    }

    #[test]
    fn the_joins_agree_with_the_loops_on_random_signatures() {
        let (mut accepted, mut incompatible, mut multiple) = (0, 0, 0);
        for seed in 0..80_u64 {
            let mut state = seed + 1;
            // A random bounded-complete taxonomy of 12 sorts (skip the ones that are not).
            let mut edges = Vec::new();
            for i in 1..12 {
                for _ in 0..=lcg(&mut state) % 2 {
                    edges.push((format!("s{i:02}"), format!("s{:02}", lcg(&mut state) % i)));
                }
            }
            let Ok(tax) = Taxonomy::from_edges(edges) else {
                continue;
            };
            let sorts: Vec<String> = tax.sorts().cloned().collect();
            // Random declarations, restricted to the sorts at or below s00 (acyclic
            // appropriateness is its own check; here we only want the joins).
            let mut intro = BTreeMap::new();
            for _ in 0..(2 + lcg(&mut state) % 5) {
                let declarer = sorts[lcg(&mut state) % sorts.len()].clone();
                let feature = format!("f{}", lcg(&mut state) % 3);
                let restriction = sorts[lcg(&mut state) % sorts.len()].clone();
                intro.insert((declarer, feature), restriction);
            }
            let triples: Vec<(String, String, String)> = intro
                .iter()
                .map(|((d, f), r)| (d.clone(), f.clone(), r.clone()))
                .collect();

            match Signature::new(tax.clone(), triples) {
                Ok(signature) => {
                    assert_eq!(
                        Some(signature.approp.clone()),
                        approp_by_loop(&tax, &intro),
                        "seed {seed}"
                    );
                    assert!(
                        multiply_introduced_by_loop(&tax, &intro).is_empty(),
                        "seed {seed}"
                    );
                    accepted += 1;
                }
                Err(SignatureError::IncompatibleRestrictions { .. }) => {
                    assert!(approp_by_loop(&tax, &intro).is_none(), "seed {seed}");
                    incompatible += 1;
                }
                Err(SignatureError::MultiplyIntroduced { feature, .. }) => {
                    assert!(
                        multiply_introduced_by_loop(&tax, &intro).contains(&feature),
                        "seed {seed}"
                    );
                    multiple += 1;
                }
                Err(SignatureError::CyclicAppropriateness { .. }) => {}
                Err(other) => panic!("seed {seed}: {other}"),
            }
        }
        // Only worth something if each outcome was seen.
        assert!(
            accepted > 0 && incompatible > 0 && multiple > 0,
            "accepted {accepted}, incompatible {incompatible}, multiply introduced {multiple}"
        );
    }

    // ---- what a newer Signature changes -------------------------------------------------

    fn base() -> Signature {
        Signature::new(
            taxonomy(&[
                ("list", "bot"),
                ("e_list", "list"),
                ("ne_list", "list"),
                ("atom", "bot"),
                ("a", "atom"),
            ]),
            declarations(&[("ne_list", "hd", "bot"), ("ne_list", "tl", "list")]),
        )
        .unwrap()
    }

    #[test]
    fn a_new_sort_with_its_own_features_is_conservative() {
        let newer = Signature::new(
            taxonomy(&[
                ("list", "bot"),
                ("e_list", "list"),
                ("ne_list", "list"),
                ("atom", "bot"),
                ("a", "atom"),
                ("pair", "bot"),
            ]),
            declarations(&[
                ("ne_list", "hd", "bot"),
                ("ne_list", "tl", "list"),
                ("pair", "fst", "atom"),
            ]),
        )
        .unwrap();

        let diff = base().diff(&newer).unwrap();

        assert_eq!(diff.taxonomy.added_sorts, BTreeSet::from([s("pair")]));
        assert!(diff.features_gained.is_empty());
        assert_eq!(diff.compatibility(), Compatibility::Conservative);
        assert_eq!(
            base().diff(&base()).unwrap().compatibility(),
            Compatibility::Identical
        );
    }

    #[test]
    fn narrowing_a_restriction_breaks_and_widening_one_widens() {
        let with_tail = |restriction: &str, extra: &[(&str, &str)]| {
            let mut edges = vec![
                ("list", "bot"),
                ("e_list", "list"),
                ("ne_list", "list"),
                ("atom", "bot"),
                ("a", "atom"),
            ];
            edges.extend_from_slice(extra);
            Signature::new(
                taxonomy(&edges),
                declarations(&[("ne_list", "hd", "bot"), ("ne_list", "tl", restriction)]),
            )
            .unwrap()
        };

        // tl: list -> tl: e_list narrows what a tail may be: breaking.
        let narrowed = base().diff(&with_tail("e_list", &[])).unwrap();
        assert_eq!(
            narrowed.restrictions_changed,
            [(s("ne_list"), s("tl"), s("list"), s("e_list"))]
        );
        assert_eq!(narrowed.compatibility(), Compatibility::Breaking);

        // and back again: e_list -> list widens.
        let widened = with_tail("e_list", &[]).diff(&base()).unwrap();
        assert_eq!(widened.restrictions_widened.len(), 1);
        assert_eq!(widened.compatibility(), Compatibility::Widening);
    }

    #[test]
    fn a_new_feature_on_an_old_sort_widens_and_a_lost_one_breaks() {
        let wider = Signature::new(
            taxonomy(&[
                ("list", "bot"),
                ("e_list", "list"),
                ("ne_list", "list"),
                ("atom", "bot"),
                ("a", "atom"),
            ]),
            declarations(&[
                ("ne_list", "hd", "bot"),
                ("ne_list", "tl", "list"),
                ("ne_list", "len", "atom"),
            ]),
        )
        .unwrap();

        let gained = base().diff(&wider).unwrap();
        assert_eq!(
            gained.features_gained,
            BTreeSet::from([(s("ne_list"), s("len"))])
        );
        assert_eq!(gained.compatibility(), Compatibility::Widening);
        let lost = wider.diff(&base()).unwrap();
        assert_eq!(lost.compatibility(), Compatibility::Breaking);
    }

    #[test]
    fn adding_a_constraint_breaks_and_removing_one_widens() {
        let constrained = base()
            .with_constraints([(s("ne_list"), Description::parse("tl:list").unwrap())])
            .unwrap();

        let added = base().diff(&constrained).unwrap();
        assert_eq!(added.constraints_added, BTreeSet::from([s("ne_list")]));
        assert_eq!(added.compatibility(), Compatibility::Breaking);
        let removed = constrained.diff(&base()).unwrap();
        assert_eq!(removed.constraints_removed, BTreeSet::from([s("ne_list")]));
        assert_eq!(removed.compatibility(), Compatibility::Widening);
    }
}
