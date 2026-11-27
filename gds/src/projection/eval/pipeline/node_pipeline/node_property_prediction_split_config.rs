use crate::config::validation::ConfigError;
use crate::ml::splitting::FractionSplitter;
use crate::projection::eval::pipeline::non_empty_set_validation::{
    validate_node_set_size, MIN_SET_SIZE, MIN_TRAIN_SET_SIZE,
};
use std::collections::HashMap;

/// Configuration for splitting node property prediction datasets.
///
/// Defines how to split the graph nodes into training, test, and validation sets
/// for node property prediction pipelines (classification and regression).
#[derive(Debug, Clone, PartialEq)]
pub struct NodePropertyPredictionSplitConfig {
    test_fraction: f64,
    validation_folds: usize,
}

impl NodePropertyPredictionSplitConfig {
    /// Default configuration with 30% test set and 3-fold cross-validation.
    pub const DEFAULT_CONFIG: NodePropertyPredictionSplitConfig =
        NodePropertyPredictionSplitConfig {
            test_fraction: 0.3,
            validation_folds: 3,
        };

    /// Creates a new split configuration.
    ///
    /// # Arguments
    /// * `test_fraction` - Fraction of nodes for test set (0.0 to 1.0)
    /// * `validation_folds` - Number of cross-validation folds (minimum 2)
    pub fn new(test_fraction: f64, validation_folds: usize) -> Result<Self, String> {
        if !(0.0..=1.0).contains(&test_fraction) {
            return Err(format!(
                "test_fraction must be between 0.0 and 1.0, got {}",
                test_fraction
            ));
        }
        if validation_folds < 2 {
            return Err(format!(
                "validation_folds must be at least 2, got {}",
                validation_folds
            ));
        }
        Ok(Self {
            test_fraction,
            validation_folds,
        })
    }

    /// Returns the test fraction.
    pub fn test_fraction(&self) -> f64 {
        self.test_fraction
    }

    /// Returns the number of validation folds.
    pub fn validation_folds(&self) -> usize {
        self.validation_folds
    }

    /// Converts configuration to a map representation.
    pub fn to_map(&self) -> HashMap<String, String> {
        let mut map = HashMap::new();
        map.insert("testFraction".to_string(), self.test_fraction.to_string());
        map.insert(
            "validationFolds".to_string(),
            self.validation_folds.to_string(),
        );
        map
    }

    /// Validates that the split configuration produces valid set sizes.
    ///
    /// # Arguments
    /// * `node_count` - Total number of nodes in the graph
    ///
    /// # Returns
    /// `Err` if any split would produce an invalid set size
    pub fn validate_min_num_nodes_in_split_sets(&self, node_count: usize) -> Result<(), String> {
        let number_nodes_in_train_set = self.train_set_size(node_count);
        let number_nodes_in_test_set = node_count - number_nodes_in_train_set;
        let number_nodes_in_validation_set = number_nodes_in_train_set / self.validation_folds;

        validate_node_set_size(
            number_nodes_in_test_set,
            MIN_SET_SIZE,
            "test",
            "`testFraction` is too low",
        )
        .map_err(|e| e.to_string())?;

        validate_node_set_size(
            number_nodes_in_train_set,
            MIN_TRAIN_SET_SIZE,
            "train",
            "`testFraction` is too high",
        )
        .map_err(|e| e.to_string())?;

        validate_node_set_size(
            number_nodes_in_validation_set,
            MIN_SET_SIZE,
            "validation",
            "`validationFolds` or `testFraction` is too high",
        )
        .map_err(|e| e.to_string())?;

        Ok(())
    }

    pub fn validate(&self) -> Result<(), ConfigError> {
        if !(0.0..=1.0).contains(&self.test_fraction) {
            return Err(ConfigError::InvalidParameter {
                parameter: "testFraction".to_string(),
                reason: format!(
                    "testFraction must be between 0.0 and 1.0, got {}",
                    self.test_fraction
                ),
            });
        }
        if self.validation_folds < 2 {
            return Err(ConfigError::InvalidParameter {
                parameter: "validationFolds".to_string(),
                reason: format!(
                    "validationFolds must be at least 2, got {}",
                    self.validation_folds
                ),
            });
        }
        Ok(())
    }

    /// Returns the test set size for a given node count.
    pub fn test_set_size(&self, node_count: usize) -> usize {
        node_count - self.train_set_size(node_count)
    }

    /// Returns the training set size for a given node count.
    pub fn train_set_size(&self, node_count: usize) -> usize {
        FractionSplitter::train_size(node_count, 1.0 - self.test_fraction)
    }

    /// Returns the training set size for a single fold in cross-validation.
    pub fn fold_train_set_size(&self, node_count: usize) -> usize {
        let train_size = self.train_set_size(node_count);
        train_size - train_size.div_ceil(self.validation_folds)
    }

    /// Returns the test set size for a single fold in cross-validation.
    pub fn fold_test_set_size(&self, node_count: usize) -> usize {
        let train_size = self.train_set_size(node_count);
        // The Java reference currently uses `trainSetSize(nodeCount) * (1 / validationFolds())`,
        // which truncates `1 / validationFolds()` to zero for the default folds. Preserve the
        // intended split arithmetic here rather than matching that bug.
        train_size / self.validation_folds
    }
}

impl crate::config::ValidatedConfig for NodePropertyPredictionSplitConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        NodePropertyPredictionSplitConfig::validate(self)
    }
}

