//! Judgment of Existence for the sorts named by two Model marks.
//! Both terms must already be licensed in the same Form.

use super::{FormationError, SortJudgment};
use crate::collections::dataset::core::taxonomy::BOT;
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JudgmentOfExistence {
    /// The predicate determines the subject more generally.
    Positive,
    /// The determination is denied while the common genera are preserved.
    Negative {
        genera: BTreeSet<String>,
    },
    Infinite(InfiniteJudgment),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InfiniteJudgment {
    /// Only identity remains. The predicate repeats the subject.
    Positive,
    /// Even the sphere of predication fails.
    Negative {
        subject_sphere: String,
        predicate_sphere: String,
    },
}

impl SortJudgment<'_> {
    /// Ask what can be said of this sort as such, independently of any row.
    /// A proper noun is a noun. A noun alone leaves "proper" open (`None`).
    /// Use [`Self::test`] for a token bearing a supplied tag.
    pub fn judge_as(
        &self,
        predicate: &Self,
    ) -> Result<Option<JudgmentOfExistence>, FormationError> {
        use JudgmentOfExistence::{Infinite, Negative, Positive};

        if self.form != predicate.form {
            return Err(FormationError::DifferentForms);
        }
        let issues = self.form.issues();
        if !issues.is_empty() {
            return Err(FormationError::Form(issues));
        }

        if self.sort == predicate.sort {
            return Ok(Some(Infinite(InfiniteJudgment::Positive)));
        }
        if predicate.cases.contains(&self.sort) {
            return Ok(Some(Positive));
        }
        // A narrower predicate or a common subsort leaves the question open.
        if !self.cases.is_disjoint(&predicate.cases) {
            return Ok(None);
        }

        let mut genera = self
            .taxonomy
            .dag()
            .lowest_common_above(&self.sort, &predicate.sort);
        // Every sort lies under bot by construction. It supplies no specific genus.
        genera.remove(BOT);
        if !genera.is_empty() {
            return Ok(Some(Negative { genera }));
        }
        // Require two disjoint spheres declared by the Form. A flat vocabulary
        // alone gives no ground for calling the judgment infinite.
        if matches!(self.taxonomy.unify(self.sphere, predicate.sphere), Ok(None)) {
            return Ok(Some(Infinite(InfiniteJudgment::Negative {
                subject_sphere: self.sphere.into(),
                predicate_sphere: predicate.sphere.into(),
            })));
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataset::{core::taxonomy::Taxonomy, MeaningSchema, Model};

    fn grammar() -> MeaningSchema {
        let sorts = Taxonomy::from_edges(
            [
                ("ProperNoun", "Noun"),
                ("CommonNoun", "Noun"),
                ("Noun", "Word"),
                ("Red", "Colour"),
            ]
            .map(|(a, b)| (a.into(), b.into())),
        )
        .unwrap();
        MeaningSchema::new()
            .with_taxonomy(sorts)
            .sort("tag", "Word")
            .sort("colour", "Colour")
    }

    #[test]
    fn negative_retains_the_genus_and_negative_infinite_loses_it() {
        let proper = Model::of_sort("proper", grammar(), "tag", "ProperNoun").unwrap();
        let common = Model::of_sort("common", grammar(), "tag", "CommonNoun").unwrap();
        let red = Model::of_sort("red", grammar(), "colour", "Red").unwrap();
        let subject = proper.sort_judgment().unwrap();
        assert_eq!(
            subject.judge_as(&common.sort_judgment().unwrap()).unwrap(),
            Some(JudgmentOfExistence::Negative {
                genera: ["Noun".into()].into()
            })
        );
        assert_eq!(
            subject.judge_as(&red.sort_judgment().unwrap()).unwrap(),
            Some(JudgmentOfExistence::Infinite(InfiniteJudgment::Negative {
                subject_sphere: "Word".into(),
                predicate_sphere: "Colour".into(),
            }))
        );
        assert!(subject.test("Red").is_err());
        assert!(Model::of_sort("bad", grammar(), "tag", "Unknown").is_err());
    }

    #[test]
    fn classifying_a_token_differs_from_repeating_the_sort() {
        let proper = Model::of_sort("proper", grammar(), "tag", "ProperNoun").unwrap();
        let same = Model::of_sort("also_proper", grammar(), "tag", "ProperNoun").unwrap();
        let noun = Model::of_sort("noun", grammar(), "tag", "Noun").unwrap();
        let subject = proper.sort_judgment().unwrap();
        let predicate = noun.sort_judgment().unwrap();
        assert!(subject.test("ProperNoun").unwrap());
        assert_eq!(
            subject.judge_as(&same.sort_judgment().unwrap()).unwrap(),
            Some(JudgmentOfExistence::Infinite(InfiniteJudgment::Positive))
        );
        assert_eq!(
            subject.judge_as(&predicate).unwrap(),
            Some(JudgmentOfExistence::Positive)
        );
        assert_eq!(predicate.judge_as(&subject).unwrap(), None);
    }

    #[test]
    fn an_unrelated_form_is_no_ground_for_infinite_judgment() {
        let noun = Model::of_sort("noun", grammar(), "tag", "Noun").unwrap();
        let other =
            Model::of_sort("other", grammar().sort("extra", "Word"), "tag", "Noun").unwrap();
        assert_eq!(
            noun.sort_judgment()
                .unwrap()
                .judge_as(&other.sort_judgment().unwrap()),
            Err(FormationError::DifferentForms)
        );
    }

    #[test]
    fn neither_overlap_nor_an_unstructured_vocabulary_establishes_exclusion() {
        let hierarchy = Taxonomy::from_edges(
            [("Both", "A"), ("Both", "B"), ("A", "Kind"), ("B", "Kind")]
                .map(|(a, b)| (a.into(), b.into())),
        )
        .unwrap();
        let flat = Taxonomy::flat(["A".into(), "B".into()]);
        for (sorts, limit) in [(hierarchy, "Kind"), (flat, BOT)] {
            let form = MeaningSchema::new()
                .with_taxonomy(sorts)
                .sort("kind", limit);
            let a = Model::of_sort("a", form.clone(), "kind", "A").unwrap();
            let b = Model::of_sort("b", form, "kind", "B").unwrap();
            assert_eq!(
                a.sort_judgment()
                    .unwrap()
                    .judge_as(&b.sort_judgment().unwrap())
                    .unwrap(),
                None
            );
        }
    }
}
