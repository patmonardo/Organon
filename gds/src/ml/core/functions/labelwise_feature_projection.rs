//! Labelwise feature projection for GraphSAGE multi-label training.
//!
//! Java: `LabelwiseFeatureProjection`.
//!
//! This variable projects per-node feature vectors into a fixed dimensional space using
//! a label-specific weight matrix.
//!
//! For each node \(i\) with label \(\ell_i\):
//! \[
//! y_i = x_i \cdot W_{\ell_i}^T
//! \]
//! where \(W_{\ell}\) has shape (projected_dim, feature_dim_for_label).

use crate::collections::HugeObjectArray;
use crate::ml::core::dimensions;
use crate::ml::core::ComputationContext;
use crate::ml::core::{variable_id, Variable, VariableId, VariableRef};
use crate::ml::core::{Matrix, Tensor};
use crate::types::schema::NodeLabel;
use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use super::weights::Weights;

pub struct LabelwiseFeatureProjection {
    id: VariableId,
    node_ids: Vec<u64>,
    features: Arc<HugeObjectArray<Vec<f64>>>,
    labels: Vec<NodeLabel>,
    projected_feature_dimension: usize,

    // Stable parent ordering.
    label_to_parent_idx: HashMap<NodeLabel, usize>,
    parents: Vec<VariableRef>,
    require_gradient: bool,
    dims: Vec<usize>,
}

impl LabelwiseFeatureProjection {
    pub fn new(
        node_ids: Vec<u64>,
        features: Arc<HugeObjectArray<Vec<f64>>>,
        weights_by_label: HashMap<NodeLabel, Arc<Weights>>,
        projected_feature_dimension: usize,
        labels: Vec<NodeLabel>,
    ) -> Self {
        assert_eq!(
            node_ids.len(),
            labels.len(),
            "labels must match node_ids length"
        );

        // Deterministic order: sort labels by string.
        let mut entries: Vec<(NodeLabel, Arc<Weights>)> = weights_by_label.into_iter().collect();
        entries.sort_by(|(a, _), (b, _)| a.name().cmp(b.name()));

        let mut label_to_parent_idx = HashMap::new();
        let mut parent_indices = HashMap::with_capacity(entries.len());
        let mut parents: Vec<VariableRef> = Vec::with_capacity(entries.len());
        let mut require_gradient = false;
        for (label, weights) in entries {
            // Backprop visits each parent entry, so register shared weights only once.
            let idx = *parent_indices
                .entry(variable_id(weights.as_ref()))
                .or_insert_with(|| {
                    let idx = parents.len();
                    require_gradient |= weights.require_gradient();
                    parents.push(weights);
                    idx
                });
            label_to_parent_idx.insert(label, idx);
        }

        let dims = dimensions::matrix(node_ids.len(), projected_feature_dimension);

        Self {
            id: VariableId::allocate(),
            node_ids,
            features,
            labels,
            projected_feature_dimension,
            label_to_parent_idx,
            parents,
            require_gradient,
            dims,
        }
    }

    fn parent_index_for_label(&self, label: &NodeLabel) -> usize {
        *self
            .label_to_parent_idx
            .get(label)
            .unwrap_or_else(|| panic!("Missing weights for label `{}`", label.name()))
    }
}

impl Variable for LabelwiseFeatureProjection {
    fn id(&self) -> VariableId {
        self.id
    }

    fn apply(&self, ctx: &ComputationContext) -> Box<dyn Tensor> {
        let mut out = Matrix::create(0.0, self.node_ids.len(), self.projected_feature_dimension);

        for (row, (&node_id, label)) in self.node_ids.iter().zip(self.labels.iter()).enumerate() {
            let x = self.features.get(node_id as usize);

            let parent = &self.parents[self.parent_index_for_label(label)];
            let w_tensor = ctx.data(parent.as_ref()).expect("weights not computed");
            let w = w_tensor
                .as_any()
                .downcast_ref::<Matrix>()
                .expect("weights must be Matrix");

            assert_eq!(
                w.rows(),
                self.projected_feature_dimension,
                "weights rows must equal projected_feature_dimension"
            );
            assert_eq!(
                w.cols(),
                x.len(),
                "weights cols must match feature length for label `{}`",
                label.name()
            );

            for out_col in 0..self.projected_feature_dimension {
                let mut sum = 0.0;
                for (k, &x_val) in x.iter().enumerate() {
                    sum += x_val * w.data_at(out_col, k);
                }
                out.set_data_at(row, out_col, sum);
            }
        }

        Box::new(out)
    }

