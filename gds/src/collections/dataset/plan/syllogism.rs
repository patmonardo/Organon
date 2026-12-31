//! A named premise can support a broader sort under the Model's taxonomy.
//! Keep the authored inference and record its ground separately from lowering.

use super::{HypotheticalJudgment, Plan, Step};
use crate::collections::dataframe::pl::{DataType, Scalar};
use crate::collections::dataframe::{col, lit, when, GDSExpr as Expr};
use crate::collections::dataset::core::frame::{Syllogism, Synthesis};
use crate::collections::dataset::feature::FeatureReflection;
use crate::collections::dataset::{core::taxonomy::Taxonomy, node::component::Node};

impl<'s, 'p> Syllogism<'s, 'p> for Plan {
    type Mediation = &'p str;
    type Conclusion = HypotheticalJudgment<'s>;
    type InferenceError = String;

    /// Follow this warrant through a named inference in its own Plan.
    /// Check the recorded conclusion against the actual rows.
    fn infer(
        premise: Self::Standing,
        mediation: Self::Mediation,
    ) -> Result<Synthesis<'s, 'p, Self>, Self::InferenceError> {
        let stage = premise
            .materialization
            .ok_or("no appearance for this warrant")?;
        let necessity = stage.plan_necessity();
        let rule = necessity.categorical(mediation)?;
        if rule.premise != premise.judgment.feature {
            return Err(format!(
                "`{mediation}` requires `{}`, not `{}`",
                rule.premise, premise.judgment.feature
            ));
        }
        let reflection = FeatureReflection::from_warrant(premise.clone())?;
        let conclusion = necessity.verify_conclusion(rule, reflection)?;
        Ok(Synthesis::new(premise, mediation, conclusion))
    }
}

/// The ground retained when a Plan resolves one authored inference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanInference {
    pub premise: String,
    pub output: String,
    pub attribute: String,
    pub specific_sort: String,
    pub general_sort: String,
    pub taxonomy_fingerprint: String,
}

impl Plan {
    /// Author a row inference; MetaFrame checks its premise and taxonomy before it runs.
    pub fn infer_subsort(
        self,
        premise: impl Into<String>,
        general_sort: impl Into<String>,
        output: impl Into<String>,
    ) -> Self {
        self.push_step(Step::InferSubsort {
            premise: premise.into(),
            general_sort: general_sort.into(),
            output: output.into(),
        })
    }

    /// Resolve authored inferences against judgments supplied by the enclosing Frame.
    /// The Plan owns composition and lowering; the Frame supplies admitted marks
    /// and the Form that gives their sorts meaning. The authored Plan is retained.
    pub(crate) fn resolve_inferences<'a>(
        &self,
        input: &Node,
        reserved: impl IntoIterator<Item = String>,
        mut judgment: impl FnMut(&str) -> Result<(String, String, &'a Taxonomy), String>,
    ) -> Result<(Self, Vec<PlanInference>), (usize, String)> {
        let reserved: std::collections::BTreeSet<String> = reserved.into_iter().collect();
        let input_columns = input.column_names();
        let added = self.added_columns();
        let mut expressions = std::collections::BTreeMap::new();
        let mut records = Vec::new();
        let mut used_outputs = std::collections::BTreeSet::new();
        for (step, authored) in self.steps().iter().enumerate() {
            let Step::InferSubsort {
                premise,
                general_sort,
                output,
            } = authored
            else {
                continue;
            };
            let fail = |reason: String| (step, reason);
            if premise.is_empty() || output.is_empty() || general_sort.is_empty() {
                return Err(fail("premise, sort, and output must be named".to_string()));
            }
            let (attribute, specific_sort, taxonomy) = judgment(premise).map_err(fail)?;
            if !taxonomy
                .subsumes(general_sort, &specific_sort)
                .map_err(|error| fail(error.to_string()))?
            {
                return Err(fail(format!(
                    "`{specific_sort}` is not at or below `{general_sort}` in the Form"
                )));
            }
            if output == premise
                || input_columns.contains(output)
                || reserved.contains(output)
                || added.contains(output)
                || !used_outputs.insert(output.clone())
            {
                return Err(fail(format!(
                    "output `{output}` would overwrite an existing column or Feature"
                )));
            }
            let cases = taxonomy.cases(&specific_sort);
            let matches_specific = cases.iter().fold(lit(false), |any, case| {
                any.or(col(&attribute).eq(lit(case.as_str())))
            });
            let warranted = col(premise).eq(lit(true)).and(matches_specific);
            expressions.insert(
                step,
                when(warranted)
                    .then(lit(true))
                    .otherwise(Expr::Literal(Scalar::null(DataType::Null).into()))
                    .alias(output),
            );
            records.push(PlanInference {
                premise: premise.clone(),
                output: output.clone(),
                attribute,
                specific_sort,
                general_sort: general_sort.clone(),
                taxonomy_fingerprint: taxonomy
                    .fingerprint()
                    .map_err(|error| fail(error.to_string()))?,
            });
        }
        Ok((self.with_inference_expressions(&expressions), records))
    }
}
