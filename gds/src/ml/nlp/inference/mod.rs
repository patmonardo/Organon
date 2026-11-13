//! First-order logic inference — port of `nltk/inference/`.
//!
//! Self-contained: no external dependencies on Prover9, Mace4, etc.
//! NLTK's `prover9.py` and `mace.py` are subprocess wrappers and are
//! intentionally **not** ported here.
//!
//! Currently provides:
//! - [`api`] — abstract `Prover` and `ModelBuilder` traits (mirrors
//!   `nltk/inference/api.py`).
//! - [`tableau`] — native first-order semantic-tableau prover (port of
//!   `nltk/inference/tableau.py`).
//! - [`resolution`] — native first-order resolution prover (port of
//!   `nltk/inference/resolution.py`). Implements the same `Prover`
//!   trait so it can be swapped under [`api::ProverCommand`].
//!
//! Planned slices: `nonmonotonic`.

pub mod api;
pub mod resolution;
pub mod tableau;

#[cfg(test)]
mod soundness {
    //! Known non-theorems must not be proved, by either prover. A prover that proves them is unsound,
    //! and its "proofs" would be worse than none: the resolution prover was unsound until a Skolem
    //! witness with no universal in scope stopped being an individual variable (`sem/skolemize.rs`).
    //! "Not proved" is allowed to be a give-up; "proved" is not allowed.

    use super::api::Prover;
    use super::resolution::ResolutionProver;
    use super::tableau::TableauProver;
    use crate::ml::nlp::sem::logic::parse;

    /// (premises, goal): none of these follows.
    const NON_THEOREMS: &[(&[&str], &str)] = &[
        (&[], "P(tok_a)"),
        (&[], "all x.(P(x) -> Q(x))"),
        (&["P(tok_a)"], "all x.P(x)"),
        (&["P(tok_a)"], "all x.(Q(x) -> P(x))"),
        (&["all x.(P(x) -> Q(x))"], "all x.(Q(x) -> P(x))"),
        (&["all x.(P(x) -> Q(x))", "Q(tok_a)"], "P(tok_a)"),
        (&["all x.(P(x) -> Q(x))"], "exists x.P(x)"),
        (&["exists x.P(x)"], "all x.P(x)"),
        (&["exists x.P(x)"], "P(tok_a)"),
        (&["exists x.P(x)", "exists x.Q(x)"], "exists x.(P(x) & Q(x))"),
        (&["P(tok_a)", "Q(tok_b)"], "exists x.(P(x) & Q(x))"),
        (&["all x.exists y.R(x,y)"], "exists y.all x.R(x,y)"),
        (&["all x.(NN(x) -> N(x))", "NN(tok_a)"], "all x.(word(x) -> N(x))"),
        // Skolem functions must not be shared across universals: the witness for each x is its own.
        (&["all x.exists y.R(x,y)"], "exists y.R(y,y)"),
        (&["all x.exists y.R(x,y)", "all x.exists y.R(y,x)"], "exists y.all x.(R(x,y) & R(y,x))"),
        (&["exists x.P(x)", "all x.(Q(x) -> P(x))"], "exists x.Q(x)"),
    ];

    /// (premises, goal): each follows.
    const THEOREMS: &[(&[&str], &str)] = &[
        (&["P(tok_a)", "all x.(P(x) -> Q(x))"], "Q(tok_a)"),
        (&["all x.P(x)"], "P(tok_a)"),
        (&["P(tok_a)"], "exists x.P(x)"),
        (&["exists y.all x.R(x,y)"], "all x.exists y.R(x,y)"),
        (&["all x.(NN(x) -> N(x))", "NN(tok_a)"], "N(tok_a)"),
        (&["exists x.P(x)", "all x.(P(x) -> Q(x))"], "exists x.Q(x)"),
        (&["all x.(P(x) -> Q(x))", "all x.(Q(x) -> R(x))"], "all x.(P(x) -> R(x))"),
    ];

    fn run(prover: &dyn Prover, premises: &[&str], goal: &str) -> bool {
        let premises: Vec<_> = premises.iter().map(|p| parse(p).expect(p)).collect();
        let goal = parse(goal).expect(goal);
        prover
            .prove(Some(&goal), &premises, false)
            .expect("an attempt")
            .proved
    }

    #[test]
    fn resolution_proves_no_non_theorem() {
        for (premises, goal) in NON_THEOREMS {
            assert!(
                !run(&ResolutionProver::new(), premises, goal),
                "unsound: resolution proved {premises:?} |- {goal}"
            );
        }
    }

    #[test]
    fn the_tableau_proves_no_non_theorem() {
        for (premises, goal) in NON_THEOREMS {
            assert!(
                !run(&TableauProver::new(), premises, goal),
                "unsound: the tableau proved {premises:?} |- {goal}"
            );
        }
    }

    #[test]
    fn both_provers_still_prove_the_theorems() {
        for (premises, goal) in THEOREMS {
            assert!(
                run(&ResolutionProver::new(), premises, goal),
                "resolution failed to prove {premises:?} |- {goal}"
            );
            assert!(
                run(&TableauProver::new(), premises, goal),
                "the tableau failed to prove {premises:?} |- {goal}"
            );
        }
    }
}