impl Default for NodePropertyPredictionSplitConfig {
    fn default() -> Self {
        Self::DEFAULT_CONFIG
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = NodePropertyPredictionSplitConfig::default();
        assert_eq!(config.test_fraction(), 0.3);
        assert_eq!(config.validation_folds(), 3);
    }

    #[test]
    fn test_new_config() {
        let config = NodePropertyPredictionSplitConfig::new(0.2, 5).unwrap();
        assert_eq!(config.test_fraction(), 0.2);
        assert_eq!(config.validation_folds(), 5);
    }

    #[test]
    fn test_invalid_test_fraction() {
        assert!(NodePropertyPredictionSplitConfig::new(-0.1, 3).is_err());
        assert!(NodePropertyPredictionSplitConfig::new(1.5, 3).is_err());
    }

    #[test]
    fn test_invalid_validation_folds() {
        assert!(NodePropertyPredictionSplitConfig::new(0.3, 1).is_err());
    }

    #[test]
    fn test_to_map() {
        let config = NodePropertyPredictionSplitConfig::new(0.25, 4).unwrap();
        let map = config.to_map();
        assert_eq!(map.get("testFraction"), Some(&"0.25".to_string()));
        assert_eq!(map.get("validationFolds"), Some(&"4".to_string()));
    }

    #[test]
    fn test_test_set_size() {
        let config = NodePropertyPredictionSplitConfig::new(0.3, 3).unwrap();
        assert_eq!(config.test_set_size(1000), 300);
        assert_eq!(config.test_set_size(100), 30);
    }

    #[test]
    fn test_train_set_size() {
        let config = NodePropertyPredictionSplitConfig::new(0.3, 3).unwrap();
        assert_eq!(config.train_set_size(1000), 700);
        assert_eq!(config.train_set_size(100), 70);
    }

    #[test]
    fn test_fold_train_set_size() {
        let config = NodePropertyPredictionSplitConfig::new(0.3, 3).unwrap();
        // Train set = 700, fold train = 700 * 2/3 = 466
        assert_eq!(config.fold_train_set_size(1000), 466);
    }

    #[test]
    fn test_fold_test_set_size() {
        let config = NodePropertyPredictionSplitConfig::new(0.3, 3).unwrap();
        // Train set = 700, fold test = 700 / 3 = 233
        assert_eq!(config.fold_test_set_size(1000), 233);
    }

    #[test]
    fn test_fold_test_set_size_preserves_intended_split_arithmetic() {
        let config = NodePropertyPredictionSplitConfig::default();

        assert_ne!(config.fold_test_set_size(1000), 0);
        assert_eq!(config.fold_test_set_size(1000), 233);
    }

    #[test]
    fn test_validate_sufficient_nodes() {
        let config = NodePropertyPredictionSplitConfig::new(0.3, 3).unwrap();
        assert!(config.validate_min_num_nodes_in_split_sets(1000).is_ok());
    }

    #[test]
    fn test_validate_insufficient_test_nodes() {
        let config = NodePropertyPredictionSplitConfig::new(0.0, 3).unwrap();
        assert!(config.validate_min_num_nodes_in_split_sets(50).is_err());
    }

    #[test]
    fn validation_uses_the_holdout_remainder_and_actual_training_count() {
        let small_holdout = NodePropertyPredictionSplitConfig::new(0.01, 3).unwrap();
        assert_eq!(small_holdout.train_set_size(50), 49);
        assert_eq!(small_holdout.test_set_size(50), 1);
        assert!(small_holdout
            .validate_min_num_nodes_in_split_sets(50)
            .is_ok());

        let large_holdout = NodePropertyPredictionSplitConfig::new(0.8, 3).unwrap();
        assert_eq!(large_holdout.train_set_size(11), 2);
        assert_eq!(large_holdout.test_set_size(11), 9);
        let error = large_holdout
            .validate_min_num_nodes_in_split_sets(11)
            .unwrap_err();
        assert!(error.contains("validation"), "{error}");
    }

    #[test]
    fn split_sizes_match_node_splitter_when_the_fraction_is_not_exact() {
        use crate::ml::node_regression::NodeSplitter;
        use crate::task::concurrency::Concurrency;
        use crate::task::progress::NoopProgressTracker;
        use std::sync::Arc;

        let config = NodePropertyPredictionSplitConfig::new(0.2, 3).unwrap();
        let splitter = NodeSplitter::new(
            Concurrency::single_threaded(),
            11,
            Arc::new(|id| id as i64),
            Arc::new(|id| id as usize),
        );
        let splits = splitter.split(
            config.test_fraction(),
            config.validation_folds(),
            Some(42),
            &mut NoopProgressTracker,
        );
        let outer = splits.outer_split();
        assert_eq!(outer.train_set().len(), 8);
        assert_eq!(outer.test_set().len(), 3);
        assert_eq!(config.train_set_size(11), outer.train_set().len());
        assert_eq!(config.test_set_size(11), outer.test_set().len());
        assert!(config.validate_min_num_nodes_in_split_sets(11).is_ok());
    }

    #[test]
    fn test_validate_insufficient_train_nodes() {
        let config = NodePropertyPredictionSplitConfig::new(0.99, 3).unwrap();
        // With 100 nodes, train set would be 1 node (< MIN_TRAIN_SET_SIZE == 2)
        assert!(config.validate_min_num_nodes_in_split_sets(100).is_err());
    }
}
