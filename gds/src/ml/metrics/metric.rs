use serde::Deserialize;
use serde::Serialize;
use serde_json::json;
use std::cmp::Ordering;
use std::collections::HashMap;

use super::classification::ClassificationMetric;

pub trait Metric: Send + Sync {
    fn name(&self) -> &str;
    fn comparator(&self) -> MetricComparator;

    fn as_classification_metric(&self) -> Option<&dyn ClassificationMetric> {
        None
    }

    fn is_model_specific(&self) -> bool {
        false
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetricComparator {
    Natural, // Higher is better
    Inverse, // Lower is better
}

impl MetricComparator {
    pub fn compare(&self, a: f64, b: f64) -> Ordering {
        match self {
            Self::Natural => a.partial_cmp(&b).unwrap_or(Ordering::Equal),
            Self::Inverse => b.partial_cmp(&a).unwrap_or(Ordering::Equal),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationScores {
    pub avg: f64,
    pub min: f64,
    pub max: f64,
}

impl EvaluationScores {
    pub fn new(avg: f64, min: f64, max: f64) -> Self {
        Self { avg, min, max }
    }

    pub fn to_map(&self) -> serde_json::Value {
        serde_json::json!({
            "avg": self.avg,
            "min": self.min,
            "max": self.max,
        })
    }
}

pub trait MetricConsumer {
    fn consume(&mut self, metric: &dyn Metric, value: f64);
}

#[derive(Debug, Default)]
pub struct ModelStatsBuilder {
    metrics: HashMap<String, MetricAggregate>,
    num_splits: usize,
}

#[derive(Debug)]
struct MetricAggregate {
    min: f64,
    max: f64,
    sum: f64,
    reports: usize,
}

impl MetricAggregate {
    fn new(value: f64) -> Self {
        Self {
            min: value,
            max: value,
            sum: value,
            reports: 1,
        }
    }

    fn scores(&self, expected_reports: usize) -> Option<EvaluationScores> {
        if self.reports != expected_reports || !self.sum.is_finite() {
            return None;
        }
        Some(EvaluationScores::new(
            self.sum / self.reports as f64,
            self.min,
            self.max,
        ))
    }
}

impl ModelStatsBuilder {
    pub fn new(num_splits: usize) -> Self {
        Self {
            metrics: HashMap::new(),
            num_splits,
        }
    }

    pub fn update(&mut self, metric: &dyn Metric, value: f64) {
        self.add_score(metric.name(), value);
    }

    /// Adds one observation per metric from a single fold.
    /// Missing, duplicate, and non-finite reports leave the trial metric incomplete.
    pub(crate) fn add_fold(&mut self, fold: &Self) {
        debug_assert_eq!(fold.num_splits, 1);
        for (name, total) in &fold.metrics {
            if let Some(scores) = total.scores(1) {
                self.add_score(name, scores.avg);
            }
        }
    }

    pub fn build(&self) -> HashMap<String, EvaluationScores> {
        self.metrics
            .iter()
            .filter_map(|(name, total)| {
                total
                    .scores(self.num_splits)
                    .map(|scores| (name.clone(), scores))
            })
            .collect()
    }

    pub fn build_for(&self, metric: &dyn Metric) -> Option<EvaluationScores> {
        self.metrics.get(metric.name())?.scores(self.num_splits)
    }

    fn add_score(&mut self, name: &str, value: f64) {
        self.metrics
            .entry(name.to_string())
            .and_modify(|total| {
                total.min = total.min.min(value);
                total.max = total.max.max(value);
                total.sum += value;
                total.reports += 1;
            })
            .or_insert_with(|| MetricAggregate::new(value));
    }
}

impl MetricConsumer for ModelStatsBuilder {
    fn consume(&mut self, metric: &dyn Metric, value: f64) {
        self.update(metric, value);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelCandidateStats {
    pub trainer_config: serde_json::Value,
    pub training_stats: HashMap<String, EvaluationScores>,
    pub validation_stats: HashMap<String, EvaluationScores>,
}

impl ModelCandidateStats {
    pub fn new(
        trainer_config: serde_json::Value,
        training_stats: HashMap<String, EvaluationScores>,
        validation_stats: HashMap<String, EvaluationScores>,
    ) -> Self {
        Self {
            trainer_config,
            training_stats,
            validation_stats,
        }
    }

    pub fn to_map(&self) -> serde_json::Value {
        serde_json::json!({
            "parameters": self.trainer_config,
            "metrics": self.render_metrics_with(None, None),
        })
    }

    pub fn render_metrics(&self) -> serde_json::Value {
        self.render_metrics_with(None, None)
    }

    pub fn render_metrics_with(
        &self,
        test_metrics: Option<&HashMap<String, f64>>,
        outer_train_metrics: Option<&HashMap<String, f64>>,
    ) -> serde_json::Value {
        let mut metrics = serde_json::Map::new();
        let mut keys: Vec<String> = self
            .training_stats
            .keys()
            .chain(self.validation_stats.keys())
            .cloned()
            .collect();
        keys.sort();
        keys.dedup();

        for metric in keys {
            let mut result = serde_json::Map::new();
            if let Some(scores) = self.training_stats.get(&metric) {
                result.insert("train".to_string(), scores.to_map());
            }
            if let Some(scores) = self.validation_stats.get(&metric) {
                result.insert("validation".to_string(), scores.to_map());
            }
            if let Some(test) = test_metrics.and_then(|m| m.get(&metric)) {
                result.insert("test".to_string(), json!(test));
            }
            if let Some(outer) = outer_train_metrics.and_then(|m| m.get(&metric)) {
                result.insert("outerTrain".to_string(), json!(outer));
            }

            metrics.insert(metric, serde_json::Value::Object(result));
        }

        serde_json::Value::Object(metrics)
    }
}
