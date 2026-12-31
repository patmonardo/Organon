//! Plan's Judgment of Necessity under a Model's Form.
//!
//! The categorical ground survives projection. The hypothetical needs
//! the actual premise and conclusion columns. The disjunctive concerns
//! every declared species, including those absent from the sample.

use crate::collections::dataframe::pl::BooleanChunked;
use crate::collections::dataset::{
    core::frame::Judgment,
    feature::{Feature, FeatureReflection},
    meta_frame::{InferenceRecord, MetaFrameMaterialization},
    model::Meaning,
};
use std::collections::BTreeSet;

/// A view of the inferences resolved in one stage of this Plan.
#[derive(Debug)]
pub struct PlanNecessity<'a> {
    stage: &'a MetaFrameMaterialization,
}

impl MetaFrameMaterialization {
    /// Inspect the current stage. Earlier stages can have different Forms.
    pub fn plan_necessity(&self) -> PlanNecessity<'_> {
        PlanNecessity { stage: self }
    }
}

impl<'a> PlanNecessity<'a> {
    /// Which inclusion warranted this output? Plan checked subsumption
    /// before lowering the step, independently of any positive occurrence.
    pub fn categorical(&self, output: &str) -> Result<&'a InferenceRecord, String> {
        let stage = self.stage.history().last().ok_or("no materialized stage")?;
        let rule = stage
            .inferences
            .iter()
            .find(|r| r.output == output)
            .ok_or_else(|| format!("no subsort inference for `{output}` in this stage"))?;
        let frame = self.stage.meta_frame();
        let form = frame.schema().ok_or("missing Model Form")?;
        if !matches!(form.entries().get(&rule.attribute), Some(Meaning::Sort(_))) {
            return Err(format!(
                "the Form does not license a sort on `{}`",
                rule.attribute
            ));
        }
        frame
            .discriminate(&rule.premise)
            .map_err(|e| e.to_string())?;
        Ok(rule)
    }

    /// If the premise holds, the general sort follows. Check the actual
    /// result against the witnessed premise over the final appearance.
    pub fn hypothetical(&self, output: &str) -> Result<HypotheticalJudgment<'a>, String> {
        let rule = self.categorical(output)?;
        let premise = Feature::judge(self.stage, &rule.premise)?;
        self.verify_conclusion(rule, premise)
    }

    pub(in crate::collections::dataset::plan) fn verify_conclusion(
        &self,
        rule: &'a InferenceRecord,
        premise: FeatureReflection<'a>,
    ) -> Result<HypotheticalJudgment<'a>, String> {
        let output = &rule.output;
        let df = self.stage.appearance().table().dataframe();
        let conclusions = df
            .column(output)
            .and_then(|column| column.bool())
            .map_err(|_| format!("the appearance has no Boolean conclusion `{output}`"))?;
        for row in 0..df.height() {
            let expected = premise.singular(row)?.filter(|holds| *holds);
            if conclusions.get(row) != expected {
                return Err(format!(
                    "row {row}: `{output}` disagrees with the ground `{}`",
                    rule.premise
                ));
            }
        }
        Ok(HypotheticalJudgment {
            rule,
            premise,
            conclusions,
        })
    }

    /// Do the named branches divide a common genus in the same respect?
    /// Count a shared subsort even when no observed row bears that tag.
    pub fn disjunctive(&self, outputs: &[&str]) -> Result<SortDivision<'a>, String> {
        let [first, _, ..] = outputs else {
            return Err("a division needs at least two inference outputs".into());
        };
        let first = self.categorical(first)?;
        let taxonomy = self.stage.admitted_row_judgment(&first.premise)?.taxonomy;
        let genus = first.general_sort.as_str();
        let mut uncovered = taxonomy.descendants(genus).map_err(|e| e.to_string())?;
        let mut overlap = BTreeSet::new();
        let mut branches = Vec::with_capacity(outputs.len());
        for output in outputs {
            let branch = self.categorical(output)?;
            if branch.attribute != first.attribute || branch.general_sort != genus {
                return Err(format!(
                    "division requires one attribute and genus, expected `{}={genus}`",
                    first.attribute
                ));
            }
            if branch.specific_sort == genus {
                return Err(format!("the genus `{genus}` cannot be its own species"));
            }
            for sort in taxonomy.cases(&branch.specific_sort) {
                if !uncovered.remove(&sort) {
                    overlap.insert(sort);
                }
            }
            branches.push(branch);
        }
        Ok(SortDivision {
            genus,
            branches,
            uncovered,
            overlap,
        })
    }
}

