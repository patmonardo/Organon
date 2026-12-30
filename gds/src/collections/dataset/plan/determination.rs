//! A Plan can fit and apply either Component. The common fitted value is
//! a MetaFrame, so the Form, dependencies and admission record travel with it.
//! Fitting an authored rule checks its application. It does not infer a rule
//! from examples or turn a row answer into a commitment of the Model.

use crate::collections::dataset::{
    meta_frame::{MetaFrame, MetaFrameError},
    BaseFrame,
};

/// The two directions of a Plan round. Use [Plan::fit_predict](super::Plan::fit_predict)
/// for one round or pass the result of [Plan::fit](super::Plan::fit) to
/// [Plan::predict](super::Plan::predict) for each new population.
pub trait Determination {
    fn fit(&self, observations: &BaseFrame) -> Result<MetaFrame, MetaFrameError>;
    fn predict(&self, cases: &BaseFrame) -> Result<BaseFrame, MetaFrameError>;
}

impl Determination for MetaFrame {
    fn fit(&self, observations: &BaseFrame) -> Result<MetaFrame, MetaFrameError> {
        MetaFrame::fit(self, observations)
    }

    fn predict(&self, cases: &BaseFrame) -> Result<BaseFrame, MetaFrameError> {
        MetaFrame::predict(self, cases)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::col_exact;
    use crate::collections::dataset::{
        model::component::Model, FeatStruct, FeatValue, Feature, FormBuilder, JudgmentInput,
        MeaningSchema, ModelSpec, ModelStanding, Plan, RefusalReason, Rows, SeedForce, Subject,
        Table,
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
                    Some("dog".into()),
                    None,
                    Some("cat".into()),
                ],
            )
            .bool("startled", vec![true, true, true, false])
            .build_base()
            .unwrap()
    }

    fn observations() -> BaseFrame {
        Table::new("observations")
            .text("kind", ["cat"])
            .bool("startled", vec![false])
            .build_base()
            .unwrap()
    }

    #[test]
    fn one_fit_supports_independent_predictions_even_after_a_refusal() {
        let model = cat();
        let training = observations();
        let fitted = Plan::fit(&model, &training).unwrap();
        let fit = fitted.last_fit().unwrap();
        assert_eq!(fit.beginning, training.fingerprint());

        let first = cases();
        let prediction = Plan::predict(&fitted, &first).unwrap();
        assert_eq!(prediction.meta_frame().last_fit(), Some(fit));
        assert_eq!(prediction.history().len(), 1);
        assert_eq!(prediction.history()[0].beginning, first.fingerprint());
        assert_eq!(
            prediction.base().fingerprint(),
            fitted.predict(&first).unwrap().fingerprint()
        );

        // The first prediction already contains is_cat. Reusing it as input
        // would overwrite the column and must fail without losing the fit.
        assert!(matches!(
            Plan::predict(&fitted, &prediction.base()),
            Err(MetaFrameError::RefusedPrediction { .. })
        ));
        let next = Table::new("next")
            .text("kind", ["dog", "kitten"])
            .build_base()
            .unwrap();
        let stage = Plan::predict(&fitted, &next).unwrap();
        assert_eq!(stage.history().len(), 1);
        assert_eq!(stage.history()[0].beginning, next.fingerprint());
        assert_eq!(stage.meta_frame().last_fit(), Some(fit));
        assert_eq!(
            Rows::of_base("test", "next", &stage.base())
                .opt_bool("is_cat")
                .unwrap(),
            [Some(false), Some(true)]
        );
    }

    #[test]
    fn a_model_and_its_row_feature_agree_but_only_the_model_carries_the_seed() {
        let model = cat();
        let mark = model.as_feature("is_cat").unwrap();
        assert_eq!(mark.subject, Subject::Row);
        assert_eq!(mark.featstruct, model.essence);
        let cases = cases();
        for component in [&model as &dyn Determination, &mark.feature] {
            let stage = Plan::fit_predict(component, &observations(), &cases).unwrap();
            let output = stage.base();
            assert_eq!(
                Rows::of_base("test", "cases", &output)
                    .opt_bool("is_cat")
                    .unwrap(),
                [Some(true), Some(false), None, Some(true)]
            );
            assert_eq!(
                component.predict(&cases).unwrap().fingerprint(),
                output.fingerprint()
            );
            assert_eq!(stage.meta_frame().last_fit().unwrap().rows, 1);
            assert_eq!(stage.history()[0].beginning, cases.fingerprint());
            assert_eq!(
                output.path().collect().unwrap().fingerprint(),
                output.fingerprint()
            );
        }
        let feature = mark.feature.fit(&observations()).unwrap();
        assert!(feature.essence().seed.is_none());
        let stage = Plan::fit_predict(&model, &observations(), &cases).unwrap();
        assert_eq!(stage.persistent_model(), model);
        let warrant = stage.judgment_warrant("is_cat").unwrap();
        assert_eq!(warrant.model_standing, ModelStanding::Focus);
        let evaluation = warrant.judgment.evaluation.as_ref().unwrap();
        assert!(evaluation.disagreements.is_empty());
        assert_eq!(evaluation.unsaid_rows, 1);
    }

    #[test]
    fn a_model_can_be_a_feature_of_another_model_without_claiming_all_rows_are_cats() {
        let model = cat();
        let rule = Feature::additive("may_claw", col_exact("is_cat").and(col_exact("startled")));
        let encounter = MetaFrame::build(
            ModelSpec::features("encounter"),
            None,
            vec![
                JudgmentInput::contingent(rule.clone()).of_each_row(),
                model.as_feature("is_cat").unwrap(),
            ],
            Plan::from_var("encounters"),
        )
        .unwrap()
        .with_schema(model.schema.clone().unwrap());
        let composed = Plan::fit_predict(&encounter, &observations(), &cases()).unwrap();
        assert_eq!(encounter.review().order, ["is_cat", "may_claw"]);
        assert!(composed.persistent_model().essence.is_none());
        assert_eq!(
            composed.judgment_warrant("is_cat").unwrap().model_standing,
            ModelStanding::NoSeed
        );
        let classified = model.predict(&cases()).unwrap();
        let observed = model.predict(&observations()).unwrap();
        let separate = Plan::fit_predict(&rule, &observed, &classified).unwrap();
        let base = separate.base();
        assert_eq!(
            Rows::of_base("test", "prediction", &base)
                .opt_bool("may_claw")
                .unwrap(),
            [Some(true), Some(false), None, Some(false)]
        );
        assert_eq!(base.fingerprint(), composed.base().fingerprint());
        assert_eq!(
            separate.meta_frame().last_fit().unwrap().beginning,
            observed.fingerprint()
        );
    }

    #[test]
    fn seed_force_survives_fit_and_preserves_counterexamples() {
        let mut model = cat();
        model.seed_force = SeedForce::Axiom;
        let stage = Plan::fit_predict(&model, &observations(), &cases()).unwrap();
        assert_eq!(stage.persistent_model(), model);
        let warrant = stage.judgment_warrant("is_cat").unwrap();
        assert_eq!(warrant.model_standing, ModelStanding::Challenged);
        assert_eq!(
            warrant.seed.unwrap().input.as_ref().unwrap().outside[0].value,
            "dog"
        );
    }

    #[test]
    fn a_refusal_in_either_direction_is_never_an_unchanged_prediction() {
        let feature = cat().as_feature("is_cat").unwrap().feature;
        let missing = Table::new("no_kind")
            .text("id", ["x"])
            .build_base()
            .unwrap();
        let collision = Table::new("collision")
            .text("kind", ["dog"])
            .bool("is_cat", vec![true])
            .build_base()
            .unwrap();
        for component in [&cat() as &dyn Determination, &feature] {
            for result in [
                Plan::fit_predict(component, &missing, &cases()),
                Plan::fit_predict(component, &observations(), &collision),
            ] {
                assert!(
                    matches!(result, Err(MetaFrameError::RefusedPrediction { feature, reason: RefusalReason::Unrealizable, ground }) if feature == "is_cat" && !ground.is_empty())
                );
            }
        }
        assert!(matches!(
            Feature::empty().named("noop").predict(&cases()),
            Err(MetaFrameError::RefusedPrediction { .. })
        ));
        assert!(matches!(
            Feature::empty().fit(&cases()),
            Err(MetaFrameError::MissingFeatureName { .. })
        ));
    }

    #[test]
    fn only_a_licensed_single_sort_can_become_a_predicate() {
        let mut model = cat();
        let schema = model.schema.clone().unwrap();
        assert!(Model::of_sort("x", schema.clone(), "kind", "stone").is_err());
        assert!(Model::of_sort("x", schema, "missing", "cat").is_err());
        model.essence = Some(FeatStruct::dict(
            [
                ("kind".into(), FeatValue::text("cat")),
                ("age".into(), FeatValue::Number(3)),
            ]
            .into(),
        ));
        assert!(matches!(
            model.predict(&cases()),
            Err(MetaFrameError::InvalidPredicate { .. })
        ));
        model.essence = None;
        assert!(model.as_feature("x").is_err());
        assert!(Model::of_sort(
            "x",
            MeaningSchema::new().atoms("kind", ["cat"]),
            "kind",
            "cat"
        )
        .is_err());
    }
}
