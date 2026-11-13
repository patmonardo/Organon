//! `Taxonomy`: a type hierarchy as a Language module.
//!
//! A [`Vocabulary`](super::lm::Vocabulary) is linear: terms, counts, an UNK mask.
//! A Taxonomy gives the terms an order. Each sort sits below the sorts more
//! general than it (`NNP` is a kind of `NN`, `NN` of `N`), and an order is what
//! lets a Model's Form say more than "one of these atoms": a value is
//! *appropriate* when its sort is at or below the sort the Form asks for, and two
//! sorts *unify* to the most general sort that is both. A flat Vocabulary is the
//! degenerate Taxonomy, every term directly below `bot` ([`Taxonomy::flat`]).
//!
//! This is Carpenter's type hierarchy, the signature half of a typed feature
//! logic, as ALE's User's Guide states it (see `doc/ALE-MAPPING.md`):
//!
//! - **Rooted.** There is one most general sort, [`BOT`]. A sort that was given no
//!   sort above it is put directly below `bot`. `bot` is the identity of
//!   unification and nothing may be above it.
//! - **Bounded complete.** Any two sorts that have a common subsort have exactly one
//!   most general one, so unification is a function (sort, sort) -> sort or a
//!   clash, never a choice. Construction refuses a hierarchy that is not, naming
//!   the pair, the candidates, and the join sort that would repair it
//!   ([`TaxonomyError::repair_edges`]), as the guide does.
//!
//! The hierarchy is a [`Dag`]; as a table it is `(node, above)` rows, and its
//! [`fingerprint`](Taxonomy::fingerprint) is the fingerprint of that table, so a
//! Model can pin the exact hierarchy it was built on.
//!
//! Both the completeness check and the unify table ([`Taxonomy::unify_table`], ALE's
//! precompiled `unify_type`) are joins over the closure table, not loops over pairs:
//! the most general common subsort of `a` and `b` is the common subsort whose own
//! subtree is as large as the whole set of common subsorts, and a pair with common
//! subsorts but no such sort is the violation.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::collections::dataframe::{col, GDSDataFrame, JoinType, UniqueKeepStrategy};
use crate::collections::dataset::core::dag::{Dag, DagError, DagFrameError, DAG_NODE_COLUMN};
use crate::collections::dataset::core::dag_frame::{
    closure, reflexive_closure, DAG_ANCESTOR_COLUMN,
};

/// The most general sort: every sort is `bot` or below it.
pub const BOT: &str = "bot";

/// A column of [`Taxonomy::unify_table`]: the smaller of the pair of sorts.
pub const UNIFY_A_COLUMN: &str = "a";
/// A column of [`Taxonomy::unify_table`]: the larger of the pair of sorts.
pub const UNIFY_B_COLUMN: &str = "b";
/// A column of [`Taxonomy::unify_table`]: what the pair unifies to.
pub const UNIFY_UNIFIER_COLUMN: &str = "unifier";

const X: &str = "x";
const SIZE: &str = "size";
const COMMON: &str = "common";

/// How a newer Form relates to an older one, in terms of the *marks* (partial structures) the
/// older one admitted: do they still mean what they meant?
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Compatibility {
    /// Nothing changed.
    Identical,
    /// Only new things were added. Nothing among the old sorts changed: every old fact, every
    /// old unification, holds exactly as before. Old marks and annotations mean what they meant.
    Conservative,
    /// Nothing that was admitted is now refused, but some old sorts relate more than they did
    /// (a new subsumption, or a pair that used to clash now unifies). Old marks remain
    /// appropriate; some that were contradictory no longer are.
    Widening,
    /// Something that held no longer does: a sort removed, a subsumption lost, a unification
    /// that now gives another sort or none. Old marks may be refused or mean something else.
    Breaking,
}

impl fmt::Display for Compatibility {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Identical => "identical",
            Self::Conservative => "conservative",
            Self::Widening => "widening",
            Self::Breaking => "breaking",
        })
    }
}

/// What changed between two Taxonomies, stated over the sorts they share. A *newer* hierarchy
/// is compared with an *older* one; a subsumption is `(general, specific)`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaxonomyDiff {
    pub added_sorts: BTreeSet<String>,
    pub removed_sorts: BTreeSet<String>,
    /// Among shared sorts: `general` subsumes `specific` now, and did not.
    pub gained_subsumptions: BTreeSet<(String, String)>,
    /// Among shared sorts: it did, and no longer does.
    pub lost_subsumptions: BTreeSet<(String, String)>,
    /// A pair of shared sorts (`a <= b`) that clashed and now unify.
    pub unify_gained: BTreeSet<(String, String)>,
    /// A pair of shared sorts that unified and now clash.
    pub unify_lost: BTreeSet<(String, String)>,
    /// A pair of shared sorts that unify to another sort now: `(a, b, was, now)`.
    pub unify_changed: Vec<(String, String, String, String)>,
}

/// How the *cases* of "is `sort`" (the sort and every sort below it) differ between an older and a newer
/// hierarchy. This is the change in **possible meaning under the Form**: it counts a sort that was only added,
/// because "kind is fish" has gained a possible case when a sort is added beneath `fish`, whether or not any
/// row has it. For the change in the answer over the **values a DataFrame holds** see [`CasesChange::on_values`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CasesChange {
    /// Cases there now are (the sort itself, or a sort now at or below it) that there were not.
    pub gained: BTreeSet<String>,
    /// Cases there were that there are no longer.
    pub lost: BTreeSet<String>,
}

/// What a [`CasesChange`] does to a particular set of values (the kinds a DataFrame holds). These are **kind
/// labels, not rows**: three rows holding `whale` give `whale` once. A claim about *which rows* changed needs the
/// DataFrame's row identity and its valuation (which row holds which value), which this does not have.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ValuesChange {
    /// Values present whose answer is now true and was not.
    pub became_true: BTreeSet<String>,
    /// Values present whose answer was true and is not now.
    pub became_false: BTreeSet<String>,
}

impl CasesChange {
    /// The possible meaning is the same in both hierarchies.
    pub fn is_unchanged(&self) -> bool {
        self.gained.is_empty() && self.lost.is_empty()
    }

