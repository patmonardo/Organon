//! A Feature of a Feature. Each provider keeps its own subject and mark.
//! Plan builds the dependency graph and retains the evidence for every step.

use super::{FeatStruct, Feature, FeatureReflection, JudgmentInput};
use crate::collections::dataframe::pl::BooleanChunked;
use crate::collections::dataframe::{col_exact, GDSExpr as Expr};
use crate::collections::dataset::core::frame::{Syllogism, Synthesis};
use crate::collections::dataset::{
    meta_frame::{MetaFrame, MetaFrameError},
    model::{MeaningSchema, ModelSpec},
    plan::{expr_root_names, Determination, Plan},
    BaseFrame,
};

impl<'s, 'p> Syllogism<'s, 'p> for Feature {
    type Mediation = (SetOperation, FeatureReflection<'s>);
    type Conclusion = Vec<Option<bool>>;
    type InferenceError = String;

    /// Combine two witnessed extensions on exactly the same appearance.
    /// Polars Boolean operations preserve the Plan's three-valued semantics.
    fn infer(
        premise: Self::Standing,
        mediation: Self::Mediation,
    ) -> Result<Synthesis<'s, 'p, Self>, Self::InferenceError> {
        let (operation, other) = &mediation;
        let left = premise
            .warrant
            .materialization
            .ok_or("missing left appearance")?;
        let right = other
            .warrant
            .materialization
            .ok_or("missing right appearance")?;
        if !std::ptr::eq(left, right) || premise.rows.len() != other.rows.len() {
            return Err("Feature judgments belong to different appearances".into());
        }
        let left: BooleanChunked = premise.rows.iter().copied().collect();
        let right: BooleanChunked = other.rows.iter().copied().collect();
        let combined = match operation {
            SetOperation::Intersection => left & right,
            SetOperation::Union => left | right,
            SetOperation::Difference => left & !right,
            SetOperation::Symmetric => left ^ right,
        };
        let conclusion = combined.iter().collect();
        Ok(Synthesis::new(premise, mediation, conclusion))
    }
}

/// Pointwise composition of two Boolean predicates on the same carrier.
#[derive(Clone, Copy, Debug, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SetOperation {
    Intersection,
    Union,
    Difference,
    Symmetric,
}

impl SetOperation {
    pub(crate) fn apply(self, left: Expr, right: Expr) -> Expr {
        match self {
            Self::Intersection => left.and(right),
            Self::Union => left.or(right),
            Self::Difference => left.and(right.not()),
            Self::Symmetric => left.xor(right),
        }
    }
}

