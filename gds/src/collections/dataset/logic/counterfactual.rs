//! Counterfactual judgment in a finite, centered sphere model.
//!
//! The caller supplies the world valuations and their relative closeness to
//! the actual world. Cumulative unions of the ranks are the spheres.

use std::collections::{BTreeMap, BTreeSet};

use thiserror::Error;

use super::Logic;
use crate::ml::nlp::sem::evaluate::{Assignment, Denotation, EvalError, Model, Valuation};
use crate::ml::nlp::sem::logic::Expression;

/// A named world with Boolean values for the propositional atoms under study.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CounterfactualWorld {
    pub id: String,
    pub atoms: BTreeMap<String, bool>,
}

/// One closest antecedent-world and the consequent's value there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CounterfactualWitness {
    pub world: String,
    pub consequent_holds: bool,
}

/// A judgment of `antecedent □→ consequent` at the named actual world.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CounterfactualJudgment {
    pub actual_world: String,
    pub antecedent: Expression,
    pub consequent: Expression,
    /// Zero is the actual world. `None` means no supplied world satisfies the antecedent.
    pub closest_rank: Option<usize>,
    pub witnesses: Vec<CounterfactualWitness>,
}

impl CounterfactualJudgment {
    /// True when every closest antecedent-world satisfies the consequent,
    /// including vacuous truth when the antecedent has no world in the model.
    pub fn holds(&self) -> bool {
        self.witnesses
            .iter()
            .all(|witness| witness.consequent_holds)
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum CounterfactualError {
    #[error("expected a propositional formula, found `{0}`")]
    NotPropositional(Expression),
    #[error("duplicate counterfactual world `{0}`")]
    DuplicateWorld(String),
    #[error("counterfactual world `{world}` has no value for `{atom}`")]
    MissingAtom { world: String, atom: String },
    #[error(transparent)]
    Evaluation(#[from] EvalError),
}

impl Logic {
    /// Judge a single counterfactual with two ordinary propositional operands.
    /// `alternative_ranks` lists equally close worlds in each rank, from nearest
    /// to farthest. The actual world is always alone at rank zero.
    pub fn judge_counterfactual(
        &self,
        antecedent: &Expression,
        consequent: &Expression,
        actual: &CounterfactualWorld,
        alternative_ranks: &[&[CounterfactualWorld]],
    ) -> Result<CounterfactualJudgment, CounterfactualError> {
        let mut atoms = BTreeSet::new();
        collect_atoms(antecedent, &mut atoms)?;
        collect_atoms(consequent, &mut atoms)?;

        let ranks =
            std::iter::once(std::slice::from_ref(actual)).chain(alternative_ranks.iter().copied());
        let mut world_ids = BTreeSet::new();
        for world in ranks.clone().flatten() {
            if !world_ids.insert(world.id.as_str()) {
                return Err(CounterfactualError::DuplicateWorld(world.id.clone()));
            }
            for &atom in &atoms {
                if !world.atoms.contains_key(atom) {
                    return Err(CounterfactualError::MissingAtom {
                        world: world.id.clone(),
                        atom: atom.into(),
                    });
                }
            }
        }

        let mut judgment = CounterfactualJudgment {
            actual_world: actual.id.clone(),
            antecedent: antecedent.clone(),
            consequent: consequent.clone(),
            closest_rank: None,
            witnesses: Vec::new(),
        };
        let assignment = Assignment::new(BTreeSet::new());
        for (rank, worlds) in ranks.enumerate() {
            for world in worlds {
                let valuation = Valuation::from_pairs(
                    atoms
                        .iter()
                        .map(|&atom| (atom.into(), Denotation::Boolean(world.atoms[atom]))),
                );
                // This reuses the existing classical connective clauses with Boolean atoms only.
                let model = Model::new(BTreeSet::new(), valuation)?;
                if truth(&model, antecedent, &assignment)? {
                    judgment.witnesses.push(CounterfactualWitness {
                        world: world.id.clone(),
                        consequent_holds: truth(&model, consequent, &assignment)?,
                    });
                }
            }
            if !judgment.witnesses.is_empty() {
                judgment.closest_rank = Some(rank);
                break;
            }
        }
        Ok(judgment)
    }
}

fn collect_atoms<'a>(
    expression: &'a Expression,
    atoms: &mut BTreeSet<&'a str>,
) -> Result<(), CounterfactualError> {
    match expression {
        // The shared parser classifies some propositional names as FOL variables.
        Expression::Variable(variable) => {
            atoms.insert(variable.name());
        }
        Expression::Constant(name) => {
            atoms.insert(name);
        }
        Expression::Negated(body) => collect_atoms(body, atoms)?,
        Expression::And(left, right)
        | Expression::Or(left, right)
        | Expression::Imp(left, right)
        | Expression::Iff(left, right) => {
            collect_atoms(left, atoms)?;
            collect_atoms(right, atoms)?;
        }
        _ => return Err(CounterfactualError::NotPropositional(expression.clone())),
    }
    Ok(())
}

fn truth(
    model: &Model,
    expression: &Expression,
    assignment: &Assignment,
) -> Result<bool, EvalError> {
    model
        .satisfy(expression, assignment)?
        .as_bool()
        .ok_or_else(|| {
            EvalError::NotApplicable(format!("expected Boolean value for `{expression}`"))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ml::nlp::sem::logic::parse;

    fn world(id: &str, condition: bool, fact: bool) -> CounterfactualWorld {
        CounterfactualWorld {
            id: id.into(),
            atoms: [("Condition".into(), condition), ("Fact".into(), fact)].into(),
        }
    }

    fn absence_judgment(
        actual: &CounterfactualWorld,
        ranks: &[&[CounterfactualWorld]],
    ) -> Result<CounterfactualJudgment, CounterfactualError> {
        Logic::admit_all(Vec::new(), None)
            .unwrap()
            .logic
            .judge_counterfactual(
                &parse("-Condition").unwrap(),
                &parse("-Fact").unwrap(),
                actual,
                ranks,
            )
    }

    #[test]
    fn absence_of_the_condition_is_judged_at_the_nearest_alternatives() {
        let actual = world("actual", true, true);
        let nearest = [world("no-condition", false, false)];
        let farther = [world("independent-fact", false, true)];
        let judgment = absence_judgment(&actual, &[&nearest, &farther]).unwrap();

        assert!(judgment.holds());
        assert_eq!(judgment.closest_rank, Some(1));
        assert_eq!(judgment.witnesses[0].world, "no-condition");
    }

    #[test]
    fn an_equally_close_counterexample_defeats_the_judgment() {
        let actual = world("actual", true, true);
        let nearest = [
            world("no-condition", false, false),
            world("irrelevant", true, true),
            world("independent-fact", false, true),
        ];
        let judgment = absence_judgment(&actual, &[&nearest]).unwrap();

        assert!(!judgment.holds());
        assert_eq!(judgment.witnesses.len(), 2);
        assert_eq!(judgment.witnesses[1].world, "independent-fact");
        assert!(!judgment.witnesses[1].consequent_holds);
    }

    #[test]
    fn an_actual_antecedent_and_an_impossible_antecedent_are_distinct() {
        let actual = world("actual", false, true);
        let nearest = [world("no-condition", false, false)];
        let judgment = absence_judgment(&actual, &[&nearest]).unwrap();
        assert_eq!(judgment.closest_rank, Some(0));
        assert!(!judgment.holds());

        let judgment = absence_judgment(&world("actual", true, true), &[]).unwrap();
        assert_eq!(judgment.closest_rank, None);
        assert!(judgment.witnesses.is_empty());
        assert!(judgment.holds());
    }

    #[test]
    fn incomplete_valuations_are_refused_even_when_the_antecedent_is_false() {
        let mut actual = world("actual", true, true);
        actual.atoms.remove("Fact");
        assert_eq!(
            absence_judgment(&actual, &[]),
            Err(CounterfactualError::MissingAtom {
                world: "actual".into(),
                atom: "Fact".into(),
            })
        );
    }
}
