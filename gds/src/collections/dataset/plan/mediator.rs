//! Relations actually established by a Plan's stage admission.

use crate::collections::dataset::feature::mediator::{
    FeatureMediatingBinding, MediatorId, RationalMediatingFrame,
};

use super::component::Plan;
use super::decision::Admission;
use super::prep::ModelEssence;

impl Plan {
    /// Report the stage's component relations from the actual admission result.
    /// This report observes the controller's decisions; it does not make them.
    pub(crate) fn mediation(
        &self,
        essence: &ModelEssence,
        admission: &Admission,
    ) -> RationalMediatingFrame {
        let proposals = essence.features.iter().enumerate().map(|(index, marked)| {
            marked
                .feature
                .name()
                .map(str::to_owned)
                .unwrap_or_else(|| format!("feature-{index}"))
        });
        RationalMediatingFrame::from_admission(
            &essence.spec.id.0,
            self.name(),
            proposals,
            admission,
        )
    }
}

impl RationalMediatingFrame {
    /// Conditioning applies to every proposal. Projection records admission.
    /// Feature names address the same proposals as the admission report.
    pub(crate) fn from_admission(
        model: &str,
        plan: Option<&str>,
        proposals: impl Iterator<Item = String>,
        admission: &Admission,
    ) -> Self {
        let plan_id = MediatorId::plan(
            plan.map(str::to_owned)
                .unwrap_or_else(|| format!("{model}:plan")),
        );
        let mut frame = Self::new();
        for label in proposals {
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