    /// The same change over the distinct values a DataFrame actually holds: a gained case that no value present
    /// has changes nothing present. So the possible meaning can change while the answer over the values present
    /// does not. Reports labels, not rows (see [`ValuesChange`]).
    pub fn on_values<'a>(&self, present: impl IntoIterator<Item = &'a str>) -> ValuesChange {
        let present: BTreeSet<&str> = present.into_iter().collect();
        ValuesChange {
            became_true: self.gained.iter().filter(|case| present.contains(case.as_str())).cloned().collect(),
            became_false: self.lost.iter().filter(|case| present.contains(case.as_str())).cloned().collect(),
        }
    }
}

impl ValuesChange {
    pub fn is_unchanged(&self) -> bool {
        self.became_true.is_empty() && self.became_false.is_empty()
    }
}

impl TaxonomyDiff {
    /// The verdict on marks written under the older hierarchy.
    pub fn compatibility(&self) -> Compatibility {
        if !self.removed_sorts.is_empty()
            || !self.lost_subsumptions.is_empty()
            || !self.unify_lost.is_empty()
            || !self.unify_changed.is_empty()
        {
            Compatibility::Breaking
        } else if !self.gained_subsumptions.is_empty() || !self.unify_gained.is_empty() {
            Compatibility::Widening
        } else if !self.added_sorts.is_empty() {
            Compatibility::Conservative
        } else {
            Compatibility::Identical
        }
    }
}

/// A hierarchy that cannot be a Taxonomy, or a sort it does not have.
#[derive(Debug)]
pub enum TaxonomyError {
    /// The edges are not acyclic.
    Dag(DagError<String>),
    /// The hierarchy could not be read from or written to a frame.
    Frame(DagFrameError),
    /// `bot` has sorts above it, but nothing may be more general than `bot`.
    BotNotTop { above: Vec<String> },
    /// Two sorts have several most general common subsorts, so unifying them
    /// would be a choice. The repair is to add `suggested_join` below both `a` and
    /// `b` and above `candidates`; [`TaxonomyError::repair_edges`] writes it as edges.
    NotBoundedComplete {
        a: String,
        b: String,
        candidates: Vec<String>,
        suggested_join: String,
    },
    /// A sort the Taxonomy does not have.
    UnknownSort(String),
    /// Adding joins to make the hierarchy bounded complete did not settle.
    TooManyRepairs,
}

impl TaxonomyError {
    /// The edges that repair a [`TaxonomyError::NotBoundedComplete`]: the join sort
    /// below both offenders, and each candidate below the join. Add them to the
    /// hierarchy's edges. (The repair can expose another pair; construct again.)
    pub fn repair_edges(&self) -> Option<Vec<(String, String)>> {
        match self {
            Self::NotBoundedComplete {
                a,
                b,
                candidates,
                suggested_join,
            } => Some(
                [
                    (suggested_join.clone(), a.clone()),
                    (suggested_join.clone(), b.clone()),
                ]
                .into_iter()
                .chain(
                    candidates
                        .iter()
                        .filter(|candidate| *candidate != suggested_join)
                        .map(|candidate| (candidate.clone(), suggested_join.clone())),
                )
                .collect(),
            ),
            _ => None,
        }
    }
}

impl fmt::Display for TaxonomyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Dag(e) => write!(f, "taxonomy: {e}"),
            Self::Frame(e) => write!(f, "taxonomy: {e}"),
            Self::BotNotTop { above } => {
                write!(
                    f,
                    "taxonomy: `{BOT}` is the most general sort, but is below {above:?}"
                )
            }
            Self::NotBoundedComplete {
                a,
                b,
                candidates,
                suggested_join,
            } => write!(
                f,
                "taxonomy is not bounded complete: `{a}` and `{b}` have several most general \
                 common subsorts {candidates:?}; add a sort such as `{suggested_join}` below both \
                 and above them"
            ),
            Self::UnknownSort(sort) => write!(f, "taxonomy has no sort `{sort}`"),
            Self::TooManyRepairs => {
                write!(f, "taxonomy: its sorts could not be made bounded complete")
            }
        }
    }
}

impl std::error::Error for TaxonomyError {}

impl From<DagError<String>> for TaxonomyError {
    fn from(e: DagError<String>) -> Self {
        Self::Dag(e)
    }
}

impl From<DagFrameError> for TaxonomyError {
    fn from(e: DagFrameError) -> Self {
        Self::Frame(e)
    }
}

impl From<crate::collections::dataframe::pl::PolarsError> for TaxonomyError {
    fn from(e: crate::collections::dataframe::pl::PolarsError) -> Self {
        Self::Frame(DagFrameError::Frame(e))
    }
}

/// A rooted, bounded-complete type hierarchy of sorts.
///
/// Serialized as its `(sort, more general sort)` edges and checked again on the way
/// back in, so a stored Taxonomy cannot come back as something that is not one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Taxonomy {
    dag: Dag<String>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct TaxonomyEdges {
    edges: Vec<(String, String)>,
}

impl serde::Serialize for Taxonomy {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        TaxonomyEdges {
            edges: self.dag.edges(),
        }
        .serialize(serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Taxonomy {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let stored = TaxonomyEdges::deserialize(deserializer)?;
        Taxonomy::from_edges(stored.edges).map_err(serde::de::Error::custom)
    }
}

impl Taxonomy {
    /// A Taxonomy from `(sort, more general sort)` edges.
    pub fn from_edges(
        edges: impl IntoIterator<Item = (String, String)>,
    ) -> Result<Self, TaxonomyError> {
        Self::from_dag(Dag::from_edges(edges)?)
    }

    /// A Taxonomy of sorts with nothing between them: the degenerate hierarchy a
    /// flat vocabulary is, every sort directly below `bot`. Distinct sorts clash
    /// when unified.
    pub fn flat(sorts: impl IntoIterator<Item = String>) -> Self {
        let mut dag = Dag::new();
        for sort in sorts {
            dag.add_node(sort);
        }
        Self::from_dag(dag).expect("sorts directly below bot are bounded complete")
    }

