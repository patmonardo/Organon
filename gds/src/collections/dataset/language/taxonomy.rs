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

use std::collections::BTreeSet;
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
            let suggested_join = format!("{a}&{b}");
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
}
