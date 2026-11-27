use crate::ml::core::dimensions::{self, COLUMNS_INDEX, ROWS_INDEX};
use crate::ml::core::{
    AbstractVariable, ComputationContext, Matrix, Scalar, Tensor, Variable, VariableId,
    VariableRef, Vector,
};
use std::fmt;

/// Weighted cross-entropy from logits, with optional focal modulation.
/// Reduced classifiers supply an implicit zero logit for the last class.
pub(crate) struct SoftmaxCrossEntropyLoss {
    base: AbstractVariable,
    class_weights: Vec<f64>,
    focus_weight: f64,
    implicit_last_class: bool,
}

impl SoftmaxCrossEntropyLoss {
    pub(crate) fn new(
        logits: VariableRef,
        labels: VariableRef,
        class_weights: Vec<f64>,
        focus_weight: f64,
        implicit_last_class: bool,
    ) -> Self {
        let class_count = logits.dimension(COLUMNS_INDEX) + usize::from(implicit_last_class);
        assert!(class_count > 0, "Softmax loss requires at least one class");
        assert_eq!(
            class_weights.len(),
            class_count,
            "Expected one weight per class"
        );
        assert_eq!(
            labels.dimensions(),
            &[logits.dimension(ROWS_INDEX)],
            "Expected one label per row"
        );
        assert!(
            focus_weight.is_finite() && focus_weight >= 0.0,
            "Focus weight must be finite and nonnegative"
        );

        Self {
            base: AbstractVariable::new(vec![logits, labels], dimensions::scalar()),
            class_weights,
            focus_weight,
            implicit_last_class,
        }
    }

    fn logit(&self, logits: &[f64], class: usize) -> f64 {
        // The only class beyond the supplied columns is the reduced model's baseline.
        logits.get(class).copied().unwrap_or(0.0)
    }

    fn target_class(&self, labels: &Vector, row: usize) -> usize {
        let label = labels.data_at(row);
        assert!(
            label >= 0.0 && label < self.class_weights.len() as f64 && label.fract() == 0.0,
            "Invalid class label {label} at row {row}"
        );
        label as usize
    }

    /// Return (-ln(p_target), maximum logit, sum of shifted exponentials).
    fn normalize_row(&self, logits: &[f64], target: usize) -> (f64, f64, f64) {
        let baseline = if self.implicit_last_class {
            0.0
        } else {
            f64::NEG_INFINITY
        };
        let max = logits.iter().copied().fold(baseline, f64::max);
        let target_logit = self.logit(logits, target);
        let other_exp: f64 = (0..self.class_weights.len())
            .filter(|&class| class != target)
            .map(|class| (self.logit(logits, class) - max).exp())
            .sum();
        let exp_sum = other_exp + (target_logit - max).exp();
        let nll = if target_logit == max && max.is_finite() {
            // Preserve the small loss when the target probability would round to one.
            other_exp.ln_1p()
        } else {
            (max - target_logit) + exp_sum.ln()
        };
        (nll, max, exp_sum)
    }

    fn focal_gradient_scale(&self, nll: f64, wrong_probability: f64) -> f64 {
        if self.focus_weight == 0.0 || nll.is_infinite() {
            return 1.0;
        }
        if wrong_probability == 0.0 {
            return 0.0;
        }

        // For q = 1 - p, multiply the usual softmax gradient by
        // q^gamma * (1 + gamma * p * (-ln(p) / q)).
        let correction = (-nll).exp() * (nll / wrong_probability);
        wrong_probability.powf(self.focus_weight) * (1.0 + self.focus_weight * correction)
    }
}

impl Variable for SoftmaxCrossEntropyLoss {
    fn id(&self) -> VariableId {
        self.base.id()
    }

    fn apply(&self, ctx: &ComputationContext) -> Box<dyn Tensor> {
        let logits_data = ctx
            .data(self.parents()[0].as_ref())
            .expect("Logits not computed");
        let logits = logits_data
            .as_any()
            .downcast_ref::<Matrix>()
            .expect("Logits must be a matrix");
        let label_data = ctx
            .data(self.parents()[1].as_ref())
            .expect("Labels not computed");
        let labels = label_data
            .as_any()
            .downcast_ref::<Vector>()
            .expect("Labels must be a vector");

        let mut loss = 0.0;
        for row in 0..logits.rows() {
            let target = self.target_class(labels, row);
            let class_weight = self.class_weights[target];
            if class_weight == 0.0 {
                continue;
            }
            let (nll, _, _) = self.normalize_row(logits.get_row(row), target);
            let wrong_probability = -(-nll).exp_m1();
            let focal_factor = wrong_probability.powf(self.focus_weight);
            loss += (class_weight / logits.rows() as f64) * (focal_factor * nll);
        }

        Box::new(Scalar::new(loss))
    }

    fn gradient(&self, parent: &dyn Variable, ctx: &ComputationContext) -> Box<dyn Tensor> {
        assert_eq!(
            parent.id(),
            self.parents()[0].id(),
            "Only logits are differentiable"
        );
        let logits_data = ctx.data(parent).expect("Logits not computed");
        let logits = logits_data
            .as_any()
            .downcast_ref::<Matrix>()
            .expect("Logits must be a matrix");
        let label_data = ctx
            .data(self.parents()[1].as_ref())
            .expect("Labels not computed");
        let labels = label_data
            .as_any()
            .downcast_ref::<Vector>()
            .expect("Labels must be a vector");
        let upstream = ctx
            .gradient(self)
            .expect("Gradient not computed")
            .data_at(0);
        let mut gradient = Matrix::zeros(logits.rows(), logits.cols());

        for row in 0..logits.rows() {
            let target = self.target_class(labels, row);
            let class_weight = self.class_weights[target];
            if class_weight == 0.0 {
                continue;
            }
            let input = logits.get_row(row);
            let (nll, max, exp_sum) = self.normalize_row(input, target);
            let wrong_probability = -(-nll).exp_m1();
            let focal_scale = self.focal_gradient_scale(nll, wrong_probability);
            let scale = upstream * (class_weight / logits.rows() as f64) * focal_scale;
            for (class, &logit) in input.iter().enumerate() {
                let residual = if class == target {
                    -wrong_probability
                } else {
                    (logit - max).exp() / exp_sum
                };
                gradient.set_data_at(row, class, scale * residual);
            }
        }

        Box::new(gradient)
    }

    fn require_gradient(&self) -> bool {
        self.base.require_gradient()
    }

    fn parents(&self) -> &[VariableRef] {
        self.base.parents()
    }

    fn dimensions(&self) -> &[usize] {
        self.base.dimensions()
    }
}

impl fmt::Display for SoftmaxCrossEntropyLoss {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SoftmaxCrossEntropyLoss")
    }
}