    fn gradient(&self, parent: &dyn Variable, ctx: &ComputationContext) -> Box<dyn Tensor> {
        let parent_data = ctx.data(parent).expect("parent data not computed");
        let parent_tensor = parent_data
            .as_any()
            .downcast_ref::<Matrix>()
            .expect("parent weights must be Matrix");

        let self_grad_data = ctx.gradient(self).expect("self gradient not computed");
        let self_grad = self_grad_data
            .as_any()
            .downcast_ref::<Matrix>()
            .expect("self gradient must be Matrix");

        let mut grad_w = Matrix::with_dimensions(parent_tensor.rows(), parent_tensor.cols());

        let parent_id = variable_id(parent);
        let parent_idx = self
            .parents
            .iter()
            .position(|candidate| variable_id(candidate.as_ref()) == parent_id)
            .expect("unknown parent");

        // Accumulate every batch row whose label uses this weight matrix.
        for (row, (&node_id, label)) in self.node_ids.iter().zip(self.labels.iter()).enumerate() {
            if self.parent_index_for_label(label) != parent_idx {
                continue;
            }

            let x = self.features.get(node_id as usize);
            for out_row in 0..grad_w.rows() {
                let dy = self_grad.data_at(row, out_row);
                for (k, &x_val) in x.iter().enumerate().take(grad_w.cols()) {
                    grad_w.add_data_at(out_row, k, dy * x_val);
                }
            }
        }

        Box::new(grad_w)
    }

    fn require_gradient(&self) -> bool {
        self.require_gradient
    }

    fn parents(&self) -> &[VariableRef] {
        &self.parents
    }

    fn dimensions(&self) -> &[usize] {
        &self.dims
    }
}

impl fmt::Display for LabelwiseFeatureProjection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "LabelwiseFeatureProjection")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ml::core::ElementSum;

    #[test]
    fn accumulates_each_label_contribution_once() {
        for shared in [false, true] {
            let label_a = NodeLabel::of("A");
            let label_b = NodeLabel::of("B");
            let weights_a = Arc::new(Weights::new(Box::new(Matrix::create(1.0, 1, 1))));
            let weights_b = if shared {
                weights_a.clone()
            } else {
                Arc::new(Weights::new(Box::new(Matrix::create(1.0, 1, 1))))
            };
            let projection = Arc::new(LabelwiseFeatureProjection::new(
                vec![0, 1],
                Arc::new(HugeObjectArray::from_vec(vec![vec![2.0], vec![3.0]])),
                [
                    (label_a.clone(), weights_a.clone()),
                    (label_b.clone(), weights_b.clone()),
                ]
                .into(),
                1,
                vec![label_a, label_b],
            ));
            let (parent_count, gradient_a, gradient_b) =
                if shared { (1, 5.0, 5.0) } else { (2, 2.0, 3.0) };
            assert_eq!(projection.parents().len(), parent_count);

            let loss = ElementSum::new_ref(vec![projection]);
            let ctx = ComputationContext::new();
            assert_eq!(ctx.forward(&loss).data(), &[5.0]);
            ctx.backward(&loss);
            assert_eq!(
                ctx.gradient(weights_a.as_ref()).unwrap().data(),
                &[gradient_a]
            );
            assert_eq!(
                ctx.gradient(weights_b.as_ref()).unwrap().data(),
                &[gradient_b]
            );
        }
    }
}
