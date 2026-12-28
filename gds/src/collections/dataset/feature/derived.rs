//! A Feature of a Feature. Each provider remains a distinct row judgment.
//! Plan builds the dependency graph and retains the evidence for every step.

use super::Feature;
use crate::collections::dataframe::{col_exact, GDSExpr as Expr};
use crate::collections::dataset::{
    meta_frame::{MetaFrame, MetaFrameError},
    model::{component::Model, MeaningSchema, ModelSpec},
    plan::{expr_root_names, Determination, JudgmentInput, Plan},
    BaseFrame,
};

/// A reusable expression with its providers. The final Feature has one named
/// output. No BaseFrame or fitted state is captured by composition.
#[derive(Debug, Clone)]
pub struct DerivedFeature {
    providers: Vec<JudgmentInput>,
    output: Feature,
    form: Option<MeaningSchema>,
}

impl Feature {
    /// Give the next operation this Feature's output by exact column name.
    /// A multi-output operation has no unique argument to pass.
    pub fn derive(
        &self,
        name: &str,
        apply: impl FnOnce(Expr) -> Expr,
    ) -> Result<DerivedFeature, MetaFrameError> {
        DerivedFeature::new(
            vec![JudgmentInput::contingent(self.clone()).of_each_row()],
            None,
            name,
            apply,
        )
    }
}

impl Model {
    /// Use the Model's sort predicate as the first row judgment. Retain the
    /// Form without asserting that all rows of the larger Model have this sort.
    pub fn derive(
        &self,
        name: &str,
        apply: impl FnOnce(Expr) -> Expr,
    ) -> Result<DerivedFeature, MetaFrameError> {
        let root = self.as_feature(&self.spec.id.0)?;
        DerivedFeature::new(vec![root], self.schema.clone(), name, apply)
    }
}

impl DerivedFeature {
    fn new(
        providers: Vec<JudgmentInput>,
        form: Option<MeaningSchema>,
        name: &str,
        apply: impl FnOnce(Expr) -> Expr,
    ) -> Result<Self, MetaFrameError> {
        let invalid = |reason: String| MetaFrameError::InvalidDerivation {
            feature: name.into(),
            reason,
        };
        let parent = &providers
            .last()
            .ok_or(MetaFrameError::MissingFeature)?
            .feature;
        let label =
            parent
                .name()
                .filter(|n| !n.is_empty())
                .ok_or(MetaFrameError::MissingFeatureName {
                    index: providers.len() - 1,
                })?;
        let columns = parent.added_columns();
        let [column] = columns.as_slice() else {
            return Err(invalid(format!(
                "expected one output from `{label}`, found {}",
                columns.len()
            )));
        };
        if name.is_empty() {
            return Err(MetaFrameError::MissingFeatureName {
                index: providers.len(),
            });
        }
        if providers.iter().any(|p| {
            p.feature.name() == Some(name) || p.feature.added_columns().iter().any(|c| c == name)
        }) {
            return Err(MetaFrameError::DuplicateFeatureName { name: name.into() });
        }
        let expression = apply(col_exact(column));
        let inputs = expr_root_names(std::slice::from_ref(&expression));
        if !inputs.contains(column) {
            return Err(invalid(format!(
                "the expression must read `{column}` from `{label}`"
            )));
        }
        if inputs.iter().any(|c| c == name) {
            return Err(invalid("the expression reads its own output".into()));
        }
        Ok(Self {
            providers,
            output: Feature::additive(name, expression),
            form,
        })
    }

    fn judgments(&self) -> Vec<JudgmentInput> {
        let mut judgments = self.providers.clone();
        judgments.push(JudgmentInput::contingent(self.output.clone()).of_each_row());
        judgments
    }

    /// Extend this definition. The original remains available for another use.
    pub fn derive(
        &self,
        name: &str,
        apply: impl FnOnce(Expr) -> Expr,
    ) -> Result<Self, MetaFrameError> {
        Self::new(self.judgments(), self.form.clone(), name, apply)
    }

