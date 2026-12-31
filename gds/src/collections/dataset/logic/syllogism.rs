//! Derive a subsort conclusion or attempt a proof from a reading of a layer.

use super::{Calculus, ConsequenceError, FirstOrder, Formula, Logic, ProofTrace};
use crate::collections::dataset::core::frame::{Syllogism, Synthesis};
use crate::collections::dataset::core::taxonomy::Taxonomy;
use crate::collections::dataset::language::{FeatureJudgment, LanguageModule};
use std::collections::{BTreeMap, BTreeSet};

impl<'s, 'p> Syllogism<'s, 'p> for Logic {
    type Mediation = &'p str;
    type Conclusion = BTreeSet<String>;
    type InferenceError = String;

    /// Infer the direct and transitive providers required by an admitted module.
    fn infer(
        premise: Self::Standing,
        mediation: Self::Mediation,
    ) -> Result<Synthesis<'s, 'p, Self>, Self::InferenceError> {
        if premise.logic.module(mediation).is_none() {
            return Err(format!("module `{mediation}` is not admitted"));
        }
        let conclusion = premise.logic.upstream(mediation);
        Ok(Synthesis::new(premise, mediation, conclusion))
    }
}

impl Logic {
    /// Carry an admitted row judgment through one taxonomic subsumption.
    /// A true conclusion requires both a true premise and a witnessed row
    /// value within the specific sort. Other rows remain undetermined.
    pub fn infer_subsort(
        &self,
        premise_id: &str,
        output_id: &str,
        output_feature: &str,
        attribute: &str,
        specific: &str,
        general: &str,
        taxonomy: &Taxonomy,
        witnesses: &BTreeMap<String, Option<String>>,
    ) -> Result<LanguageModule, String> {
        let premise = self
            .module(premise_id)
            .ok_or_else(|| format!("premise module `{premise_id}` is not admitted"))?;
        let judgment = premise
            .feature_judgment()
            .ok_or_else(|| format!("module `{premise_id}` is not a Feature judgment"))?;
        if output_id.is_empty()
            || output_id == premise_id
            || output_feature.is_empty()
            || output_feature == judgment.feature
        {
            return Err("the inferred module and Feature need distinct names".into());
        }
        if judgment.data_type != "bool" && judgment.data_type != "Boolean" {
            return Err(format!("premise `{premise_id}` is not Boolean"));
        }
        if !taxonomy
            .subsumes(general, specific)
            .map_err(|e| e.to_string())?
        {
            return Err(format!("`{specific}` is not at or below `{general}`"));
        }
        if judgment.values.keys().ne(witnesses.keys()) {
            return Err("premise and attribute witnesses cover different documents".into());
        }
        let cases = taxonomy.cases(specific);
        let mut values = BTreeMap::new();
        for (fileid, value) in &judgment.values {
            if !matches!(value.as_deref(), None | Some("true") | Some("false")) {
                return Err(format!("premise at `{fileid}` is not Boolean"));
            }
            let witnessed = witnesses.get(fileid).and_then(Option::as_deref);
            let conclusion = if value.as_deref() == Some("true")
                && witnessed.is_some_and(|sort| cases.contains(sort))
            {
                Some("true".to_string())
            } else {
                None
            };
            values.insert(fileid.clone(), conclusion);
        }
        let derived = FeatureJudgment {
            model: judgment.model.clone(),
            feature: output_feature.to_string(),
            stage_end: judgment.stage_end.clone(),
            data_type: judgment.data_type.clone(),
            values,
            inference: None,
        };
        let fingerprint = taxonomy.fingerprint().map_err(|e| e.to_string())?;
        Ok(LanguageModule::from_inferred_judgment(
            output_id,
            derived,
            premise,
            attribute,
            specific,
            general,
            &fingerprint,
        ))
    }

    /// Return a proof attempt for each successfully parsed formula.
    pub fn prove_formulas(
        reading: &FirstOrder,
        formulas: &[Formula],
        calculus: Calculus,
    ) -> Result<Vec<ProofTrace>, ConsequenceError> {
        formulas
            .iter()
            .filter(|formula| formula.parsed())
            .map(|formula| reading.prove(formula, &[], calculus))
            .collect()
    }
}
