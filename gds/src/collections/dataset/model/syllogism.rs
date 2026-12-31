//! Syllogism draws consequences from judgments under one Form.
//!
//! Agreement mediates between two paths. If one says proper noun and
//! another says plural noun, their common subsort can determine both as
//! proper plural noun. Reflection follows the same hierarchy upward from
//! a particular value to the sorts warranted by the Form.

use super::concept::{holds_sort, Meaning, MeaningSchema};
use super::judgment::{
    determined_at, normalized_struct, Inappropriate, RealizedMeanings, Relation,
};
use super::Model;
use crate::collections::dataset::core::frame::{Syllogism, Synthesis};
use crate::collections::dataset::core::taxonomy::Taxonomy;
use crate::collections::dataset::feature::{unify_featstruct, FeatDict, FeatStruct, FeatValue};
use std::collections::BTreeSet;

impl<'s, 'p: 's> Syllogism<'s, 'p> for Model {
    type Mediation = &'p str;
    type Conclusion = BTreeSet<String>;
    type InferenceError = String;

    /// Which sorts follow from the determination at this licensed path?
    fn infer(
        premise: Self::Standing,
        mediation: Self::Mediation,
    ) -> Result<Synthesis<'s, 'p, Self>, Self::InferenceError> {
        let meaning = premise
            .at(mediation)
            .ok_or_else(|| format!("unlicensed path `{mediation}`"))?;
        if !matches!(meaning.licensed, Meaning::Sort(_)) {
            return Err(format!("no sort licensed at `{mediation}`"));
        }
        let conclusion = meaning.sorts;
        Ok(Synthesis::new(premise, mediation, conclusion))
    }
}

impl MeaningSchema {
    /// The doing: apply the relations to `mark`, so meaning flows along them. Where
    /// one of two agreeing paths is specified and the other is not, the other takes
    /// its meaning; where both are specified they take their unification. Reentrancy
    /// in `mark` is read as agreement and expanded into copies. Refuses a mark that
    /// is not appropriate, since a doing on an ill-formed being has no meaning.
    pub fn propagate(&self, mark: &FeatStruct) -> Result<FeatStruct, Vec<Inappropriate>> {
        let violations = self.check(mark);
        if !violations.is_empty() {
            return Err(violations);
        }
        let mut current = normalized_struct(mark);
        // Agreement can travel one link per pass in reverse declaration order.
        // Each successful update fills an open path or specializes its value.
        loop {
            let mut changed = false;
            for relation in self.relations() {
                let Relation::Agree { left, right } = relation;
                let merged = match (
                    determined_at(&current, left),
                    determined_at(&current, right),
                ) {
                    (Some(a), Some(b)) if a == b => continue,
                    (Some(a), Some(b)) => self.merge_at(left, a, b),
                    (Some(value), None) | (None, Some(value)) => Some(value.clone()),
                    (None, None) => None,
                };
                let Some(value) = merged else { continue };
                for path in [left, right] {
                    if determined_at(&current, path) != Some(&value) {
                        if !set_path(&mut current, path, value.clone()) {
                            return Err(vec![Inappropriate::ExpectedNode { path: path.clone() }]);
                        }
                        changed = true;
                    }
                }
            }
            // A shared value or a chain of agreements can disclose a conflict
            // that was invisible on the partial mark.
            let violations = self.check(&current);
            if !violations.is_empty() {
                return Err(violations);
            }
            if !changed {
                return Ok(current);
            }
        }
    }

    /// The meeting of two agreeing paths' values: for sorts, the sort that is both.
    pub(super) fn merge_at(&self, path: &str, a: &FeatValue, b: &FeatValue) -> Option<FeatValue> {
        match (self.meaning_at(path), a, b) {
            (Some(Meaning::Sort(_)), FeatValue::Text(x), FeatValue::Text(y)) => self
                .taxonomy()?
                .unify(x, y)
                .ok()
                .flatten()
                .map(FeatValue::Text),
            _ => merge(a, b),
        }
    }

    /// Unify two marks under the Form. NLTK's unifier compares atoms for equality, which
    /// is wrong for sorts: `NN` and `N` are not in conflict, `N` is simply more general.
    /// So at each [`Meaning::Sort`] the two values are first brought to the sort that
    /// is both (the Taxonomy's unifier; none is a clash), and then NLTK's unification
    /// does the rest, structure sharing included. `None` when the marks contradict.
    pub fn unify_marks(&self, left: &FeatStruct, right: &FeatStruct) -> Option<FeatStruct> {
        let (mut left, mut right) = (left.clone(), right.clone());
        if let Some(taxonomy) = self.taxonomy() {
            if !self.align_sorts(taxonomy, &mut left, &mut right) {
                return None;
            }
        }
        unify_featstruct(&left, &right, None)
    }