    /// A Taxonomy from `edges`, made bounded complete by adding the join sorts it needs: where
    /// two sorts have several most general common subsorts, a sort below both and above those
    /// ([`TaxonomyError::repair_edges`]), until none is left. Returns the Taxonomy and the repair
    /// edges that were added, so the caller can see what it did not ask for. Any other fault (a
    /// cycle, `bot` below something) is still an error.
    pub fn from_edges_repaired(
        edges: impl IntoIterator<Item = (String, String)>,
    ) -> Result<(Self, Vec<(String, String)>), TaxonomyError> {
        let mut all: Vec<(String, String)> = edges.into_iter().collect();
        let mut added = Vec::new();
        for _ in 0..64 {
            match Taxonomy::from_edges(all.clone()) {
                Ok(done) => return Ok((done, added)),
                Err(error) => match error.repair_edges() {
                    Some(repair) => {
                        added.extend(repair.iter().cloned());
                        all.extend(repair);
                    }
                    None => return Err(error),
                },
            }
        }
        Err(TaxonomyError::TooManyRepairs)
    }

    /// As [`Taxonomy::extended_with`], but where the proposal is not bounded complete the joins it
    /// needs are added: the extended Taxonomy, what it changes, and the repair edges that were
    /// added on the proposer's behalf.
    pub fn extended_with_repairs(
        &self,
        edges: impl IntoIterator<Item = (String, String)>,
    ) -> Result<(Taxonomy, TaxonomyDiff, Vec<(String, String)>), TaxonomyError> {
        let all = self.dag.edges().into_iter().chain(edges);
        let (extended, repairs) = Taxonomy::from_edges_repaired(all)?;
        let diff = self.diff(&extended)?;
        Ok((extended, diff, repairs))
    }

    /// A Taxonomy from a [`Dag`]: `bot` is added as the root and every sort with
    /// nothing above it is put directly below it, and the result is refused unless
    /// it is bounded complete.
    pub fn from_dag(mut dag: Dag<String>) -> Result<Self, TaxonomyError> {
        let bot = BOT.to_string();
        let above: Vec<String> = dag.above(&bot).cloned().collect();
        if !above.is_empty() {
            return Err(TaxonomyError::BotNotTop { above });
        }
        dag.add_node(bot.clone());
        for root in dag.roots() {
            if root != bot {
                dag.add_edge(root, bot.clone())?;
            }
        }

        let (_, ambiguous) = common_below(&dag)?;
        if let Some((a, b)) = first_pair(&ambiguous)? {
            let candidates: Vec<String> = dag.greatest_common_below(&a, &b).into_iter().collect();
            // The join is named for the pair; if that name is already a sort (an earlier repair
            // made it) and is one of the candidates, it is the join, and the others go under it.
            let mut suggested_join = format!("{a}&{b}");
            while dag.contains(&suggested_join) && !candidates.contains(&suggested_join) {
                suggested_join.push('\'');
            }
            return Err(TaxonomyError::NotBoundedComplete {
                a,
                b,
                candidates,
                suggested_join,
            });
        }
        Ok(Self { dag })
    }

    /// A Taxonomy from `(node, above)` rows, as [`Taxonomy::to_frame`] writes them.
    pub fn from_frame(frame: &GDSDataFrame) -> Result<Self, TaxonomyError> {
        Self::from_dag(Dag::from_frame(frame)?)
    }

    pub fn to_frame(&self) -> Result<GDSDataFrame, TaxonomyError> {
        Ok(self.dag.to_frame()?)
    }

    /// The content hash of [`Taxonomy::to_frame`]: equal exactly when the sorts
    /// and the order are. A Model pins this.
    pub fn fingerprint(&self) -> Result<String, TaxonomyError> {
        Ok(self.to_frame()?.fingerprint())
    }

    /// ALE's precompiled `unify_type` as a table: `(a, b, unifier)` for every pair of
    /// sorts with `a <= b` that have a common subsort, `a` and `b` themselves
    /// included (a sort unifies with itself). A pair that is absent clashes. The
    /// table is `O(n^2)` in the worst case, ALE's "consistent pairs of types", so it is
    /// built once per hierarchy and joined against, not recomputed.
    pub fn unify_table(&self) -> Result<GDSDataFrame, TaxonomyError> {
        let (unifiers, ambiguous) = common_below(&self.dag)?;
        debug_assert!(ambiguous.is_empty(), "a Taxonomy is bounded complete");
        Ok(unifiers)
    }

    /// `(a, b) -> unifier` for every pair `a <= b` that unifies.
    fn unify_map(&self) -> Result<BTreeMap<(String, String), String>, TaxonomyError> {
        let table = self.unify_table()?;
        let column = |name: &str| -> Result<Vec<String>, TaxonomyError> {
            Ok(table
                .get_column(name)
                .map_err(DagFrameError::Frame)?
                .str()
                .map_err(DagFrameError::Frame)?
                .into_iter()
                .map(|value| value.unwrap_or_default().to_string())
                .collect())
        };
        let (a, b, unifier) = (
            column(UNIFY_A_COLUMN)?,
            column(UNIFY_B_COLUMN)?,
            column(UNIFY_UNIFIER_COLUMN)?,
        );
        Ok(a.into_iter()
            .zip(b)
            .zip(unifier)
            .map(|((a, b), u)| ((a, b), u))
            .collect())
    }