/// A reusable expression with its providers. The final Feature has one named
/// output. No BaseFrame or fitted state is captured by composition.
#[derive(Debug, Clone)]
pub struct DerivedFeature {
    providers: Vec<JudgmentInput>,
    output: JudgmentInput,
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

impl JudgmentInput {
    /// Use the whole proposal as a provider. Its subject, identity, structural
    /// content, requirement and provenance travel together. Plan will review
    /// the provider and its reader under the supplied Form.
    pub fn derive_under(
        &self,
        form: &MeaningSchema,
        name: &str,
        apply: impl FnOnce(Expr) -> Expr,
    ) -> Result<DerivedFeature, MetaFrameError> {
        DerivedFeature::new(vec![self.clone()], Some(form.clone()), name, apply)
    }
}

impl DerivedFeature {
    /// Both providers are named Boolean predicates built from the same Form.
    /// Only Model's sort conversion supplies these operands.
    pub(crate) fn combine_predicates(
        form: &MeaningSchema,
        left: JudgmentInput,
        op: SetOperation,
        right: JudgmentInput,
        name: &str,
    ) -> Result<Self, MetaFrameError> {
        let left_name = left
            .feature
            .name()
            .ok_or(MetaFrameError::MissingFeatureName { index: 0 })?;
        if Some(left_name) == right.feature.name() {
            return Err(MetaFrameError::DuplicateFeatureName {
                name: left_name.into(),
            });
        }
        let lhs = col_exact(left_name);
        Self::new(vec![left, right], Some(form.clone()), name, |rhs| {
            op.apply(lhs, rhs)
        })
    }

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
            output: JudgmentInput::contingent(Feature::additive(name, expression)).of_each_row(),
            form,
        })
    }

    fn judgments(&self) -> Vec<JudgmentInput> {
        let mut judgments = self.providers.clone();
        judgments.push(self.output.clone());
        judgments
    }

    /// State what the new predicate claims of each row. A computation alone
    /// supplies no such claim. Extending the chain keeps this mark on this step.
    pub fn with_row_mark(mut self, mark: FeatStruct) -> Self {
        self.output.featstruct = Some(mark);
        self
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
        self.output
            .feature
            .name()
            .expect("a derived output is named")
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
        EvalMode, FormBuilder, Model, PlanEnv, RefusalReason, Rows, Subject, Table,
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
    fn a_mark_can_serve_as_ground_without_becoming_the_conclusion() {
        use crate::collections::dataset::{
            core::frame::ConceptDriver, parse_featstruct, FeatStructRequirement, FeatureFrames,
            FormationError, MediatorId, MediatorProvenance,
        };
        let model = cat();
        let form = model.schema.as_ref().unwrap();
        let mark = model.essence.clone().unwrap();
        let provenance = MediatorProvenance::new(
            MediatorId::feature("sighting"),
            "feature",
            "field",
            "1",
            "test kind",
        );
        let first = JudgmentInput::required(
            model
                .as_feature("is_cat")
                .unwrap()
                .feature
                .with_id("cat-test"),
            mark.clone(),
        )
        .of_each_row()
        .with_provenance(provenance.clone());
        assert_eq!(first.discriminate(form).unwrap().mark(), &mark);
        let second = parse_featstruct("[kind='kitten']").unwrap();
        let chain = first
            .derive_under(form, "looks_young", |cat| cat)
            .unwrap()
            .with_row_mark(second.clone())
            .derive("older", |young| young.not())
            .unwrap();
        let frame = chain.as_model("age", Plan::from_var("cases")).unwrap();
        let source = frame.judgment("is_cat").unwrap();
        assert_eq!(source.provenance.as_ref(), Some(&provenance));
        assert_eq!(source.requirement, FeatStructRequirement::Required);
        assert_eq!(source.subject, Subject::Row);
        assert_eq!(frame.discriminate("looks_young").unwrap().mark(), &second);
        assert!(matches!(
            frame.discriminate("older"),
            Err(FormationError::MissingMark(_))
        ));
        let stage = frame.process(&cases()).unwrap();
        assert!(stage.persistent_model().essence.is_none());
        let warrant = stage.judgment_warrant("looks_young").unwrap();
        let evidence = warrant.judgment.evaluation.as_ref().unwrap();
        assert_eq!(evidence.disagreements.len(), 1);
        assert_eq!(evidence.disagreements[0].row, 1);
        let stored = FeatureFrames::from_materialization(&stage)
            .frames()
            .unwrap();
        let saved = FeatureFrames::from_frames(&stored).unwrap();
        assert_eq!(saved.features[0].feature_id, "cat-test");
        assert_eq!(saved.features[0].discriminate(form).unwrap().mark(), &mark);
        assert_eq!(
            saved.features[1].discriminate(form).unwrap().mark(),
            &second
        );
        assert!(matches!(
            saved.features[2].discriminate(form),
            Err(FormationError::MissingMark(_))
        ));
    }

    #[test]
    fn a_new_form_can_refuse_the_provider_even_when_its_expression_runs() {
        let root = cat().as_feature("is_cat").unwrap();
        let form = MeaningSchema::new().flag("kind");
        assert!(root.discriminate(&form).is_err());
        let next = root.derive_under(&form, "other", |x| x.not()).unwrap();
        assert!(matches!(
            next.predict(&cases()),
            Err(MetaFrameError::RefusedPrediction { feature, reason: RefusalReason::Inappropriate, .. })
                if feature == "is_cat"
        ));
    }

    #[test]
    fn set_operations_combine_the_extensions_and_retain_the_predicates() {
        use SetOperation::*;
        let cat = cat();
        let form = cat.schema.clone().unwrap();
        let kitten = Model::of_sort("young", form.clone(), "kind", "kitten").unwrap();
        for (op, kitten_answer, cat_answer) in [
            (Intersection, true, false),
            (Union, true, true),
            (Difference, false, true),
            (Symmetric, false, true),
        ] {
            let set = cat.combine(op, &kitten, "member").unwrap();
            let frame = set.as_model("test", Plan::from_var("cases")).unwrap();
            assert_eq!(frame.review().links.len(), 2);
            assert_eq!(frame.judgment("is_cat").unwrap().featstruct, cat.essence);
            assert_eq!(frame.judgment("young").unwrap().featstruct, kitten.essence);
            assert!(frame.judgment("member").unwrap().featstruct.is_none());
            let answer = frame.predict(&cases()).unwrap();
            assert_eq!(
                Rows::of_base("test", "cases", &answer)
                    .opt_bool("member")
                    .unwrap(),
                [Some(kitten_answer), Some(cat_answer), None, Some(false)]
            );
        }
        // In the reverse order, symmetric difference still includes adult cats.
        let reverse = kitten
            .combine(Symmetric, &cat, "reverse")
            .unwrap()
            .predict(&cases())
            .unwrap();
        assert_eq!(
            Rows::of_base("test", "cases", &reverse)
                .opt_bool("reverse")
                .unwrap(),
            [Some(false), Some(true), None, Some(false)]
        );
        let empty = cat
            .combine(Difference, &cat, "empty")
            .unwrap()
            .predict(&cases())
            .unwrap();
        assert_eq!(
            Rows::of_base("test", "cases", &empty)
                .opt_bool("empty")
                .unwrap(),
            [Some(false), Some(false), None, Some(false)]
        );
        let mut changed = kitten.clone();
        changed.schema = Some(form.flag("extra"));
        assert!(matches!(
            cat.combine(Union, &changed, "mixed"),
            Err(MetaFrameError::InvalidDerivation { .. })
        ));
        let mut duplicate = kitten;
        duplicate.spec = cat.spec.clone();
        assert!(matches!(
            cat.combine(Union, &duplicate, "mixed"),
            Err(MetaFrameError::DuplicateFeatureName { .. })
        ));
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