/// A checked conditional with the Feature's original warrant and scope.
#[derive(Debug)]
pub struct HypotheticalJudgment<'a> {
    pub rule: &'a InferenceRecord,
    pub premise: FeatureReflection<'a>,
    conclusions: &'a BooleanChunked,
}

impl HypotheticalJudgment<'_> {
    /// A false or absent premise leaves the conclusion open on this route.
    pub fn conclusion(&self, row: usize) -> Result<Option<bool>, String> {
        if row >= self.conclusions.len() {
            return Err(format!("no row {row} in this appearance"));
        }
        Ok(self.conclusions.get(row))
    }
}

/// Coverage and exclusion among all proper subsorts of the genus.
/// A value tagged only with the genus itself gives no choice of species.
#[derive(Debug)]
pub struct SortDivision<'a> {
    pub genus: &'a str,
    pub branches: Vec<&'a InferenceRecord>,
    pub uncovered: BTreeSet<String>,
    pub overlap: BTreeSet<String>,
}

impl SortDivision<'_> {
    pub fn partitions_species(&self) -> bool {
        self.uncovered.is_empty() && self.overlap.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use crate::collections::dataset::{
        core::taxonomy::Taxonomy,
        meta_frame::{MetaFrame, MetaFrameMaterialization},
        MeaningSchema, Model, ModelSpec, Plan, Table,
    };

    fn grammar(
        extra: &[(&str, &str)],
        finish: impl FnOnce(Plan) -> Plan,
    ) -> MetaFrameMaterialization {
        let taxonomy = Taxonomy::from_edges(
            [
                ("Proper", "Noun"),
                ("Common", "Noun"),
                ("Noun", "Word"),
                ("Verb", "Word"),
            ]
            .into_iter()
            .chain(extra.iter().copied())
            .map(|(a, b)| (a.to_owned(), b.to_owned())),
        )
        .unwrap();
        let form = MeaningSchema::new()
            .with_taxonomy(taxonomy)
            .sort("tag", "Word")
            .sort("other", "Word");
        let predicate = |name, attribute, sort| {
            Model::of_sort(name, form.clone(), attribute, sort)
                .unwrap()
                .as_feature(name)
                .unwrap()
        };
        let features = vec![
            predicate("is_proper", "tag", "Proper"),
            predicate("is_common", "tag", "Common"),
            predicate("is_noun", "tag", "Noun"),
            predicate("other_common", "other", "Common"),
        ];
        let plan = Plan::from_var("tokens")
            .infer_subsort("is_proper", "Noun", "via_proper")
            .infer_subsort("is_common", "Noun", "via_common")
            .infer_subsort("is_noun", "Noun", "via_genus")
            .infer_subsort("is_proper", "Word", "via_word")
            .infer_subsort("other_common", "Noun", "via_other");
        let input = Table::new("tokens")
            .opt_text(
                "tag",
                vec![Some("Proper".into()), Some("Noun".into()), None],
            )
            .text("other", ["Verb", "Verb", "Verb"])
            .build_base()
            .unwrap();
        MetaFrame::build(ModelSpec::features("grammar"), None, features, finish(plan))
            .unwrap()
            .with_schema(form)
            .process(&input)
            .unwrap()
    }

    #[test]
    fn combining_witnesses_preserves_open_rows_and_the_bare_genus() {
        use crate::collections::dataset::{Feature, Judgment, SetOperation::*, Syllogism};
        let stage = grammar(&[], |plan| plan);
        let combine = |op| {
            let noun = Feature::judge(&stage, "is_noun").unwrap();
            let proper = Feature::judge(&stage, "is_proper").unwrap();
            Feature::infer(noun, (op, proper)).unwrap().into_parts().2
        };
        assert_eq!(combine(Union), [Some(true), Some(true), None]);
        assert_eq!(combine(Intersection), [Some(true), Some(false), None]);
        assert_eq!(combine(Difference), [Some(false), Some(true), None]);
        assert_eq!(combine(Symmetric), [Some(false), Some(true), None]);
    }

    #[test]
    fn the_inclusion_holds_without_an_instance_and_a_missing_ground_never_denies() {
        let stage = grammar(&[], |plan| plan);
        let plan = stage.plan_necessity();
        let common = plan.categorical("via_common").unwrap();
        assert_eq!(common.specific_sort, "Common");
        assert_eq!(common.general_sort, "Noun");
        assert!(plan.categorical("is_common").is_err());
        use crate::collections::dataset::{Judgment, Syllogism};
        let common = Plan::judge(&stage, "is_common").unwrap();
        assert!(Plan::infer(common, "via_proper").is_err());
        let warrant = Plan::judge(&stage, "is_proper").unwrap();
        let inferred = Plan::infer(warrant, "via_proper").unwrap();
        let proper = inferred.conclusion();
        assert_eq!(proper.conclusion(0).unwrap(), Some(true));
        assert_eq!(proper.premise.singular(1).unwrap(), Some(false));
        assert_eq!(proper.conclusion(1).unwrap(), None);
        assert_eq!(proper.premise.singular(2).unwrap(), None);
        assert_eq!(proper.conclusion(2).unwrap(), None);
        assert!(proper.conclusion(3).is_err());
        assert_eq!(
            plan.hypothetical("via_common")
                .unwrap()
                .conclusion(1)
                .unwrap(),
            None
        );
        assert_eq!(
            plan.hypothetical("via_genus")
                .unwrap()
                .conclusion(1)
                .unwrap(),
            Some(true)
        );
        assert!(plan
            .disjunctive(&["via_proper", "via_common"])
            .unwrap()
            .partitions_species());
    }

    #[test]
    fn a_division_answers_to_the_form_even_when_the_sample_has_no_counterexample() {
        let stage = grammar(
            &[("Both", "Proper"), ("Both", "Common"), ("Third", "Noun")],
            |p| p,
        );
        let plan = stage.plan_necessity();
        let division = plan.disjunctive(&["via_common", "via_proper"]).unwrap();
        assert!(!division.partitions_species());
        assert_eq!(division.uncovered, ["Third".to_string()].into());
        assert_eq!(division.overlap, ["Both".to_string()].into());
        let reversed = plan.disjunctive(&["via_proper", "via_common"]).unwrap();
        assert_eq!(division.uncovered, reversed.uncovered);
        assert_eq!(division.overlap, reversed.overlap);
    }

    #[test]
    fn a_repeated_species_overlaps_itself_and_leaves_its_other_uncovered() {
        let stage = grammar(&[], |p| p);
        let plan = stage.plan_necessity();
        let division = plan.disjunctive(&["via_proper", "via_proper"]).unwrap();
        assert_eq!(division.overlap, ["Proper".to_string()].into());
        assert_eq!(division.uncovered, ["Common".to_string()].into());
        for second in ["via_other", "via_word", "via_genus", "missing"] {
            assert!(plan.disjunctive(&["via_proper", second]).is_err());
        }
        assert!(plan.disjunctive(&["via_proper"]).is_err());
    }

    #[test]
    fn projection_preserves_a_rule_without_manufacturing_row_evidence() {
        let stage = grammar(&[], |p| p.project(["is_proper", "tag"]));
        let plan = stage.plan_necessity();
        assert!(plan.categorical("via_proper").is_ok());
        assert!(plan
            .hypothetical("via_proper")
            .unwrap_err()
            .contains("no Boolean conclusion"));
    }
}