    /// What `newer` changes about `self`, over the sorts they share: sorts added and removed,
    /// subsumptions gained and lost, unifications gained, lost and changed. The verdict is
    /// [`TaxonomyDiff::compatibility`].
    pub fn diff(&self, newer: &Taxonomy) -> Result<TaxonomyDiff, TaxonomyError> {
        let old_sorts: BTreeSet<&String> = self.sorts().collect();
        let new_sorts: BTreeSet<&String> = newer.sorts().collect();
        let shared: BTreeSet<&String> = old_sorts.intersection(&new_sorts).copied().collect();
        let mut diff = TaxonomyDiff {
            added_sorts: new_sorts
                .difference(&old_sorts)
                .map(|s| (*s).clone())
                .collect(),
            removed_sorts: old_sorts
                .difference(&new_sorts)
                .map(|s| (*s).clone())
                .collect(),
            ..TaxonomyDiff::default()
        };

        // Subsumption among the shared sorts: a sort is below its ancestors.
        for specific in &shared {
            let before = self.dag.ancestors(specific);
            let after = newer.dag.ancestors(specific);
            for general in before
                .iter()
                .filter(|g| shared.contains(g) && !after.contains(*g))
            {
                diff.lost_subsumptions
                    .insert((general.clone(), (*specific).clone()));
            }
            for general in after
                .iter()
                .filter(|g| shared.contains(g) && !before.contains(*g))
            {
                diff.gained_subsumptions
                    .insert((general.clone(), (*specific).clone()));
            }
        }

        // Unification among the shared sorts, from the two unify tables.
        let (old_unify, new_unify) = (self.unify_map()?, newer.unify_map()?);
        let both_shared = |(a, b): &(String, String)| shared.contains(a) && shared.contains(b);
        for (pair, was) in old_unify.iter().filter(|(pair, _)| both_shared(pair)) {
            match new_unify.get(pair) {
                None => {
                    diff.unify_lost.insert(pair.clone());
                }
                Some(now) if now != was => {
                    diff.unify_changed.push((
                        pair.0.clone(),
                        pair.1.clone(),
                        was.clone(),
                        now.clone(),
                    ));
                }
                Some(_) => {}
            }
        }
        for pair in new_unify.keys().filter(|pair| both_shared(pair)) {
            if !old_unify.contains_key(pair) {
                diff.unify_gained.insert(pair.clone());
            }
        }
        Ok(diff)
    }

    /// A proposal: this hierarchy with `edges` added, `(sort, more general sort)`. The result
    /// is the extended Taxonomy and what it changes, or the reason it is not a Taxonomy, with
    /// the repair [`TaxonomyError::repair_edges`] suggests where there is one. Nothing is
    /// changed: `self` is the older hierarchy still.
    pub fn extended_with(
        &self,
        edges: impl IntoIterator<Item = (String, String)>,
    ) -> Result<(Taxonomy, TaxonomyDiff), TaxonomyError> {
        let all = self.dag.edges().into_iter().chain(edges);
        let extended = Taxonomy::from_edges(all)?;
        let diff = self.diff(&extended)?;
        Ok((extended, diff))
    }

    pub fn dag(&self) -> &Dag<String> {
        &self.dag
    }

    pub fn contains(&self, sort: &str) -> bool {
        self.dag.contains(&sort.to_string())
    }

    /// The number of sorts, `bot` included.
    pub fn len(&self) -> usize {
        self.dag.len()
    }

    pub fn is_empty(&self) -> bool {
        self.dag.is_empty()
    }

    pub fn sorts(&self) -> impl Iterator<Item = &String> {
        self.dag.nodes()
    }

    /// Whether `specific` is `general` or a kind of it: a value of sort `specific`
    /// is appropriate where `general` is asked for.
    pub fn subsumes(&self, general: &str, specific: &str) -> Result<bool, TaxonomyError> {
        let (general, specific) = (self.known(general)?, self.known(specific)?);
        Ok(self.dag.reaches(&specific, &general))
    }

    /// The sort that is both `a` and `b`, as general as possible: `Some` is the
    /// unifier, `None` is a clash (no sort is both). Unique because the hierarchy
    /// is bounded complete. `bot` unifies with any sort to that sort.
    pub fn unify(&self, a: &str, b: &str) -> Result<Option<String>, TaxonomyError> {
        let (a, b) = (self.known(a)?, self.known(b)?);
        Ok(self.dag.greatest_common_below(&a, &b).into_iter().next())
    }

    /// The sorts that are the nearest sorts above both `a` and `b`: what they have
    /// in common. Reflection upward, where [`Taxonomy::unify`] is specialization.
    pub fn generalize(&self, a: &str, b: &str) -> Result<BTreeSet<String>, TaxonomyError> {
        let (a, b) = (self.known(a)?, self.known(b)?);
        Ok(self.dag.lowest_common_above(&a, &b))
    }

    /// Every sort above `sort`, not `sort` itself.
    pub fn ancestors(&self, sort: &str) -> Result<BTreeSet<String>, TaxonomyError> {
        Ok(self.dag.ancestors(&self.known(sort)?))
    }

    /// Every sort below `sort`, not `sort` itself.
    pub fn descendants(&self, sort: &str) -> Result<BTreeSet<String>, TaxonomyError> {
        Ok(self.dag.descendants(&self.known(sort)?))
    }

    /// The cases of "is `sort`": the sort and every sort below it; empty if this hierarchy does not have the sort.
    pub fn cases(&self, sort: &str) -> BTreeSet<String> {
        if !self.contains(sort) {
            return BTreeSet::new();
        }
        let mut cases = self.dag.descendants(&sort.to_string());
        cases.insert(sort.to_string());
        cases
    }

    /// How the cases of "is `sort`" differ in `newer` (this is the older). Counts added and removed sorts, not
    /// only the shared ones; see [`CasesChange`].
    pub fn cases_changed(&self, newer: &Taxonomy, sort: &str) -> CasesChange {
        let (before, after) = (self.cases(sort), newer.cases(sort));
        CasesChange {
            gained: after.difference(&before).cloned().collect(),
            lost: before.difference(&after).cloned().collect(),
        }
    }

