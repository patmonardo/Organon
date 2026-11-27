use crate::ml::metrics::EvaluationScores;
use crate::ml::metrics::Metric;
use crate::ml::metrics::MetricComparator;
use crate::ml::metrics::ModelCandidateStats;
use std::cmp::Ordering;
use std::collections::HashMap;

#[derive(Debug, Clone)]
struct MetricSpec {
    name: String,
    comparator: MetricComparator,
}

/// Statistics collected during model training
#[derive(Debug, Clone)]
pub struct TrainingStatistics {
    model_candidate_stats: Vec<ModelCandidateStats>,
    metrics: Vec<MetricSpec>,
    test_scores: HashMap<String, f64>,
    outer_train_scores: HashMap<String, f64>,
}

impl TrainingStatistics {
    /// Creates a new TrainingStatistics with the given metrics
    pub fn new(metrics: &[Box<dyn Metric>]) -> Self {
        let metric_specs = metrics
            .iter()
            .map(|m| MetricSpec {
                name: m.name().to_string(),
                comparator: m.comparator(),
            })
            .collect();
        Self {
            model_candidate_stats: Vec::new(),
            metrics: metric_specs,
            test_scores: HashMap::new(),
            outer_train_scores: HashMap::new(),
        }
    }

    /// Returns the main evaluation metric name
    pub fn evaluation_metric(&self) -> &str {
        &self.metrics.first().expect("No metrics defined").name
    }

    pub fn evaluation_comparator(&self) -> MetricComparator {
        self.metrics.first().expect("No metrics defined").comparator
    }

    /// Adds statistics for a model candidate
    pub fn add_candidate_stats(&mut self, statistics: ModelCandidateStats) {
        self.model_candidate_stats.push(statistics);
    }

    /// Adds a test score for a metric
    pub fn add_test_score(&mut self, metric_name: String, score: f64) {
        self.test_scores.insert(metric_name, score);
    }

    /// Adds an outer train score for a metric
    pub fn add_outer_train_score(&mut self, metric_name: String, score: f64) {
        self.outer_train_scores.insert(metric_name, score);
    }

    /// Gets the finite main validation score for a trial, if it was recorded.
    pub fn get_main_metric(&self, trial: usize) -> Option<f64> {
        let metric = self.metrics.first()?;
        self.model_candidate_stats
            .get(trial)?
            .validation_stats
            .get(&metric.name)
            .map(|scores| scores.avg)
            .filter(|score| score.is_finite())
    }

    /// Gets the validation metrics averages for a trial
    pub fn validation_metrics_avg(&self, trial: usize) -> HashMap<String, f64> {
        self.extract_average(&self.model_candidate_stats[trial].validation_stats)
    }

    /// Gets the training metrics averages for a trial
    pub fn train_metrics_avg(&self, trial: usize) -> HashMap<String, f64> {
        self.extract_average(&self.model_candidate_stats[trial].training_stats)
    }

    /// Gets the test metrics for the winning model
    pub fn winning_model_test_metrics(&self) -> &HashMap<String, f64> {
        &self.test_scores
    }

    /// Gets the outer train metrics for the winning model
    pub fn winning_model_outer_train_metrics(&self) -> &HashMap<String, f64> {
        &self.outer_train_scores
    }

    /// Selects a finite score and its trial together. Exact ties keep the earlier trial.
    pub fn best_trial(&self) -> Option<(usize, f64)> {
        let comparator = self.metrics.first()?.comparator;
        let mut best = None;
        for trial in 0..self.model_candidate_stats.len() {
            if let Some(score) = self.get_main_metric(trial) {
                if best.is_none_or(|(_, best_score)| {
                    comparator.compare(score, best_score) == Ordering::Greater
                }) {
                    best = Some((trial, score));
                }
            }
        }
        best
    }

