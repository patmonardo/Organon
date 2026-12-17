//! Static analysis of a prepared Model. No source binding or row collection.
//! A mark can be appropriate even when the reader relies on an ill-typed edge.
use super::MetaFrame;
use crate::collections::dataset::plan::{dependency::TypedLink, Modality};
use std::collections::BTreeSet;

#[derive(Debug, Clone)]
pub struct FeatureReview {
    pub name: String,
    pub modality: Modality,
    pub ground: String,
    /// Transitive readers at risk if this Feature cannot supply its column.
    pub downstream: BTreeSet<String>,
}

#[derive(Debug, Clone)]
pub struct ModelReview {
    pub model: String,
    /// Proposals remain in authored order, independently of the Plan.
    pub features: Vec<FeatureReview>,
    pub order: Vec<String>,
    pub links: Vec<TypedLink>,
}

impl MetaFrame {
    /// Observe the Plan before Fit. Final admission still belongs to execution.
    pub fn review(&self) -> ModelReview {
        let dag = self.dependencies();
        let labels = dag.labels();
        let features = self
            .essence()
            .features
            .iter()
            .zip(labels)
            .map(|(marked, name)| FeatureReview {
                name: name.clone(),
                modality: marked.modality,
                ground: marked.derivation.note.clone(),
                downstream: dag.downstream(name),
            })
            .collect();
        ModelReview {
            model: self.model_anchor().to_string(),
            features,
            order: dag.order().into_iter().map(|i| labels[i].clone()).collect(),
            links: self.typed_dependencies(),
        }
    }
}