    fn known(&self, sort: &str) -> Result<String, TaxonomyError> {
        if self.contains(sort) {
            Ok(sort.to_string())
        } else {
            Err(TaxonomyError::UnknownSort(sort.to_string()))
        }
    }
}

/// For every pair of sorts `a <= b` with a common subsort: the most general common
/// subsort (the unifier), and the pairs that have none (the violations).
///
/// `x` is a common subsort of `a` and `b` when it is at or below both. Take every
/// such `(x, a, b)` by joining the reflexive closure with itself on `x`. If the
/// hierarchy is bounded complete, the common subsorts of a pair are exactly the
/// subtree of its unifier `g`, so `g` is the common subsort whose subtree is as big
/// as the whole set. A pair with common subsorts and no such sort has several
/// most general ones: ambiguous.
fn common_below(dag: &Dag<String>) -> Result<(GDSDataFrame, GDSDataFrame), TaxonomyError> {
    let edges = dag.to_frame()?;
    let below = reflexive_closure(&edges, &closure(&edges)?)?;

    let x_below_a = below.select(&[
        col(DAG_NODE_COLUMN).alias(X),
        col(DAG_ANCESTOR_COLUMN).alias(UNIFY_A_COLUMN),
    ])?;
    let x_below_b = below.select(&[
        col(DAG_NODE_COLUMN).alias(X),
        col(DAG_ANCESTOR_COLUMN).alias(UNIFY_B_COLUMN),
    ])?;
    // The size of each sort's own subtree (itself included).
    let subtree = below
        .group_by(
            &[DAG_ANCESTOR_COLUMN],
            &[col(DAG_NODE_COLUMN).len().alias(SIZE)],
        )?
        .select(&[col(DAG_ANCESTOR_COLUMN).alias(X), col(SIZE)])?;

    let common = x_below_a
        .join_on(&x_below_b, &[X], JoinType::Inner, None)?
        // Each unordered pair once, `a <= b`.
        .filter(col(UNIFY_A_COLUMN).lt_eq(col(UNIFY_B_COLUMN)))?
        .join_on(&subtree, &[X], JoinType::Inner, None)?
        .with_columns(&[col(X)
            .len()
            .over([col(UNIFY_A_COLUMN), col(UNIFY_B_COLUMN)])
            .alias(COMMON)])?;

    let unifiers = common
        .filter(col(SIZE).eq(col(COMMON)))?
        .select(&[
            col(UNIFY_A_COLUMN),
            col(UNIFY_B_COLUMN),
            col(X).alias(UNIFY_UNIFIER_COLUMN),
        ])?
        .sort(
            &[UNIFY_A_COLUMN, UNIFY_B_COLUMN],
            crate::collections::dataframe::PolarsSortMultipleOptions::default(),
        )?;
    let ambiguous = common
        .select_columns(&[UNIFY_A_COLUMN, UNIFY_B_COLUMN])?
        .unique(None, UniqueKeepStrategy::Any)?
        .join_on(
            &unifiers.select_columns(&[UNIFY_A_COLUMN, UNIFY_B_COLUMN])?,
            &[UNIFY_A_COLUMN, UNIFY_B_COLUMN],
            JoinType::Anti,
            None,
        )?
        .sort(
            &[UNIFY_A_COLUMN, UNIFY_B_COLUMN],
            crate::collections::dataframe::PolarsSortMultipleOptions::default(),
        )?;
    Ok((unifiers, ambiguous))
}

/// The first `(a, b)` row of a sorted pair table, if any.
fn first_pair(pairs: &GDSDataFrame) -> Result<Option<(String, String)>, TaxonomyError> {
    if pairs.is_empty() {
        return Ok(None);
    }
    let a = pairs.get_column(UNIFY_A_COLUMN)?;
    let b = pairs.get_column(UNIFY_B_COLUMN)?;
    let first =
        |column: &crate::collections::dataframe::pl::Series| -> Result<String, TaxonomyError> {
            Ok(column.str()?.get(0).unwrap_or_default().to_string())
        };
    Ok(Some((first(&a)?, first(&b)?)))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    fn s(text: &str) -> String {
        text.to_string()
    }

    fn set(items: &[&str]) -> BTreeSet<String> {
        items.iter().map(|item| s(item)).collect()
    }

    fn edges(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs.iter().map(|(a, b)| (s(a), s(b))).collect()
    }

    #[test]
    fn possible_meaning_and_the_result_on_these_rows_are_two_different_answers() {
        let animals = |edges_: &[(&str, &str)]| Taxonomy::from_edges(edges(edges_)).unwrap();
        let base = [("animal", "thing"), ("mammal", "animal"), ("fish", "animal"), ("dog", "mammal"), ("whale", "fish"), ("trout", "fish")];
        let older = animals(&base);
        let rows = ["dog", "whale", "trout"]; // the kinds a DataFrame holds

        // a branch moved: possible meaning and the rows both change, for exactly the sorts it left and joined
        let mut moved = base.to_vec();
        moved.retain(|edge| *edge != ("whale", "fish"));
        moved.push(("whale", "mammal"));
        let newer = animals(&moved);
        let fish = older.cases_changed(&newer, "fish");
        assert_eq!(fish.lost, set(&["whale"]));
        assert!(fish.gained.is_empty());
        assert_eq!(fish.on_values(rows).became_false, set(&["whale"]));
        assert_eq!(older.cases_changed(&newer, "mammal").gained, set(&["whale"]));
        for untouched in ["animal", "dog", "trout", "thing"] {
            assert!(older.cases_changed(&newer, untouched).is_unchanged(), "{untouched}");
        }

        // a branch grown: the possible meaning of "is fish" changes; no current row does
        let mut grown = base.to_vec();
        grown.push(("salmon", "fish"));
        let newer = animals(&grown);
        let fish = older.cases_changed(&newer, "fish");
        assert_eq!(fish.gained, set(&["salmon"]));
        assert!(!fish.is_unchanged(), "possible meaning changed");
        assert!(fish.on_values(rows).is_unchanged(), "no value present is a salmon");
        assert_eq!(fish.on_values(["dog", "salmon"]).became_true, set(&["salmon"]), "a value that is, would flip");

        // the seam: labels, not rows. Three rows holding `whale` are reported as `whale`, once.
        let mut moved = base.to_vec();
        moved.retain(|edge| *edge != ("whale", "fish"));
        moved.push(("whale", "mammal"));
        let flipped = older.cases_changed(&animals(&moved), "fish").on_values(["whale", "whale", "whale", "dog"]);
        assert_eq!(flipped.became_false, set(&["whale"]));

        // a sort the older hierarchy lacked has no cases there; one removed loses all of them
        assert_eq!(older.cases("salmon"), set(&[]));
        assert_eq!(older.cases_changed(&animals(&[("animal", "thing")]), "mammal").lost, set(&["mammal", "dog"]));
    }

    /// A slice of the Penn tagset as a hierarchy; NNPS is both proper and plural.
    fn tags() -> Taxonomy {
        Taxonomy::from_edges(edges(&[
            ("N", "word"),
            ("V", "word"),
            ("NN", "N"),
            ("NNS", "N"),
            ("NNP", "N"),
            ("NNPS", "NNP"),
            ("NNPS", "NNS"),
            ("VB", "V"),
            ("VBD", "V"),
        ]))
        .expect("bounded complete")
    }

    #[test]
    fn a_value_is_appropriate_where_its_sort_or_a_more_general_one_is_asked_for() {
        let tags = tags();

        assert!(tags.subsumes("N", "NNP").unwrap());
        assert!(tags.subsumes("word", "NNPS").unwrap());
        assert!(tags.subsumes("NN", "NN").unwrap());
        assert!(!tags.subsumes("NNP", "N").unwrap());
        assert!(!tags.subsumes("V", "NN").unwrap());
    }

    #[test]
    fn unifying_two_sorts_gives_the_most_general_sort_that_is_both() {
        let tags = tags();

        // proper and plural are both true of NNPS, and only of NNPS
        assert_eq!(tags.unify("NNP", "NNS").unwrap(), Some(s("NNPS")));
        // a sort and one below it unify to the lower
        assert_eq!(tags.unify("N", "NNP").unwrap(), Some(s("NNP")));
        assert_eq!(tags.unify("NN", "NN").unwrap(), Some(s("NN")));
    }

    #[test]
    fn unifying_sorts_with_nothing_in_common_below_is_a_clash_not_an_error() {
        let tags = tags();

        assert_eq!(tags.unify("N", "V").unwrap(), None);
        assert_eq!(tags.unify("NN", "NNS").unwrap(), None);
    }

    #[test]
    fn generalizing_two_sorts_finds_what_they_have_in_common() {
        let tags = tags();

        assert_eq!(tags.generalize("NN", "NNP").unwrap(), set(&["N"]));
        assert_eq!(tags.generalize("NN", "VB").unwrap(), set(&["word"]));
        assert_eq!(
            tags.ancestors("NNPS").unwrap(),
            set(&["NNP", "NNS", "N", "word", "bot"])
        );
        assert_eq!(
            tags.descendants("N").unwrap(),
            set(&["NN", "NNS", "NNP", "NNPS"])
        );
    }

    #[test]
    fn a_sort_the_taxonomy_does_not_have_is_an_error_not_a_clash() {
        let tags = tags();

        assert!(
            matches!(tags.unify("N", "JJ"), Err(TaxonomyError::UnknownSort(sort)) if sort == "JJ")
        );
        assert!(matches!(
            tags.subsumes("JJ", "N"),
            Err(TaxonomyError::UnknownSort(_))
        ));
    }

    #[test]
    fn bot_is_the_root_and_the_identity_of_unification() {
        let tags = tags();

        // `word` was given nothing above it: it went below bot.
        assert!(tags.subsumes(BOT, "word").unwrap());
        assert_eq!(tags.dag().roots(), [s(BOT)]);
        for sort in tags.sorts() {
            assert!(tags.subsumes(BOT, sort).unwrap(), "bot subsumes {sort}");
            assert_eq!(tags.unify(BOT, sort).unwrap(), Some(sort.clone()));
        }
        assert_eq!(tags.unify(BOT, BOT).unwrap(), Some(s(BOT)));
    }

    #[test]
    fn the_guides_hierarchy_unifies_b_and_c_to_d() {
        // ALE User's Guide, "Inheritance Hierarchies":
        //   bot sub [b,c]. b sub [d,e]. d sub [g,h]. c sub [d,f].
        let guide = Taxonomy::from_edges(edges(&[
            ("b", "bot"),
            ("c", "bot"),
            ("d", "b"),
            ("e", "b"),
            ("d", "c"),
            ("f", "c"),
            ("g", "d"),
            ("h", "d"),
        ]))
        .expect("the guide's example is bounded complete");

        // b and c have common subtypes d, g and h; d is the most general.
        assert_eq!(guide.unify("b", "c").unwrap(), Some(s("d")));
        assert_eq!(guide.unify("e", "c").unwrap(), None);
    }

    #[test]
    fn nothing_may_be_above_bot() {
        let error = Taxonomy::from_edges(edges(&[("bot", "thing")])).expect_err("bot is the top");

        assert!(matches!(error, TaxonomyError::BotNotTop { above } if above == [s("thing")]));
    }

    #[test]
    fn a_hierarchy_that_is_not_bounded_complete_is_refused_with_the_candidates() {
        // x and y are both below p and q: unifying p with q would be a choice.
        let error = Taxonomy::from_edges(edges(&[("x", "p"), ("x", "q"), ("y", "p"), ("y", "q")]))
            .expect_err("two most general common subsorts");

        match &error {
            TaxonomyError::NotBoundedComplete {
                a,
                b,
                candidates,
                suggested_join,
            } => {
                assert_eq!((a.as_str(), b.as_str()), ("p", "q"));
                assert_eq!(candidates, &[s("x"), s("y")]);
                assert_eq!(suggested_join, "p&q");
            }
            other => panic!("expected NotBoundedComplete, got {other}"),
        }
        assert!(error.to_string().contains("p&q"));
    }

    #[test]
    fn the_suggested_repair_makes_the_hierarchy_bounded_complete() {
        // The guide's example: a and b both have c and d below them.
        let broken = edges(&[("c", "a"), ("d", "a"), ("c", "b"), ("d", "b")]);
        let error = Taxonomy::from_edges(broken.clone()).expect_err("not bounded complete");

        let repair = error.repair_edges().expect("a repair");
        let repaired = Taxonomy::from_edges(broken.into_iter().chain(repair)).expect("repaired");

        // The join `a&b` is the new unifier of a and b; every old subsumption holds.
        assert_eq!(repaired.unify("a", "b").unwrap(), Some(s("a&b")));
        for (below, above) in [("c", "a"), ("d", "a"), ("c", "b"), ("d", "b")] {
            assert!(repaired.subsumes(above, below).unwrap());
        }
    }

    #[test]
    fn a_cycle_is_refused() {
        assert!(matches!(
            Taxonomy::from_edges(edges(&[("a", "b"), ("b", "a")])),
            Err(TaxonomyError::Dag(DagError::Cycle(_)))
        ));
    }

    #[test]
    fn a_flat_vocabulary_is_the_degenerate_taxonomy() {
        let vocabulary = Taxonomy::flat([s("the"), s("cat"), s("sat")]);

        // three terms and bot
        assert_eq!(vocabulary.len(), 4);
        assert_eq!(vocabulary.dag().roots(), [s(BOT)]);
        assert_eq!(vocabulary.unify("cat", "cat").unwrap(), Some(s("cat")));
        assert_eq!(vocabulary.unify("cat", "sat").unwrap(), None);
        assert_eq!(vocabulary.generalize("cat", "sat").unwrap(), set(&[BOT]));
        assert!(vocabulary.subsumes("cat", "cat").unwrap());
        assert!(!vocabulary.subsumes("cat", "sat").unwrap());
    }

    #[test]
    fn a_taxonomy_survives_json_and_is_checked_on_the_way_back() {
        let tags = tags();

        let json = serde_json::to_string(&tags).expect("json");
        assert_eq!(serde_json::from_str::<Taxonomy>(&json).expect("back"), tags);

        // A stored hierarchy that is not bounded complete does not come back.
        let broken = r#"{"edges":[["x","p"],["x","q"],["y","p"],["y","q"]]}"#;
        let error = serde_json::from_str::<Taxonomy>(broken).expect_err("not bounded complete");
        assert!(error.to_string().contains("bounded complete"), "{error}");
    }

    #[test]
    fn a_taxonomy_is_a_dataframe_and_its_fingerprint_pins_it() {
        let tags = tags();

        let frame = tags.to_frame().expect("frame");
        assert_eq!(Taxonomy::from_frame(&frame).expect("taxonomy"), tags);

        let fingerprint = tags.fingerprint().expect("fingerprint");
        assert_eq!(fingerprint, tags.fingerprint().unwrap());

        let extended =
            Taxonomy::from_edges(tags.dag().edges().into_iter().chain([(s("JJ"), s("word"))]))
                .expect("bounded complete");
        assert_ne!(extended.fingerprint().unwrap(), fingerprint);
    }

    /// `(a, b) -> unifier` from a unify table.
    fn table(frame: &GDSDataFrame) -> BTreeMap<(String, String), String> {
        let column = |name: &str| frame.get_column(name).unwrap();
        let (a, b, unifier) = (
            column(UNIFY_A_COLUMN),
            column(UNIFY_B_COLUMN),
            column(UNIFY_UNIFIER_COLUMN),
        );
        a.str()
            .unwrap()
            .iter()
            .zip(b.str().unwrap().iter())
            .zip(unifier.str().unwrap().iter())
            .map(|((a, b), u)| ((s(a.unwrap()), s(b.unwrap())), s(u.unwrap())))
            .collect()
    }

    #[test]
    fn the_unify_table_is_the_precompiled_unify() {
        let tags = tags();
        let table = table(&tags.unify_table().unwrap());

        // Every ordered pair a <= b: present exactly when they unify, with the unifier.
        let sorts: Vec<&String> = tags.sorts().collect();
        for a in &sorts {
            for b in &sorts {
                if a > b {
                    continue;
                }
                let expected = tags.unify(a, b).unwrap();
                assert_eq!(
                    table.get(&((*a).clone(), (*b).clone())),
                    expected.as_ref(),
                    "unify({a}, {b})"
                );
            }
        }
        assert_eq!(table[&(s("NNP"), s("NNS"))], "NNPS");
        assert!(!table.contains_key(&(s("N"), s("V"))));
    }

    /// The pair loop the join replaces: the first `(a, b)` with several most general
    /// common subsorts.
    fn first_ambiguous_by_loop(dag: &Dag<String>) -> Option<(String, String)> {
        let sorts: Vec<&String> = dag.nodes().collect();
        for (at, a) in sorts.iter().enumerate() {
            for b in &sorts[at + 1..] {
                if dag.greatest_common_below(a, b).len() > 1 {
                    return Some(((*a).clone(), (*b).clone()));
                }
            }
        }
        None
    }

    /// A deterministic random DAG with multiple parents, often not bounded complete.
    fn random_dag(nodes: usize, parents: usize, mut seed: u64) -> Dag<String> {
        let mut next = move || {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) as usize
        };
        let mut dag = Dag::new();
        for i in 0..nodes {
            dag.add_node(format!("s{i:02}"));
            if i > 0 {
                for _ in 0..=next() % parents {
                    dag.add_edge(format!("s{i:02}"), format!("s{:02}", next() % i))
                        .unwrap();
                }
            }
        }
        dag
    }

