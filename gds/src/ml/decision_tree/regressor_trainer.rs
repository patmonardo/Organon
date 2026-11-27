use crate::collections::HugeDoubleArray;
use crate::ml::decision_tree::{
    DecisionTreeTrainer, DecisionTreeTrainerConfig, FeatureBagger, Group, ImpurityCriterion,
    MSEImpurityData, SplitMeanSquaredError, TreeNode,
};
use crate::ml::models::Features;
use std::sync::Arc;

pub struct DecisionTreeRegressorTrainer<'a> {
    targets: Arc<HugeDoubleArray>,
    features: &'a dyn Features,
    config: DecisionTreeTrainerConfig,
    feature_bagger: FeatureBagger,
}

impl<'a> DecisionTreeRegressorTrainer<'a> {
    pub fn new(
        targets: HugeDoubleArray,
        features: &'a dyn Features,
        config: DecisionTreeTrainerConfig,
        feature_bagger: FeatureBagger,
    ) -> Self {
        Self::with_shared_targets(Arc::new(targets), features, config, feature_bagger)
    }

    pub(crate) fn with_shared_targets(
        targets: Arc<HugeDoubleArray>,
        features: &'a dyn Features,
        config: DecisionTreeTrainerConfig,
        feature_bagger: FeatureBagger,
    ) -> Self {
        assert_eq!(targets.size(), features.size());

        Self {
            targets,
            features,
            config,
            feature_bagger,
        }
    }

    pub fn memory_estimation(
        config: &DecisionTreeTrainerConfig,
        number_of_training_samples: usize,
    ) -> usize {
        std::mem::size_of::<Self>()
            + Self::estimate_tree(
                config,
                number_of_training_samples,
                TreeNode::<f64>::leaf_memory_estimation(),
                MSEImpurityData::memory_estimation(),
            )
    }
}

impl<'a> DecisionTreeTrainer<f64> for DecisionTreeRegressorTrainer<'a> {
    fn impurity_criterion(&self) -> Box<dyn ImpurityCriterion> {
        Box::new(SplitMeanSquaredError::new(self.targets.clone()))
    }

    fn features(&self) -> &dyn Features {
        self.features
    }

    fn config(&self) -> &DecisionTreeTrainerConfig {
        &self.config
    }

    fn feature_bagger(&self) -> &FeatureBagger {
        &self.feature_bagger
    }

    fn to_terminal(&self, group: &Group) -> f64 {
        let array = group.array();
        let mut sum = 0.0;
        for i in group.start_idx()..(group.start_idx() + group.size()) {
            sum += self.targets.get(array.get(i) as usize);
        }
        sum / group.size() as f64
    }
}
