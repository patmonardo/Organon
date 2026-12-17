//! Reviewed experiments keep the original Model and all trial stages available.
//! Each trial starts from the same source. The trials are alternatives.
use super::{MetaFrame, MetaFrameError, MetaFrameMaterialization};
use crate::collections::dataset::{
    feature::featstruct::FeatValue,
    plan::{
        DesignError, EvalMode, ExperimentalDesign, FactorialDesign, FactorialEvidence, PlanEnv,
        Step, TrialReview,
    },
    BaseFrame, Dataset,
};

/// A reviewed design is bound to its source and cannot be run with another environment.
#[derive(Debug)]
pub struct PreparedExperiment<'a> {
    design: ExperimentalDesign,
    source: Dataset,
    env: &'a PlanEnv,
    trials: [MetaFrame; 2],
    review: [TrialReview; 2],
}

/// The stages remain inspectable even when the observations cannot be paired.
#[derive(Debug)]
pub struct ExperimentResult {
    pub design: ExperimentalDesign,
    pub baseline: MetaFrameMaterialization,
    pub variant: MetaFrameMaterialization,
    pub comparison: Result<BaseFrame, DesignError>,
}

/// Every trial has been admitted and schema-checked. No response has been collected.
#[derive(Debug)]
pub struct PreparedFactorial<'a> {
    design: FactorialDesign,
    source: Dataset,
    env: &'a PlanEnv,
    trials: Vec<MetaFrame>,
    review: Vec<TrialReview>,
}

#[derive(Debug)]
pub struct FactorialResult {
    pub design: FactorialDesign,
    /// Independent stages in the order of the design matrix.
    pub trials: Vec<MetaFrameMaterialization>,
    pub evidence: Result<FactorialEvidence, DesignError>,
}

impl MetaFrame {
    /// Prepare both interventions, including Polars schema inference. No trial
    /// is collected until the investigator explicitly calls `run`.
    pub fn design<'a>(
        &self,
        design: ExperimentalDesign,
        env: &'a PlanEnv,
    ) -> Result<PreparedExperiment<'a>, DesignError> {
        let prepared = self.factorial(design.as_factorial(), env)?;
        Ok(PreparedExperiment {
            design,
            env,
            source: prepared.source,
            trials: prepared.trials.try_into().expect("two paired trials"),
            review: prepared.review.try_into().expect("two paired reviews"),
        })
    }

    /// Review the entire crossing. One incompatible treatment prevents a
    /// full factorial run. A scalar level identifies a one-factor trial and
    /// a dictionary of levels identifies a multi-factor trial.
    pub fn factorial<'a>(
        &self,
        design: FactorialDesign,
        env: &'a PlanEnv,
    ) -> Result<PreparedFactorial<'a>, DesignError> {
        let form = self
            .schema()
            .ok_or_else(|| DesignError::Invalid("a factor requires a Model Form".into()))?;
        let treatments = design.treatments(form)?;
        let source = self.plan().source_dataset(env, EvalMode::Fit)?;
        design.check(self.essence(), form, source.table())?;
        // A raw projection can replace any column under the same name and
        // dtype, invalidating the named Feature's promise. Filters are safe
        // to inspect because comparison checks the complete population.
        for (index, step) in self.plan().steps().iter().enumerate() {
            if matches!(step, Step::Select(_) | Step::WithColumns(_) | Step::Item(_)) {
                return Err(DesignError::Invalid(format!(
                    "step {index} `{}` can replace experimental columns. Use named Features and project", step.kind_name()
                )));
            }
        }
        let mut trials = Vec::new();
        let mut review = Vec::new();
        for treatment in treatments {
            let essence = design.trial(self.essence(), form, &treatment)?;
            let trial = self
                .trial_frame(essence)
                .map_err(|e| DesignError::Invalid(e.to_string()))?;
            let providers = trial.dependencies().upstream(&design.response);
            for factor in &design.factors {
                if !providers.contains(&factor.name) {
                    return Err(DesignError::Invalid(format!(
                        "response `{}` does not depend on factor `{}`",
                        design.response, factor.name
                    )));
                }
            }
            let level = if design.factors.len() == 1 {
                design.factors[0].levels[trials.len()].clone()
            } else {
                FeatValue::Struct(treatment)
            };
            let planned = trial.plan().prepare_stage(
                trial.essence(),
                Some(form),
                &source,
                env,
                EvalMode::Fit,
            )?;
            review.push(planned.review_trial(
                &design,
                &level,
                trial.essence(),
                form,
                &source,
                &providers,
            )?);
            trials.push(trial);
        }
        Ok(PreparedFactorial {
            design,
            source,
            env,
            trials,
            review,
        })
    }
}

impl PreparedFactorial<'_> {
    pub fn design(&self) -> &FactorialDesign {
        &self.design
    }
    pub fn review(&self) -> &[TrialReview] {
        &self.review
    }
    pub fn trials(&self) -> &[MetaFrame] {
        &self.trials
    }

    pub fn run(&self) -> Result<FactorialResult, MetaFrameError> {
        let fingerprint = self.source.table().fingerprint();
        let trials = self
            .trials
            .iter()
            .map(|trial| trial.materialize_over(self.env, EvalMode::Fit, Some(&fingerprint)))
            .collect::<Result<Vec<_>, _>>()?;
        let evidence = evidence_for(&self.design, &self.source, trials.iter());
        Ok(FactorialResult {
            design: self.design.clone(),
            trials,
            evidence,
        })
    }
}

impl PreparedExperiment<'_> {
    pub fn design(&self) -> &ExperimentalDesign {
        &self.design
    }

    pub fn review(&self) -> &[TrialReview; 2] {
        &self.review
    }

    pub fn trials(&self) -> &[MetaFrame; 2] {
        &self.trials
    }

    /// Fit both alternatives over the full population. Compare by unit identity.
    pub fn run(&self) -> Result<ExperimentResult, MetaFrameError> {
        let fingerprint = self.source.table().fingerprint();
        let fit =
            |trial: &MetaFrame| trial.materialize_over(self.env, EvalMode::Fit, Some(&fingerprint));
        let baseline = fit(&self.trials[0])?;
        let variant = fit(&self.trials[1])?;
        let comparison = evidence_for(
            &self.design.as_factorial(),
            &self.source,
            [&baseline, &variant].into_iter(),
        )
        .and_then(|evidence| evidence.pair(0, 1));
        Ok(ExperimentResult {
            design: self.design.clone(),
            baseline,
            variant,
            comparison,
        })
    }
}

/// Static admission establishes the promise. Check what the admitted
/// providers actually produced before allowing a judgment on the response.
fn evidence_for<'a>(
    design: &FactorialDesign,
    source: &Dataset,
    trials: impl Iterator<Item = &'a MetaFrameMaterialization> + Clone,
) -> Result<FactorialEvidence, DesignError> {
    for (index, stage) in trials.clone().enumerate() {
        let providers = stage.meta_frame().dependencies().upstream(&design.response);
        for broken in stage.broken_promises() {
            if broken.feature == design.response || providers.contains(&broken.feature) {
                return Err(DesignError::Evidence(format!(
                    "trial {index} Feature `{}` promised `{}` for `{}`, observed {:?}",
                    broken.feature, broken.promised, broken.column, broken.offending
                )));
            }
        }
    }
    design.align(source.table(), trials.map(|t| t.appearance().table()))
}