    /// Gets the index of the best trial.
    pub fn best_trial_idx(&self) -> usize {
        self.best_trial()
            .expect("No finite main validation score")
            .0
    }

    /// Gets the score of the best trial.
    pub fn best_trial_score(&self) -> f64 {
        self.best_trial()
            .expect("No finite main validation score")
            .1
    }

    /// Gets the best candidate's statistics
    pub fn best_candidate(&self) -> &ModelCandidateStats {
        &self.model_candidate_stats[self.best_trial_idx()]
    }

    /// Gets the parameters of the best model
    pub fn best_parameters(&self) -> &serde_json::Value {
        &self.best_candidate().trainer_config
    }

    /// Converts the statistics to a map representation
    pub fn to_map(&self) -> HashMap<String, serde_json::Value> {
        let mut map = HashMap::new();
        map.insert("bestParameters".to_string(), self.best_parameters().clone());
        map.insert(
            "bestTrial".to_string(),
            serde_json::to_value(self.best_trial_idx() + 1).unwrap(),
        );
        map.insert(
            "modelCandidates".to_string(),
            serde_json::to_value(
                self.model_candidate_stats
                    .iter()
                    .map(ModelCandidateStats::to_map)
                    .collect::<Vec<_>>(),
            )
            .unwrap(),
        );
        map
    }

    fn extract_average(
        &self,
        stats_map: &HashMap<String, EvaluationScores>,
    ) -> HashMap<String, f64> {
        stats_map
            .iter()
            .map(|(metric, scores)| (metric.clone(), scores.avg))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ml::metrics::regression::RegressionMetric;
    use crate::ml::metrics::OutOfBagError;
    use serde_json::json;

    fn candidate(score: Option<f64>) -> ModelCandidateStats {
        let validation_stats = score
            .map(|score| {
                HashMap::from([(
                    RegressionMetric::MeanSquaredError.name().to_string(),
                    EvaluationScores::new(score, score, score),
                )])
            })
            .unwrap_or_default();
        ModelCandidateStats::new(json!({}), HashMap::new(), validation_stats)
    }

    #[test]
    fn best_trial_keeps_score_and_index_together_even_below_epsilon() {
        let mut stats = TrainingStatistics::new(&[Box::new(RegressionMetric::MeanSquaredError)]);
        for (trial, score) in [Some(1e-17), Some(0.0), Some(0.0)].into_iter().enumerate() {
            let mut candidate = candidate(score);
            candidate.trainer_config = json!({"trial": trial});
            stats.add_candidate_stats(candidate);
        }
        assert_eq!(stats.best_trial(), Some((1, 0.0)));
        assert_eq!(stats.best_parameters(), &json!({"trial": 1}));
        assert_eq!(stats.to_map()["bestTrial"], json!(2));
    }

    #[test]
    fn missing_and_nonfinite_scores_do_not_rank() {
        let mut stats = TrainingStatistics::new(&[Box::new(RegressionMetric::MeanSquaredError)]);
        stats.add_candidate_stats(candidate(None));
        stats.add_candidate_stats(candidate(Some(f64::NAN)));
        stats.add_candidate_stats(candidate(Some(f64::INFINITY)));
        assert_eq!(stats.best_trial(), None);

        stats.add_candidate_stats(candidate(Some(0.2)));
        assert_eq!(stats.best_trial(), Some((3, 0.2)));
    }

    #[test]
    fn out_of_bag_error_selects_the_forest_with_fewer_mistakes() {
        let mut stats = TrainingStatistics::new(&[Box::new(OutOfBagError::new())]);
        for error in [0.3, 0.1] {
            stats.add_candidate_stats(ModelCandidateStats::new(
                json!({}),
                HashMap::new(),
                HashMap::from([(
                    OutOfBagError::NAME.to_string(),
                    EvaluationScores::new(error, error, error),
                )]),
            ));
        }
        assert_eq!(stats.best_trial(), Some((1, 0.1)));
    }
}
