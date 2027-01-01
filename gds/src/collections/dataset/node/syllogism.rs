//! Use the Node’s rows as the ground of a further match or graph computation.

use super::component::Node;
use super::object::NodeValue;
use crate::collections::dataframe::{
    pl::{PolarsError, PolarsResult},
    GDSExpr,
};
use crate::collections::dataset::base_frame::{
    gql_ir::NodePattern,
    graph_source::{LinkSource, NodeSource},
};
use crate::collections::dataset::core::frame::{Syllogism, Synthesis};
use crate::collections::dataset::feature::Feature;
use crate::collections::dataset::link::component::Link;

impl<'s, 'p> Syllogism<'s, 'p> for Node {
    type Mediation = &'p str;
    type Conclusion = Vec<NodeValue>;
    type InferenceError = PolarsError;

    /// Which other Nodes in this graph share the matched record's property?
    /// As in Node constraints, two explicit nulls match.
    fn infer(
        premise: Self::Standing,
        mediation: Self::Mediation,
    ) -> Result<Synthesis<'s, 'p, Self>, Self::InferenceError> {
        if !premise.holds() {
            return Err(PolarsError::ComputeError("expected a matching Node".into()));
        }
        let record = premise.record();
        let value = record.property(mediation)?;
        let graph = record.namespace();
        let mut conclusion = Vec::new();
        for other in record.column().iter() {
            if other.row() != record.row()
                && other.namespace() == graph
                && other.property(mediation)? == value
            {
                conclusion.push(other);
            }
        }
        Ok(Synthesis::new(premise, mediation, conclusion))
    }
}

impl Node {
    /// Start a deferred Link by applying a Feature to this appearance.
    pub fn with_feature(&self, feature: &Feature) -> PolarsResult<Link> {
        Link::scan(self).with_feature(feature)
    }

    /// Defer property additions/replacements through this Node's Link computation.
    pub fn with_properties(&self, properties: Vec<GDSExpr>) -> Link {
        Link::scan(self).with_properties(properties)
    }

    pub fn matching(&self, pattern: &NodePattern) -> PolarsResult<Link> {
        Link::scan(self).matching_node(pattern)
    }
    /// Interpret this appearance as the node table of a graph source pair.
    pub fn graph_nodes(&self) -> PolarsResult<NodeSource> {
        NodeSource::from_lazy(self.dataframe().lazy())
    }

    /// Interpret this appearance as a directed Link table (`id/source/target`).
    pub fn graph_links(&self) -> PolarsResult<LinkSource> {
        LinkSource::from_lazy(self.dataframe().lazy())
    }
}
