use crate::ml::core::batch::Batch;
use crate::ml::core::functions::Constant;
use crate::ml::core::functions::Weights;
use crate::ml::core::tensor::Matrix;
use crate::ml::core::variable::VariableRef;
use crate::ml::models::Features;
use std::sync::Arc;

/// A training objective that computes a loss over a batch of nodes
pub trait Objective {
    type ModelData;

    /// Returns the Weights variables used in the computation graph.
    /// These are the actual Variable objects that can be used with ctx.gradient().
    fn weights(&self) -> Vec<Arc<Weights>>;

    /// Computes the mean loss per example in a batch, plus any batch-independent regularizer.
    /// The trainer reduces these losses in proportion to the number of examples in each batch.
    fn loss<B: Batch>(&self, batch: &B, train_size: usize) -> VariableRef;

    /// Returns the model data needed for storage/loading
    fn model_data(&self) -> &Self::ModelData;
}

pub fn batch_feature_matrix<B: Batch>(batch: &B, features: &dyn Features) -> Constant {
    let rows = batch.size();
    let cols = features.feature_dimension();
    let mut batch_features = Matrix::zeros(rows, cols);
    let batch_iterator = batch.element_ids();

    for (current_row, element_id) in batch_iterator.enumerate() {
        batch_features.set_row(current_row, features.get(element_id as usize));
    }

    Constant::new(Box::new(batch_features))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ml::core::batch::ListBatch;

    struct RaggedFeatures;

    impl Features for RaggedFeatures {
        fn size(&self) -> usize {
            2
        }

        fn get(&self, id: usize) -> &[f64] {
            [&[1.0][..], &[2.0, 3.0][..]][id]
        }
    }

    #[test]
    #[should_panic(expected = "Input vector dimension 2 is unequal to column count 1")]
    fn rejects_rows_wider_than_the_declared_feature_width() {
        batch_feature_matrix(&ListBatch::new(vec![0, 1]), &RaggedFeatures);
    }
}
