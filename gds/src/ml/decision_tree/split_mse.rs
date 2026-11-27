//! Split mean squared error impurity criterion for regression.
//!

use crate::collections::{HugeDoubleArray, HugeLongArray};
use crate::ml::decision_tree::{ImpurityCriterion, ImpurityData, ImpurityDataAny};
use crate::task::memory::Estimate;
use std::any::Any;
use std::sync::Arc;

#[derive(Clone)]
pub struct SplitMeanSquaredError {
    targets: Arc<HugeDoubleArray>,
}

impl SplitMeanSquaredError {
    pub fn new(targets: Arc<HugeDoubleArray>) -> Self {
        Self { targets }
    }

    pub fn memory_estimation() -> usize {
        Estimate::size_of_instance("SplitMeanSquaredError")
    }
}

impl ImpurityCriterion for SplitMeanSquaredError {
    fn group_impurity(
        &self,
        group: &HugeLongArray,
        start_idx: usize,
        size: usize,
    ) -> Box<dyn ImpurityData> {
        let mut impurity = MSEImpurityData::new(0.0, 0.0, 0.0, 0);
        for i in start_idx..(start_idx + size) {
            impurity.add(self.targets.get(group.get(i) as usize));
        }

        Box::new(impurity)
    }

    fn incremental_impurity(
        &self,
        feature_vector_idx: usize,
        impurity_data: &mut dyn ImpurityData,
    ) {
        let mse_impurity_data = impurity_data
            .as_any_mut()
            .downcast_mut::<MSEImpurityData>()
            .expect("Expected MSEImpurityData");

        mse_impurity_data.add(self.targets.get(feature_vector_idx));
    }

    fn decremental_impurity(
        &self,
        feature_vector_idx: usize,
        impurity_data: &mut dyn ImpurityData,
    ) {
        let mse_impurity_data = impurity_data
            .as_any_mut()
            .downcast_mut::<MSEImpurityData>()
            .expect("Expected MSEImpurityData");

        mse_impurity_data.remove(self.targets.get(feature_vector_idx));
    }

    fn clone_box(&self) -> Box<dyn ImpurityCriterion> {
        Box::new(self.clone())
    }
}

#[derive(Clone, Copy)]
struct CenteredVariance {
    origin: f64,
    mean: f64,
    squared_deviations: f64,
}

#[derive(Clone, Copy)]
pub struct MSEImpurityData {
    impurity: f64,
    sum_of_squares: f64,
    sum: f64,
    group_size: usize,
    centered: Option<CenteredVariance>,
}

impl MSEImpurityData {
    pub fn new(impurity: f64, sum_of_squares: f64, sum: f64, group_size: usize) -> Self {
        Self {
            impurity,
            sum_of_squares,
            sum,
            group_size,
            centered: None,
        }
    }

    pub fn memory_estimation() -> usize {
        std::mem::size_of::<Self>()
    }

    pub fn sum(&self) -> f64 {
        self.sum
    }

    pub fn set_sum(&mut self, sum: f64) {
        self.sum = sum;
        self.centered = None;
    }

    pub fn sum_of_squares(&self) -> f64 {
        self.sum_of_squares
    }

    pub fn set_sum_of_squares(&mut self, sum_of_squares: f64) {
        self.sum_of_squares = sum_of_squares;
        self.centered = None;
    }

    pub fn set_impurity(&mut self, impurity: f64) {
        self.impurity = impurity;
    }

    pub fn set_group_size(&mut self, group_size: usize) {
        self.group_size = group_size;
        self.centered = None;
    }

    fn centered_variance(&self) -> CenteredVariance {
        self.centered.unwrap_or_else(|| {
            // A caller can supply raw statistics through the public constructor or setters.
            let mean = self.sum / self.group_size as f64;
            CenteredVariance {
                origin: mean,
                mean: 0.0,
                squared_deviations: (self.sum_of_squares - self.sum * mean)
                    .clamp(0.0, f64::INFINITY),
            }
        })
    }