    /// Set each sort-valued leaf, in both marks, to the sort that is both; false if
    /// some pair has none.
    fn align_sorts(
        &self,
        taxonomy: &Taxonomy,
        left: &mut FeatStruct,
        right: &mut FeatStruct,
    ) -> bool {
        let (FeatStruct::Dict(left), FeatStruct::Dict(right)) = (left, right) else {
            return true;
        };
        for (attribute, meaning) in self.entries() {
            match meaning {
                Meaning::Sort(_) => {
                    if let (Some(FeatValue::Text(x)), Some(FeatValue::Text(y))) =
                        (left.get(attribute), right.get(attribute))
                    {
                        let Ok(Some(both)) = taxonomy.unify(x, y) else {
                            return false;
                        };
                        left.insert(attribute.clone(), FeatValue::Text(both.clone()));
                        right.insert(attribute.clone(), FeatValue::Text(both));
                    }
                }
                Meaning::Node(inner) => {
                    if let (
                        Some(FeatValue::Struct(left_inner)),
                        Some(FeatValue::Struct(right_inner)),
                    ) = (left.get_mut(attribute), right.get_mut(attribute))
                    {
                        if !inner.align_sorts(taxonomy, left_inner, right_inner) {
                            return false;
                        }
                    }
                }
                _ => {}
            }
        }
        true
    }

    /// Hierarchical reflection of the Valuation: the sorts `attribute` realizes, and every
    /// sort above them up to the sort the Form licenses there. Where the Valuation says
    /// `NNP` and `NNS`, the Form's reflection also says `N`: the meaning at each level
    /// of the hierarchy that the data supports. `None` if `attribute` is not a sort
    /// attribute or the frame has no column for it.
    pub fn reflect(
        &self,
        realized: &RealizedMeanings,
        attribute: &str,
    ) -> Option<BTreeSet<String>> {
        let Some(Meaning::Sort(licensed)) = self.entries().get(attribute) else {
            return None;
        };
        self.taxonomy()?;
        let mut reflected = BTreeSet::new();
        for value in realized.values(attribute)? {
            self.include_sorts(licensed, value, &mut reflected);
        }
        Some(reflected)
    }

    pub(super) fn include_sorts(&self, licensed: &str, value: &str, into: &mut BTreeSet<String>) {
        let Some(taxonomy) = self.taxonomy() else {
            return;
        };
        if !holds_sort(Some(taxonomy), licensed, value) {
            return;
        }
        into.insert(value.to_owned());
        if let Ok(ancestors) = taxonomy.ancestors(value) {
            into.extend(
                ancestors
                    .into_iter()
                    .filter(|s| holds_sort(Some(taxonomy), licensed, s)),
            );
        }
    }
}

/// Unify two marks the way the Model's Form says: by its type hierarchy where it has
/// one ([`MeaningSchema::unify_marks`]), by NLTK's unifier alone where it does not.
/// Every place that folds marks into an essence goes through this.
pub fn unify_under(
    schema: Option<&MeaningSchema>,
    left: &FeatStruct,
    right: &FeatStruct,
) -> Option<FeatStruct> {
    match schema.filter(|schema| schema.taxonomy().is_some()) {
        Some(schema) => schema.unify_marks(left, right),
        None => unify_featstruct(left, right, None),
    }
}

fn merge(a: &FeatValue, b: &FeatValue) -> Option<FeatValue> {
    match (a, b) {
        (FeatValue::Struct(x), FeatValue::Struct(y)) => {
            unify_featstruct(x, y, None).map(FeatValue::Struct)
        }
        _ => (a == b).then(|| a.clone()),
    }
}