    #[test]
    fn the_join_check_agrees_with_the_pair_loop_on_random_hierarchies() {
        let (mut refused, mut accepted) = (0, 0);
        for seed in 0..60 {
            let mut dag = random_dag(14, 3, seed);
            // The implicit bot, as from_dag adds it.
            dag.add_node(s(BOT));
            for root in dag.roots() {
                if root != BOT {
                    dag.add_edge(root, s(BOT)).unwrap();
                }
            }
            let by_loop = first_ambiguous_by_loop(&dag);

            match Taxonomy::from_dag(dag.clone()) {
                Ok(_) => {
                    assert_eq!(by_loop, None, "seed {seed}");
                    accepted += 1;
                }
                Err(TaxonomyError::NotBoundedComplete { a, b, .. }) => {
                    assert_eq!(by_loop, Some((a, b)), "seed {seed}");
                    refused += 1;
                }
                Err(other) => panic!("seed {seed}: {other}"),
            }
        }
        // The test is only worth something if it saw both outcomes.
        assert!(
            refused > 0 && accepted > 0,
            "refused {refused}, accepted {accepted}"
        );
    }

    // ---- proposals: what a newer hierarchy changes -----------------------------------

    #[test]
    fn adding_sorts_beneath_what_is_there_is_conservative() {
        let tags = tags();

        let (extended, diff) = tags
            .extended_with(edges(&[("JJ", "word"), ("JJR", "JJ")]))
            .expect("bounded complete");

        assert_eq!(diff.added_sorts, set(&["JJ", "JJR"]));
        assert_eq!(diff.compatibility(), Compatibility::Conservative);
        assert!(extended.subsumes("word", "JJR").unwrap());
        // `tags` itself is untouched.
        assert!(!tags.contains("JJ"));
        assert_eq!(
            tags.diff(&tags).unwrap().compatibility(),
            Compatibility::Identical
        );
    }

