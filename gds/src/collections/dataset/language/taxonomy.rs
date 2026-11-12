//! `Taxonomy`: a type hierarchy as a Language module.
//!
//! A [`Vocabulary`](super::lm::Vocabulary) is linear: terms, counts, an UNK mask.
//! A Taxonomy gives the terms an order. Each sort sits below the sorts more
//! general than it (`NNP` is a kind of `NN`, `NN` of `N`), and an order is what
//! lets a Model's Form say more than "one of these atoms": a value is
//! *appropriate* when its sort is at or below the sort the Form asks for, and two
//! sorts *unify* to the most general sort that is both. A flat Vocabulary is the
//! degenerate Taxonomy, an order with no edges ([`Taxonomy::flat`]).
//!
//! This is Carpenter's type hierarchy, the signature half of a typed feature
//! logic. It must be **bounded complete**: any two sorts that have a common
//! subsort have exactly one most general one, so unification is a function
//! (sort, sort) -> sort or a clash, never a choice. Construction refuses a
//! hierarchy that is not, naming the pair and the candidates, so that a Model
//! built on it cannot be ambiguous.
//!
//! The hierarchy is a [`Dag`]; as a table it is `(node, above)` rows, and its
//! [`fingerprint`](Taxonomy::fingerprint) is the fingerprint of that table, so a
//! Model can pin the exact hierarchy it was built on.

use std::collections::BTreeSet;
use std::fmt;

use crate::collections::dataframe::GDSDataFrame;
use crate::collections::dataset::core::dag::{Dag, DagError, DagFrameError};

/// A hierarchy that cannot be a Taxonomy, or a sort it does not have.
#[derive(Debug)]
pub enum TaxonomyError {
    /// The edges are not acyclic.
    Dag(DagError<String>),
    /// The hierarchy could not be read from or written to a frame.
    Frame(DagFrameError),
    /// Two sorts have several most general common subsorts, so unifying them
    /// would be a choice. Add a sort below `candidates` that is below both, or
    /// remove the overlap.
    NotBoundedComplete {
        a: String,
        b: String,
        candidates: Vec<String>,
    },
    /// A sort the Taxonomy does not have.
    UnknownSort(String),
}

impl fmt::Display for TaxonomyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Dag(e) => write!(f, "taxonomy: {e}"),
            Self::Frame(e) => write!(f, "taxonomy: {e}"),
            Self::NotBoundedComplete { a, b, candidates } => write!(
                f,
                "taxonomy is not bounded complete: `{a}` and `{b}` have several most general \
                 common subsorts {candidates:?}"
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

/// A bounded-complete type hierarchy of sorts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Taxonomy {
    dag: Dag<String>,
}

impl Taxonomy {
    /// A Taxonomy from `(sort, more general sort)` edges.
    pub fn from_edges(
        edges: impl IntoIterator<Item = (String, String)>,
    ) -> Result<Self, TaxonomyError> {
        Self::from_dag(Dag::from_edges(edges)?)
    }

    /// A Taxonomy of sorts with nothing between them: the degenerate hierarchy a
    /// flat vocabulary is. Distinct sorts clash when unified.
    pub fn flat(sorts: impl IntoIterator<Item = String>) -> Self {
        let mut dag = Dag::new();
        for sort in sorts {
            dag.add_node(sort);
        }
        Self { dag }
    }

    /// A Taxonomy from a [`Dag`], refused unless it is bounded complete.
    pub fn from_dag(dag: Dag<String>) -> Result<Self, TaxonomyError> {
        let sorts: Vec<&String> = dag.nodes().collect();
        for (at, a) in sorts.iter().enumerate() {
            for b in &sorts[at + 1..] {
                let candidates = dag.greatest_common_below(a, b);
                if candidates.len() > 1 {
                    return Err(TaxonomyError::NotBoundedComplete {
                        a: (*a).clone(),
                        b: (*b).clone(),
                        candidates: candidates.into_iter().collect(),
                    });
                }
            }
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

    pub fn dag(&self) -> &Dag<String> {
        &self.dag
    }

    pub fn contains(&self, sort: &str) -> bool {
        self.dag.contains(&sort.to_string())
    }

    pub fn len(&self) -> usize {
        self.dag.len()
    }

    pub fn is_empty(&self) -> bool {
        self.dag.is_empty()
    }

    pub fn sorts(&self) -> impl Iterator<Item = &String> {
        self.dag.nodes()
    }

    /// The most general sorts: nothing is above them.
    pub fn tops(&self) -> Vec<String> {
        self.dag.roots()
    }

    /// Whether `specific` is `general` or a kind of it: a value of sort `specific`
    /// is appropriate where `general` is asked for.
    pub fn subsumes(&self, general: &str, specific: &str) -> Result<bool, TaxonomyError> {
        let (general, specific) = (self.known(general)?, self.known(specific)?);
        Ok(self.dag.reaches(&specific, &general))
    }

    /// The sort that is both `a` and `b`, as general as possible: `Some` is the
    /// unifier, `None` is a clash (no sort is both). Unique because the hierarchy
    /// is bounded complete.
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

#[cfg(test)]
mod tests {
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
            set(&["NNP", "NNS", "N", "word"])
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
    fn a_hierarchy_that_is_not_bounded_complete_is_refused_with_the_candidates() {
        // x and y are both below p and q: unifying p with q would be a choice.
        let error = Taxonomy::from_edges(edges(&[("x", "p"), ("x", "q"), ("y", "p"), ("y", "q")]))
            .expect_err("two most general common subsorts");

        match error {
            TaxonomyError::NotBoundedComplete { a, b, candidates } => {
                assert_eq!((a.as_str(), b.as_str()), ("p", "q"));
                assert_eq!(candidates, [s("x"), s("y")]);
            }
            other => panic!("expected NotBoundedComplete, got {other}"),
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

        assert_eq!(vocabulary.len(), 3);
        assert_eq!(vocabulary.tops().len(), 3);
        assert_eq!(vocabulary.unify("cat", "cat").unwrap(), Some(s("cat")));
        assert_eq!(vocabulary.unify("cat", "sat").unwrap(), None);
        assert!(vocabulary.subsumes("cat", "cat").unwrap());
        assert!(!vocabulary.subsumes("cat", "sat").unwrap());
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
}
