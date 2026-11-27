use crate::ml::metrics::Metric;
use crate::ml::metrics::MetricComparator;
use crate::ml::metrics::OutOfBagError;

#[derive(Debug, Clone, Copy)]
pub enum LinkMetric {
    AUCPR,
}

impl LinkMetric {
    pub fn parse_link_metric(name: &str) -> Box<dyn Metric> {
        if name == OutOfBagError::NAME {
            return Box::new(OutOfBagError::new());
        }

        match name {
            "AUCPR" => Box::new(LinkMetric::AUCPR),
            _ => panic!("Metrics must be strings"),
        }
    }

    pub fn compute(
        &self,
        signed_probabilities: &SignedProbabilities,
        negative_class_weight: f64,
    ) -> f64 {
        match self {
            LinkMetric::AUCPR => self.compute_aucpr(signed_probabilities, negative_class_weight),
        }
    }

    fn compute_aucpr(
        &self,
        signed_probabilities: &SignedProbabilities,
        negative_class_weight: f64,
    ) -> f64 {
        let positive_count = signed_probabilities.positive_count();

        if positive_count == 0 {
            return 0.0;
        }

        let mut true_positives = 0;
        let mut false_positives = 0;
        let mut area = 0.0;
        let mut prev_recall = 0.0;
        let mut prev_precision = 1.0;

        // Lower the decision threshold and include every example tied at that threshold.
        for tied_scores in signed_probabilities
            .probabilities()
            .chunk_by(|a, b| a.abs() == b.abs())
            .rev()
        {
            let positives = tied_scores
                .iter()
                .filter(|score| score.is_sign_positive())
                .count();
            true_positives += positives;
            false_positives += tied_scores.len() - positives;

            let recall = true_positives as f64 / positive_count as f64;
            let precision = if true_positives == 0 {
                0.0
            } else {
                true_positives as f64
                    / (true_positives as f64 + negative_class_weight * false_positives as f64)
            };

            area += (recall - prev_recall) * (precision + prev_precision) / 2.0;
            prev_recall = recall;
            prev_precision = precision;
        }

        area
    }
}

impl Metric for LinkMetric {
    fn name(&self) -> &str {
        match self {
            LinkMetric::AUCPR => "AUCPR",
        }
    }

    fn comparator(&self) -> MetricComparator {
        MetricComparator::Natural
    }
}

#[derive(Debug, Clone)]
pub struct SignedProbabilities {
    probabilities: Vec<f64>,
    positive_count: usize,
    negative_count: usize,
}

impl SignedProbabilities {
    pub const ALMOST_ZERO: f64 = 1e-100;

    pub fn new(mut probabilities: Vec<f64>, positive_count: usize, negative_count: usize) -> Self {
        probabilities.sort_by(|a, b| a.abs().total_cmp(&b.abs()));
        Self {
            probabilities,
            positive_count,
            negative_count,
        }
    }

    pub fn positive_count(&self) -> usize {
        self.positive_count
    }

    pub fn negative_count(&self) -> usize {
        self.negative_count
    }

    pub fn probabilities(&self) -> &[f64] {
        &self.probabilities
    }
}

pub struct SignedProbabilitiesBuilder {
    probabilities: Vec<f64>,
    positive_count: usize,
    negative_count: usize,
}

impl SignedProbabilitiesBuilder {
    pub fn new(concurrency: usize) -> Self {
        Self {
            probabilities: Vec::with_capacity(concurrency),
            positive_count: 0,
            negative_count: 0,
        }
    }

    pub fn add_probability(&mut self, prob: f64, is_positive: bool) {
        let prob = if prob == 0.0 {
            SignedProbabilities::ALMOST_ZERO
        } else {
            prob
        };
        self.probabilities
            .push(if is_positive { prob } else { -prob });
        if is_positive {
            self.positive_count += 1;
        } else {
            self.negative_count += 1;
        }
    }

    pub fn build(self) -> SignedProbabilities {
        SignedProbabilities::new(self.probabilities, self.positive_count, self.negative_count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn aucpr(scores: &[(f64, bool)], negative_weight: f64) -> f64 {
        let mut builder = SignedProbabilitiesBuilder::new(1);
        for &(score, positive) in scores {
            builder.add_probability(score, positive);
        }
        LinkMetric::AUCPR.compute(&builder.build(), negative_weight)
    }

    #[test]
    fn aucpr_ranks_high_scores_first() {
        assert_eq!(aucpr(&[(0.9, true), (0.1, false)], 1.0), 1.0);
        assert_eq!(aucpr(&[(0.9, false), (0.1, true)], 1.0), 0.25);
        assert_eq!(aucpr(&[(0.2, false)], 1.0), 0.0);
    }

    #[test]
    fn aucpr_groups_ties_including_zero_scores() {
        assert_eq!(aucpr(&[(0.0, true), (0.0, false)], 1.0), 0.75);
        assert_eq!(aucpr(&[(0.0, false), (0.0, true)], 1.0), 0.75);
    }

    #[test]
    fn aucpr_matches_reference_negative_class_weight() {
        let scores = [(1.0, true), (0.75, false), (0.5, false), (0.25, true)];
        let expected = 0.5 + 0.25 * (1.0 / 21.0 + 2.0 / 22.0);
        assert!((aucpr(&scores, 10.0) - expected).abs() < 1e-15);
    }
}