/// Set `value` at the dotted `path`, creating the nodes on the way.
fn set_path(mark: &mut FeatStruct, path: &str, value: FeatValue) -> bool {
    let FeatStruct::Dict(dict) = mark else {
        return false;
    };
    let segments: Vec<&str> = path.split('.').collect();
    let Some((last, nodes)) = segments.split_last() else {
        return false;
    };
    let mut current = dict;
    for segment in nodes {
        let entry = current
            .entry((*segment).to_string())
            .or_insert_with(|| FeatValue::Struct(FeatStruct::Dict(FeatDict::new())));
        if matches!(
            entry,
            FeatValue::Variable(_) | FeatValue::Null | FeatValue::Empty
        ) {
            *entry = FeatValue::Struct(FeatStruct::Dict(FeatDict::new()));
        }
        let FeatValue::Struct(FeatStruct::Dict(next)) = entry else {
            return false;
        };
        current = next;
    }
    current.insert((*last).to_string(), value);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataset::feature::Feature;
    use crate::collections::dataset::model::concept::fixtures::{
        agreeing, hierarchical, mark, tags,
    };
    use crate::collections::dataset::model::{FormationError, ModelSpec};
    use crate::collections::dataset::plan::{JudgmentInput, Modality};

    #[test]
    fn relating_is_a_doing_it_propagates_meaning_along_the_relation() {
        let schema = agreeing();
        let done = |text: &str| schema.propagate(&mark(text)).expect("propagated");

        // One side specified: the other takes its meaning, in either direction.
        assert_eq!(
            done("[subj=[agr=[num='sg']]]"),
            mark("[subj=[agr=[num='sg']], agr=[num='sg']]")
        );
        assert_eq!(
            done("[agr=[num='pl']]"),
            mark("[subj=[agr=[num='pl']], agr=[num='pl']]")
        );
        // An unbound meaning is determined by the side that has one.
        assert_eq!(
            done("[subj=[agr=[num=?n]], agr=[num='pl']]"),
            mark("[subj=[agr=[num='pl']], agr=[num='pl']]")
        );
        // Reentrancy is read as agreement and expanded.
        assert_eq!(
            done("[subj=[agr=(1)[num='sg']], agr->(1)]"),
            mark("[subj=[agr=[num='sg']], agr=[num='sg']]")
        );
        // Doing is idempotent, and its result is itself appropriate.
        let once = done("[subj=[agr=[num='sg']]]");
        assert_eq!(schema.propagate(&once).expect("again"), once);
        assert!(schema.admits(&once));
    }

    #[test]
    fn a_doing_on_an_ill_formed_being_has_no_meaning() {
        let schema = agreeing();

        let refused = schema
            .propagate(&mark("[subj=[agr=[num='sg']], agr=[num='pl']]"))
            .expect_err("the two cannot agree");

        assert_eq!(
            refused,
            [Inappropriate::Disagree {
                left: "subj.agr".into(),
                right: "agr".into()
            }]
        );
        assert!(schema.propagate(&mark("[tense='past']")).is_err());
    }

    fn box_1(
        schema: Option<&MeaningSchema>,
        marks: &[(&str, &str)],
    ) -> Vec<(String, Modality, Option<FeatStruct>)> {
        use crate::collections::dataset::plan::prep::prepare_model_in;
        let feature = |name: &str| Feature::empty().named(name);
        let spec = ModelSpec::features("experiment.pos");
        let essence = prepare_model_in(
            spec,
            None,
            marks
                .iter()
                .map(|(name, text)| JudgmentInput::optional(feature(name), mark(text)))
                .collect(),
            None,
            schema,
        )
        .expect("prepared");
        // Report each feature's modality and the essence after the last one.
        let last = essence.accumulated.clone();
        essence
            .features
            .iter()
            .map(|marked| {
                (
                    marked.feature.name().unwrap().to_string(),
                    marked.modality,
                    last.clone(),
                )
            })
            .collect()
    }

    #[test]
    fn box_1_refines_entails_and_contradicts_by_the_hierarchy() {
        let schema = hierarchical();
        let marks = [
            ("noun", "[pos='N']"),
            ("proper", "[pos='NNP']"), // below N: refines the essence to NNP
            ("plural", "[pos='NNS']"), // NNP and NNS unify to NNPS: refines again
            ("again", "[pos='N']"),    // N is above NNPS: already entailed
            ("verb", "[pos='V']"),     // no sort is both a noun and a verb: contradiction
        ];

        let typed = box_1(Some(&schema), &marks);
        let modality = |name: &str| typed.iter().find(|(n, _, _)| n == name).unwrap().1;

        // Optional marks that extend the essence are Contingent; one that adds nothing is Necessary.
        assert_eq!(modality("noun"), Modality::Contingent);
        assert_eq!(modality("proper"), Modality::Contingent);
        assert_eq!(modality("plural"), Modality::Contingent);
        assert_eq!(modality("again"), Modality::Necessary);
        assert_eq!(modality("verb"), Modality::Impossible);
        // The essence ends as the most specific sort the consistent marks reach.
        assert_eq!(typed[0].2, Some(mark("[pos='NNPS']")));
    }

    #[test]
    fn without_the_hierarchy_the_same_marks_all_clash() {
        // NLTK's unifier alone: N and NNP are different atoms.
        let flat = MeaningSchema::new().atoms("pos", ["N", "NNP", "NNS", "NNPS", "V"]);
        let marks = [("noun", "[pos='N']"), ("proper", "[pos='NNP']")];

        let blind = box_1(Some(&flat), &marks);

        assert_eq!(blind[0].1, Modality::Contingent);
        assert_eq!(blind[1].1, Modality::Impossible);
    }

    #[test]
    fn marks_at_different_levels_unify_through_nested_nodes_and_keep_sharing() {
        let schema = hierarchical();

        let unified = schema
            .unify_marks(
                &mark("[head=[pos='N'], pos=?x]"),
                &mark("[head=[pos='NNS'], proper=True]"),
            )
            .expect("consistent");

        assert_eq!(unified, mark("[head=[pos='NNS'], pos=?x, proper=True]"));
        assert!(schema
            .unify_marks(&mark("[head=[pos='NNP']]"), &mark("[head=[pos='NN']]"))
            .is_none());
    }

    #[test]
    fn agreement_reaches_the_end_of_a_reverse_chain_and_checks_new_conflicts() {
        let mut form = MeaningSchema::new().flag("p0");
        for i in 1..=12 {
            form = form
                .flag(&format!("p{i}"))
                .agree(&format!("p{}", i - 1), &format!("p{i}"));
        }
        let partial = mark("[p12=True]");
        let typed = form.discriminate(&partial).unwrap();
        let first = typed.at("p0").unwrap();
        assert_eq!(first.stated, None);
        assert_eq!(first.determined, Some(&FeatValue::Bool(true)));
        assert_eq!(
            form.propagate(typed.determined()).unwrap(),
            *typed.determined()
        );

        let conflict = mark("[p0=False, p12=True]");
        assert!(matches!(
            form.discriminate(&conflict),
            Err(FormationError::Mark(grounds)) if matches!(grounds.as_slice(), [Inappropriate::Disagree { .. }])
        ));
    }

    #[test]
    fn agreement_between_sort_paths_meets_their_sorts() {
        let schema = MeaningSchema::new()
            .with_taxonomy(tags())
            .sort("left", "N")
            .sort("right", "N")
            .agree("left", "right");
        assert!(schema.issues().is_empty());

        // NNP and NNS agree (they meet at NNPS); NNP and NN do not.
        assert!(schema.check(&mark("[left='NNP', right='NNS']")).is_empty());
        assert_eq!(
            schema.check(&mark("[left='NNP', right='NN']")),
            [Inappropriate::Disagree {
                left: "left".into(),
                right: "right".into()
            }]
        );
        // the doing: where only one is specified the other takes it; both, their meeting
        let flowed = schema
            .propagate(&mark("[left='NNP', right='NNS']"))
            .expect("appropriate");
        assert_eq!(flowed, mark("[left='NNPS', right='NNPS']"));

        use crate::collections::dataset::Judgment;
        let stated = mark("[left='NNP', right='NNS']");
        let formed = Model::judge(&stated, &schema).unwrap();
        let result = Model::infer(formed, "left").unwrap();
        assert_eq!(result.premise().mark(), &stated);
        assert_eq!(result.premise().determined(), &flowed);
        assert_eq!(
            result.conclusion(),
            &["N", "NNP", "NNS", "NNPS"].map(String::from).into()
        );
        assert!(Model::infer(result.into_parts().0, "outside").is_err());
    }

    #[test]
    fn the_valuation_is_checked_by_the_hierarchy_and_reflected_up_it() {
        let schema = MeaningSchema::new()
            .with_taxonomy(tags())
            .sort("pos", "word");

        let realized = schema.realized_from(|attribute| {
            (attribute == "pos").then(|| {
                ["NN", "NNP", "VB", "purple"]
                    .map(String::from)
                    .into_iter()
                    .collect()
            })
        });

        // `purple` is no sort of the Taxonomy: the Valuation fails the Form there only.
        assert_eq!(
            schema.violations_of(&realized),
            [Inappropriate::OutsideMeaning {
                path: "pos".into(),
                value: "purple".into()
            }]
        );
        // Reflection: what the data supports at every level, up to the licensed sort.
        assert_eq!(
            schema.reflect(&realized, "pos"),
            Some(BTreeSet::from(
                ["NN", "NNP", "VB", "N", "V", "word"].map(String::from)
            ))
        );
        // Not a sort attribute: nothing to reflect.
        assert_eq!(
            MeaningSchema::new()
                .flag("proper")
                .reflect(&realized, "proper"),
            None
        );
    }
}