    pub fn name(&self) -> &str {
        self.output.name().expect("a derived output is named")
    }

    /// Keep the separate provider judgments visible to normal Plan review,
    /// admission and execution, even when the Plan projects fewer columns.
    pub fn as_model(&self, id: &str, plan: Plan) -> Result<MetaFrame, MetaFrameError> {
        let mut frame = MetaFrame::build(ModelSpec::features(id), None, self.judgments(), plan)?;
        if let Some(form) = &self.form {
            frame = frame.with_schema(form.clone());
        }
        Ok(frame.require_prediction(self.name()))
    }

    fn standalone(&self) -> Result<MetaFrame, MetaFrameError> {
        self.as_model(self.name(), Plan::from_var("cases").named(self.name()))
    }
}

impl Determination for DerivedFeature {
    fn fit(&self, observations: &BaseFrame) -> Result<MetaFrame, MetaFrameError> {
        self.standalone()?.fit(observations)
    }

    fn predict(&self, cases: &BaseFrame) -> Result<BaseFrame, MetaFrameError> {
        self.standalone()?.predict(cases)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::lit;
    use crate::collections::dataset::{
        EvalMode, FormBuilder, PlanEnv, RefusalReason, Rows, Subject, Table,
    };

    fn cat() -> Model {
        let mut form = FormBuilder::new();
        form.root_sort("animal").unwrap();
        form.sort_under("cat", "animal").unwrap();
        form.sort_under("kitten", "cat").unwrap();
        form.sort_under("dog", "animal").unwrap();
        form.license_sort("kind", "animal").unwrap();
        Model::of_sort("is_cat", form.build().unwrap(), "kind", "cat").unwrap()
    }

    fn cases() -> BaseFrame {
        Table::new("encounters")
            .opt_text(
                "kind",
                vec![
                    Some("kitten".into()),
                    Some("cat".into()),
                    None,
                    Some("dog".into()),
                ],
            )
            .bool("startled", vec![true, true, true, false])
            .opt_bool("clawed", vec![Some(true), Some(false), Some(true), None])
            .build_base()
            .unwrap()
    }

    #[test]
    fn a_feature_can_judge_another_feature_without_changing_the_predictor() {
        let cat = cat();
        let forecast = cat
            .derive("may_claw", |x| x.and(col_exact("startled")))
            .unwrap();
        let agreement = forecast
            .derive("agrees", |x| x.eq(col_exact("clawed")))
            .unwrap();
        let known = Table::new("history")
            .text("kind", ["cat"])
            .bool("startled", vec![true])
            .bool("clawed", vec![false])
            .build_base()
            .unwrap();
        let stage = Plan::fit_predict(&agreement, &known, &cases()).unwrap();
        let frame = stage.meta_frame();
        assert_eq!(frame.review().order, ["is_cat", "may_claw", "agrees"]);
        assert_eq!(frame.schema(), cat.schema.as_ref());
        assert_eq!(frame.judgment("is_cat").unwrap().featstruct, cat.essence);
        assert!(frame
            .essence()
            .features
            .iter()
            .all(|j| j.subject == Subject::Row));
        assert!(stage.persistent_model().essence.is_none());
        assert_eq!(
            stage.admission().admitted(),
            ["is_cat", "may_claw", "agrees"]
        );
        assert_eq!(frame.last_fit().unwrap().rows, 1);
        let output = stage.base();
        let rows = Rows::of_base("test", "encounters", &output);
        assert_eq!(
            rows.opt_bool("agrees").unwrap(),
            [Some(true), Some(false), None, None]
        );
        assert_eq!(
            output.path().collect().unwrap().fingerprint(),
            output.fingerprint()
        );
        let unseen = Table::new("new")
            .text("kind", ["cat"])
            .bool("startled", vec![true])
            .build_base()
            .unwrap();
        let prediction = forecast.predict(&unseen).unwrap();
        assert!(!prediction.node().has_property("agrees"));
        assert_eq!(
            Rows::of_base("test", "new", &prediction)
                .bool("may_claw")
                .unwrap(),
            [true]
        );
        assert!(
            matches!(agreement.predict(&unseen), Err(MetaFrameError::RefusedPrediction {feature, ..}) if feature == "agrees")
        );
    }

    #[test]
    fn a_refused_grandparent_cannot_be_replaced_by_an_input_column() {
        let derived = cat()
            .derive("negative", |x| x.not())
            .unwrap()
            .derive("positive", |x| x.not())
            .unwrap();
        let stale = Table::new("stale")
            .text("kind", ["dog"])
            .bool("is_cat", vec![true])
            .build_base()
            .unwrap();
        let bound = derived
            .as_model("stale", Plan::from_base(stale.clone()))
            .unwrap();
        for result in [
            bound.materialize(&PlanEnv::new(), EvalMode::Fit),
            Plan::fit_predict(&derived, &stale, &cases()),
            Plan::fit_predict(&derived, &cases(), &stale),
        ] {
            assert!(
                matches!(result, Err(MetaFrameError::RefusedPrediction {feature, reason: RefusalReason::Unrealizable, ground}) if feature == "is_cat" && ground.contains("already exists"))
            );
        }
    }

    #[test]
    fn composition_uses_the_output_column_even_if_the_feature_has_another_name() {
        let provider =
            Feature::additive("count", col_exact("value") + lit(1i64)).named("increment");
        let doubled = provider.derive("double", |x| x * lit(2i64)).unwrap();
        let positive = doubled.derive("positive", |x| x.gt(lit(0i64))).unwrap();
        let base = Table::new("counts")
            .opt_i64("value", vec![Some(2), Some(-2), None])
            .build_base()
            .unwrap();
        let model = positive
            .as_model("counts", Plan::from_var("cases"))
            .unwrap();
        assert_eq!(model.review().order, ["increment", "double", "positive"]);
        let result = model.predict(&base).unwrap();
        let rows = Rows::of_base("test", "counts", &result);
        assert_eq!(rows.opt_i64("double").unwrap(), [Some(6), Some(-2), None]);
        assert_eq!(
            rows.opt_bool("positive").unwrap(),
            [Some(true), Some(false), None]
        );
    }

    // BF_MF_CONDITIONAL_DISAGREEMENTS on all eight Boolean triples.
    #[test]
    fn the_condition_masks_exactly_the_disagreements_outside_its_extension() {
        let bits = |bit: u8| (0u8..8).map(|row| row & bit != 0).collect::<Vec<_>>();
        let (m, f, startled) = (bits(1), bits(2), bits(4));
        let base = Table::new("cases")
            .bool("left", m.clone())
            .bool("right", f.clone())
            .bool("startled", startled.clone())
            .build_base()
            .unwrap();
        let predict = |input: &str| {
            let rule = Feature::additive("is_cat", col_exact(input))
                .derive("may_claw", |is_cat| is_cat.and(col_exact("startled")))
                .unwrap();
            let output = rule.predict(&base).unwrap();
            Rows::of_base("test", "answers", &output)
                .bool("may_claw")
                .unwrap()
        };
        let left = predict("left");
        let right = predict("right");
        for i in 0..8 {
            assert_eq!(left[i] != right[i], (m[i] != f[i]) && startled[i]);
        }
    }

    #[test]
    fn refuse_ambiguous_or_fictitious_derivations() {
        let base = Feature::additive("x", col_exact("source"));
        let multi = base.chained(&Feature::additive("y", col_exact("x")));
        assert!(multi.derive("z", |x| x.not()).is_err());
        assert!(base.derive("z", |_| col_exact("source")).is_err());
        assert!(base.derive("z", |x| x.and(col_exact("z"))).is_err());
        let once = base.derive("y", |x| x.not()).unwrap();
        assert!(matches!(
            once.derive("x", |x| x.not()),
            Err(MetaFrameError::DuplicateFeatureName { .. })
        ));
        assert!(matches!(
            base.derive("source", |x| x.not()).unwrap().fit(&cases()),
            Err(MetaFrameError::CyclicFeatures(_))
        ));
    }
}
