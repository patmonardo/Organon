//! Relations actually established by a Plan's stage admission.

use crate::collections::dataset::feature::mediator::{
    FeatureMediatingBinding, MediatorId, RationalMediatingFrame,
};

use super::decision::Admission;
use super::component::Plan;
use super::prep::ModelEssence;

impl Plan {
    /// Report the stage's component relations from the actual admission result.
    /// This report observes the controller's decisions; it does not make them.
    pub(crate) fn mediation(
        &self,
        essence: &ModelEssence,
        admission: &Admission,
    ) -> RationalMediatingFrame {
        let model = essence.spec.id.0.as_str();
        let plan_id = MediatorId::plan(
            self.name()
                .map(str::to_string)
                .unwrap_or_else(|| format!("{model}:plan")),
        );
        let mut frame = RationalMediatingFrame::new();
        for (index, marked) in essence.features.iter().enumerate() {
            let label = marked
                .feature
                .name()
                .map(str::to_string)
                .unwrap_or_else(|| format!("feature-{index}"));
            let feature = MediatorId::feature(label.clone());
            frame = frame.with_binding(
                FeatureMediatingBinding::from_model(MediatorId::model(model), feature.clone())
                    .binding,
            );
            if admission.is_admitted(&label) {
                frame = frame.with_binding(
                    FeatureMediatingBinding::toward_plan(feature, plan_id.clone()).binding,
                );
            }
        }
        frame
    }
}
