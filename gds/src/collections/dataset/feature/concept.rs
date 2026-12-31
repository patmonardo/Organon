//! What can be known of an authored Feature before it has a subject or a Form.
//! Identity binds the Feature to its saved content. Column names tell Plan
//! which other Features can supply the inputs of its expressions.

pub use super::component::Feature;
use crate::collections::dataset::core::frame::Concept;
use crate::collections::dataset::plan::{expr_output_names, expr_root_names, Step};
use std::collections::BTreeSet;

impl Concept for Feature {
    type Driver = super::FeatureFrames;
    type Content<'a> = FeatureContent<'a>;

    fn conceive(&self) -> Self::Content<'_> {
        FeatureContent {
            name: self.name(),
            id: self.id(),
            operations: self.operations(),
        }
    }
}

/// The proposal in authored order, before any admission or evaluation.
#[derive(Debug, Clone, Copy)]
pub struct FeatureContent<'a> {
    pub name: Option<&'a str>,
    pub id: Option<&'a FeatureId>,
    pub operations: &'a [Step],
}

impl FeatureContent<'_> {
    /// Columns this judgment would add to a frame. This answer is independent
    /// of the stage source.
    pub fn added_columns(&self) -> Vec<String> {
        self.operations
            .iter()
            .flat_map(|step| match step {
                Step::WithColumns(exprs) => expr_output_names(exprs),
                Step::Item(expr) => expr_output_names(std::slice::from_ref(expr)),
                _ => Vec::new(),
            })
            .collect()
    }

    /// External inputs of the column expressions. A step can use columns
    /// from earlier steps, but expressions in the same step share one input.
    pub fn read_columns(&self) -> Vec<String> {
        let mut produced = BTreeSet::new();
        let mut read = BTreeSet::new();
        for step in self.operations {
            let exprs = match step {
                Step::WithColumns(exprs) => exprs.as_slice(),
                Step::Item(expr) => std::slice::from_ref(expr),
                _ => continue,
            };
            read.extend(
                expr_root_names(exprs)
                    .into_iter()
                    .filter(|name| !produced.contains(name)),
            );
            produced.extend(expr_output_names(exprs));
        }
        read.into_iter().collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FeatureId(pub String);

impl FeatureId {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for FeatureId {
    fn from(value: &str) -> Self {
        Self(value.to_string())
    }
}

impl From<String> for FeatureId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl Feature {
    /// True when this Feature only adds columns or carries a streaming batch hint.
    pub fn is_additive(&self) -> bool {
        self.first_non_additive_step().is_none()
    }

    pub fn added_columns(&self) -> Vec<String> {
        self.conceive().added_columns()
    }

    pub fn read_columns(&self) -> Vec<String> {
        self.conceive().read_columns()
    }

    /// A step the Plan cannot admit as an additive Feature.
    pub(crate) fn first_non_additive_step(&self) -> Option<(usize, &'static str)> {
        self.operations()
            .iter()
            .enumerate()
            .find(|(_, step)| !step.is_additive_feature_step())
            .map(|(index, step)| (index, step.kind_name()))
    }

    pub(crate) fn batch_hint(&self) -> Option<usize> {
        self.operations().iter().rev().find_map(|step| match step {
            Step::Batch(n) => Some(*n),
            _ => None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::col_exact;

    #[test]
    fn only_earlier_steps_can_supply_a_read() {
        let a = Feature::additive("a", col_exact("source"));
        let b = Feature::additive("b", col_exact("a"));
        assert_eq!(a.chained(&b).added_columns(), ["a", "b"]);
        assert_eq!(a.chained(&b).read_columns(), ["source"]);
        assert_eq!(b.chained(&a).read_columns(), ["a", "source"]);
        let together = Feature::from_operations(
            "pair",
            vec![Step::WithColumns(vec![
                col_exact("source").alias("a"),
                col_exact("a").alias("b"),
            ])],
        );
        assert_eq!(together.read_columns(), ["a", "source"]);
    }
}
