use crate::ml::models::svm::SVMKernelType;

pub fn compute(kernel: &SVMKernelType, left: &[f64], right: &[f64]) -> f64 {
    assert_eq!(left.len(), right.len(), "SVM kernel feature widths differ");
    match kernel {
        SVMKernelType::Linear => dot(left, right),
        SVMKernelType::Rbf { gamma } => {
            let scale = gamma.sqrt();
            let squared_distance = left
                .iter()
                .zip(right.iter())
                .map(|(l, r)| {
                    let delta = l - r;
                    let scaled_delta = if delta.is_finite() {
                        scale * delta
                    } else {
                        scale * l - scale * r
                    };
                    scaled_delta * scaled_delta
                })
                .sum::<f64>();
            (-squared_distance).exp()
        }
    }
}

fn dot(left: &[f64], right: &[f64]) -> f64 {
    left.iter()
        .zip(right.iter())
        .map(|(l, r)| l * r)
        .sum::<f64>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rbf_scales_before_squaring_large_distances() {
        let kernel = SVMKernelType::Rbf { gamma: 1e-308 };
        let actual = compute(&kernel, &[1e155], &[0.0]);
        let expected = (-100.0_f64).exp();
        assert!((actual / expected - 1.0).abs() < 1e-12, "{actual}");
        assert_eq!(compute(&kernel, &[f64::MAX], &[-f64::MAX]), 0.0);
    }

    #[test]
    #[should_panic(expected = "SVM kernel feature widths differ")]
    fn linear_kernel_rejects_incompatible_widths() {
        compute(&SVMKernelType::Linear, &[1.0, 2.0], &[1.0]);
    }
}