    #[test]
    fn a_new_sort_below_two_old_ones_makes_a_clash_a_unification_and_so_widens() {
        // NN and NNS clashed; a new NNX below both makes them unify to it.
        let (_, diff) = tags()
            .extended_with(edges(&[("NNX", "NN"), ("NNX", "NNS")]))
            .expect("bounded complete");

        assert_eq!(diff.unify_gained, BTreeSet::from([(s("NN"), s("NNS"))]));
        assert_eq!(diff.compatibility(), Compatibility::Widening);
    }

    #[test]
    fn removing_a_sort_or_moving_it_is_breaking() {
        let tags = tags();
        let without_vbd = Taxonomy::from_edges(edges(&[
            ("N", "word"),
            ("V", "word"),
            ("NN", "N"),
            ("NNS", "N"),
            ("NNP", "N"),
            ("NNPS", "NNP"),
            ("NNPS", "NNS"),
            ("VB", "V"),
        ]))
        .unwrap();
        let removed = tags.diff(&without_vbd).unwrap();
        assert_eq!(removed.removed_sorts, set(&["VBD"]));
        assert_eq!(removed.compatibility(), Compatibility::Breaking);

        // NN moved from N to V: it is no longer a noun.
        let moved = Taxonomy::from_edges(edges(&[
            ("N", "word"),
            ("V", "word"),
            ("NN", "V"),
            ("NNS", "N"),
            ("NNP", "N"),
            ("NNPS", "NNP"),
            ("NNPS", "NNS"),
            ("VB", "V"),
            ("VBD", "V"),
        ]))
        .unwrap();
        let diff = tags.diff(&moved).unwrap();
        assert_eq!(diff.lost_subsumptions, BTreeSet::from([(s("N"), s("NN"))]));
        assert_eq!(diff.compatibility(), Compatibility::Breaking);
    }