    fn add(&mut self, value: f64) {
        if self.group_size == 0 {
            // Center the Welford recurrence at the first target to retain small deviations
            // even when representing a running mean at the original scale would round them away.
            let squared_deviations = if value.is_finite() { 0.0 } else { f64::NAN };
            *self = Self::new(squared_deviations, value * value, value, 1);
            self.centered = Some(CenteredVariance {
                origin: value,
                mean: 0.0,
                squared_deviations,
            });
            return;
        }

        let mut centered = self.centered_variance();
        self.group_size += 1;
        let value_from_origin = value - centered.origin;
        let delta = value_from_origin - centered.mean;
        centered.mean += delta / self.group_size as f64;
        centered.squared_deviations += delta * (value_from_origin - centered.mean);
        self.sum += value;
        self.sum_of_squares += value * value;
        self.impurity = centered.squared_deviations / self.group_size as f64;
        self.centered = Some(centered);
    }

    fn remove(&mut self, value: f64) {
        assert!(
            self.group_size > 0,
            "Cannot remove a target from an empty group"
        );
        if self.group_size == 1 {
            *self = Self::new(0.0, 0.0, 0.0, 0);
            return;
        }

        let mut centered = self.centered_variance();
        self.group_size -= 1;
        let value_from_origin = value - centered.origin;
        let delta = value_from_origin - centered.mean;
        centered.mean -= delta / self.group_size as f64;
        let squared_deviations =
            centered.squared_deviations - delta * (value_from_origin - centered.mean);
        // Removing a sample can leave a tiny negative roundoff remainder.
        centered.squared_deviations = squared_deviations.clamp(0.0, f64::INFINITY);
        if self.group_size == 1 && centered.squared_deviations.is_finite() {
            centered.squared_deviations = 0.0;
        }
        self.sum -= value;
        self.sum_of_squares -= value * value;
        self.impurity = centered.squared_deviations / self.group_size as f64;
        self.centered = Some(centered);
    }
}

impl ImpurityData for MSEImpurityData {
    fn impurity(&self) -> f64 {
        self.impurity
    }

    fn group_size(&self) -> usize {
        self.group_size
    }

    fn copy_to(&self, target: &mut dyn ImpurityData) {
        let target_mse = target
            .as_any_mut()
            .downcast_mut::<MSEImpurityData>()
            .expect("Expected MSEImpurityData");
        *target_mse = *self;
    }
}

impl ImpurityDataAny for MSEImpurityData {
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ml::decision_tree::{
        DecisionTreeRegressorTrainer, DecisionTreeTrainer, DecisionTreeTrainerConfig, FeatureBagger,
    };
    use crate::ml::models::Features;

    struct Rows([f64; 4]);

    impl Features for Rows {
        fn size(&self) -> usize {
            self.0.len()
        }

        fn get(&self, id: usize) -> &[f64] {
            &self.0[id..id + 1]
        }
    }

    #[test]
    fn adding_a_common_offset_preserves_regression_impurity_and_split() {
        let features = Rows([0.0, 1.0, 2.0, 3.0]);
        let indices = [0, 1, 2, 3];
        let group = HugeLongArray::from_vec(indices.to_vec());

        for offset in [0.0, 1e12] {
            let targets =
                HugeDoubleArray::from_vec(vec![offset, offset, offset + 1.0, offset + 1.0]);
            let criterion = SplitMeanSquaredError::new(Arc::new(targets.clone()));
            let mut state = criterion.group_impurity(&group, 0, group.size());
            assert!((state.impurity() - 0.25).abs() < 1e-12);

            criterion.decremental_impurity(0, state.as_mut());
            assert!((state.impurity() - 2.0 / 9.0).abs() < 1e-12);
            criterion.decremental_impurity(1, state.as_mut());
            assert!(state.impurity().abs() < 1e-12);
            criterion.incremental_impurity(1, state.as_mut());
            assert!((state.impurity() - 2.0 / 9.0).abs() < 1e-12);

            let config = DecisionTreeTrainerConfig::builder()
                .max_depth(1)
                .build()
                .unwrap();
            let mut trainer = DecisionTreeRegressorTrainer::new(
                targets,
                &features,
                config,
                FeatureBagger::new(1, 1, 1.0),
            );
            let tree = trainer.train(&indices);
            assert_eq!(tree.root.threshold_value(), 1.5);
            for (id, expected) in [0.0, 0.0, 1.0, 1.0].into_iter().enumerate() {
                assert_eq!(*tree.predict(features.get(id)) - offset, expected);
            }
        }
    }
}
