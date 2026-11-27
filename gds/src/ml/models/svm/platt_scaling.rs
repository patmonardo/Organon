#[derive(Clone, Debug)]
pub struct PlattScaler {
    a: f64,
    b: f64,
    score_scale: f64,
}

impl Default for PlattScaler {
    fn default() -> Self {
        Self::new(1.0, 0.0)
    }
}

impl PlattScaler {
    pub fn new(a: f64, b: f64) -> Self {
        Self {
            a,
            b,
            score_scale: 1.0,
        }
    }

    pub(super) fn from_class_counts(positive: usize, negative: usize) -> Self {
        let log_odds = ((positive as f64 + 1.0) / (negative as f64 + 1.0)).ln();
        Self::new(0.0, log_odds)
    }

    pub fn fit(scores: &[f64], labels: &[f64]) -> Self {
        assert_eq!(
            scores.len(),
            labels.len(),
            "Platt scores and labels differ in length"
        );
        assert!(
            scores.iter().all(|score| score.is_finite()),
            "Nonfinite Platt score"
        );
        assert!(
            labels.iter().all(|label| label.is_finite()),
            "Nonfinite Platt label"
        );
        let positive_count = labels.iter().filter(|&&label| label > 0.0).count();
        let negative_count = labels.len().saturating_sub(positive_count);

        if scores.is_empty() || positive_count == 0 || negative_count == 0 {
            return Self::from_class_counts(positive_count, negative_count);
        }

        let positive_target = (positive_count as f64 + 1.0) / (positive_count as f64 + 2.0);
        let negative_target = 1.0 / (negative_count as f64 + 2.0);
        let targets = labels
            .iter()
            .map(|&label| {
                if label > 0.0 {
                    positive_target
                } else {
                    negative_target
                }
            })
            .collect::<Vec<f64>>();

        let score_scale = scores.iter().map(|score| score.abs()).fold(0.0, f64::max);
        let score_scale = if score_scale == 0.0 { 1.0 } else { score_scale };
        let scores: Vec<_> = scores.iter().map(|score| score / score_scale).collect();

        // This implementation uses sigmoid(A * score + B).
        let Self { mut a, mut b, .. } = Self::from_class_counts(positive_count, negative_count);
        let loss = |a: f64, b: f64| {
            scores
                .iter()
                .zip(&targets)
                .map(|(&score, &target)| logistic_loss(a * score + b, target))
                .sum::<f64>()
        };
        let mut current_loss = loss(a, b);
        let lambda = 1e-12;

        for _ in 0..100 {
            let mut g_a = 0.0;
            let mut g_b = 0.0;
            let mut h_aa = lambda;
            let mut h_ab = 0.0;
            let mut h_bb = lambda;

            for (&score, &target) in scores.iter().zip(targets.iter()) {
                let probability = sigmoid(a * score + b);
                let error = probability - target;
                let weight = probability * sigmoid(-(a * score + b));

                g_a += error * score;
                g_b += error;
                h_aa += weight * score * score;
                h_ab += weight * score;
                h_bb += weight;
            }

            if g_a.abs() < 1e-5 && g_b.abs() < 1e-5 {
                break;
            }

            let determinant = h_aa * h_bb - h_ab * h_ab;
            if determinant <= 0.0 || !determinant.is_finite() {
                break;
            }

            let delta_a = (h_bb * g_a - h_ab * g_b) / determinant;
            let delta_b = (-h_ab * g_a + h_aa * g_b) / determinant;

            let descent = g_a * delta_a + g_b * delta_b;
            let mut step = 1.0;
            loop {
                let next_a = a - step * delta_a;
                let next_b = b - step * delta_b;
                let next_loss = loss(next_a, next_b);
                if next_loss < current_loss - 1e-4 * step * descent {
                    a = next_a;
                    b = next_b;
                    current_loss = next_loss;
                    break;
                }
                step *= 0.5;
                if step < 1e-10 {
                    return Self { a, b, score_scale };
                }
            }
        }

        Self { a, b, score_scale }
    }

    pub fn calibrate(&self, score: f64) -> f64 {
        if self.a == 0.0 {
            return sigmoid(self.b);
        }
        // Use the fitted scale without turning small scores or large scores into
        // an unrepresentable coefficient in the general case.
        let normalized_score = score / self.score_scale;
        let logit = if normalized_score.is_finite() {
            self.a * normalized_score + self.b
        } else {
            (self.a * score) / self.score_scale + self.b
        };
        sigmoid(logit)
    }
}

fn logistic_loss(logit: f64, target: f64) -> f64 {
    let tail = (-logit.abs()).exp().ln_1p();
    if logit >= 0.0 {
        (1.0 - target) * logit + tail
    } else {
        -target * logit + tail
    }
}

fn sigmoid(value: f64) -> f64 {
    if value >= 0.0 {
        let exp = (-value).exp();
        1.0 / (1.0 + exp)
    } else {
        let exp = value.exp();
        exp / (1.0 + exp)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn learned_probabilities_are_stable_across_score_scales() {
        for magnitude in [1e-300, 1.0, 1e300] {
            let scaler = PlattScaler::fit(&[-magnitude, magnitude], &[-1.0, 1.0]);
            assert!((scaler.calibrate(-magnitude) - 1.0 / 3.0).abs() < 1e-5);
            assert!((scaler.calibrate(magnitude) - 2.0 / 3.0).abs() < 1e-5);
        }
    }

    #[test]
    fn constant_scores_fit_the_smoothed_class_prior() {
        let scores = [1e250; 10];
        let labels = [1.0, -1.0, -1.0, -1.0, -1.0, -1.0, -1.0, -1.0, -1.0, -1.0];
        let scaler = PlattScaler::fit(&scores, &labels);
        let expected = (2.0 / 3.0 + 9.0 / 11.0) / 10.0;
        assert!((scaler.calibrate(scores[0]) - expected).abs() < 1e-5);
    }
}