    #[test]
    fn a_unification_that_gives_another_sort_is_breaking() {
        // c was the unifier of a and b; a new d sits between and is now the unifier.
        let old = Taxonomy::from_edges(edges(&[("c", "a"), ("c", "b")])).unwrap();

        let (_, diff) = old
            .extended_with(edges(&[("d", "a"), ("d", "b"), ("c", "d")]))
            .expect("bounded complete");

        assert_eq!(diff.unify_changed, [(s("a"), s("b"), s("c"), s("d"))]);
        assert_eq!(diff.compatibility(), Compatibility::Breaking);
    }

    #[test]
    fn a_proposal_that_is_not_a_taxonomy_comes_back_with_its_repair() {
        // x and y below p and q: the proposal is not bounded complete, and says how to fix it.
        let base = Taxonomy::from_edges(edges(&[("p", "bot"), ("q", "bot")])).unwrap();

        let error = base
            .extended_with(edges(&[("x", "p"), ("x", "q"), ("y", "p"), ("y", "q")]))
            .expect_err("not bounded complete");

        let repair = error.repair_edges().expect("a repair");
        let (repaired, diff) = base
            .extended_with(
                edges(&[("x", "p"), ("x", "q"), ("y", "p"), ("y", "q")])
                    .into_iter()
                    .chain(repair),
            )
            .expect("repaired");
        assert!(repaired.contains("p&q"));
        // p and q used to clash; they now unify to the join: widening.
        assert_eq!(diff.compatibility(), Compatibility::Widening);
    }

    #[test]
    fn a_proposal_can_be_repaired_until_it_is_a_taxonomy() {
        // X and Y under NN and VB: the first repair (a join of N and V) exposes N and VB, and so on.
        let (extended, diff, repairs) = tags()
            .extended_with_repairs(edges(&[("X", "NN"), ("X", "VB"), ("Y", "NN"), ("Y", "VB")]))
            .expect("repaired");

        assert!(!repairs.is_empty());
        // N and V clashed; now they unify, to a join that X and Y are below, and so do the rest.
        let join = extended.unify("N", "V").unwrap().expect("a unifier");
        assert!(extended.subsumes(&join, "X").unwrap() && extended.subsumes(&join, "Y").unwrap());
        assert!(extended.unify("NN", "VB").unwrap().is_some());
        assert_eq!(diff.compatibility(), Compatibility::Widening);
        // Nothing that is not a repair of bounded completeness is repaired: a cycle stays an error.
        assert!(matches!(
            Taxonomy::from_edges_repaired(edges(&[("a", "b"), ("b", "a")])),
            Err(TaxonomyError::Dag(_))
        ));
    }
}

#[cfg(test)]
mod debug_repair {
    use super::*;
    #[test]
    fn dbg() {
        let e = |p: &[(&str, &str)]| -> Vec<(String, String)> {
            p.iter()
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .collect()
        };
        let mut all = e(&[
            ("N", "word"),
            ("V", "word"),
            ("NN", "N"),
            ("NNS", "N"),
            ("VB", "V"),
            ("X", "NN"),
            ("X", "VB"),
            ("Y", "NN"),
            ("Y", "VB"),
        ]);
        for i in 0..6 {
            match Taxonomy::from_edges(all.clone()) {
                Ok(_) => {
                    eprintln!("ok at {i}");
                    break;
                }
                Err(err) => {
                    eprintln!("{i}: {err}");
                    if let Some(r) = err.repair_edges() {
                        eprintln!("   add {r:?}");
                        all.extend(r)
                    } else {
                        break;
                    }
                }
            }
        }
    }
}
