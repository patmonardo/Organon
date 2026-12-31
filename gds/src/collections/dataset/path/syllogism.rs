//! Carry a matched row into another clause or collect a plan into a Node.

use super::component::Path;
use super::match_operation::{CorrelatedRows, MatchRow};
use super::{match_operation::MatchBinding, pattern::error};
use crate::collections::dataframe::pl::{PolarsError, PolarsResult};
use crate::collections::dataset::base_frame::{
    data_resolver::DataResolver, source_provider::SourceArguments,
};
use crate::collections::dataset::core::frame::{Syllogism, Synthesis};
use crate::collections::dataset::node::component::Node;

impl<'s, 'p> Syllogism<'s, 'p> for Path {
    type Mediation = &'p str;
    type Conclusion = Option<MatchBinding>;
    type InferenceError = PolarsError;

    /// Project one binding from the next match. An optional null remains
    /// a binding. Only an exhausted cursor returns None.
    fn infer(
        mut premise: Self::Standing,
        mediation: Self::Mediation,
    ) -> Result<Synthesis<'s, 'p, Self>, Self::InferenceError> {
        let conclusion = premise
            .next()
            .transpose()?
            .map(|mut row| {
                row.remove(mediation)
                    .ok_or_else(|| error(format!("no binding for `{mediation}` in this match")))
            })
            .transpose()?;
        Ok(Synthesis::new(premise, mediation, conclusion))
    }
}

impl Path {
    /// Execute this Path as the next MATCH clause for an upstream graph row.
    /// The template and any existing traversal remain unchanged.
    pub fn matches_for_input(
        &self,
        input: MatchRow,
        resolver: &mut DataResolver,
        args: Option<&SourceArguments>,
    ) -> PolarsResult<CorrelatedRows> {
        self.match_operation().run_for_input(input, resolver, args)
    }
    /// Execute the lowered plan and return the Node that appeared.
    pub fn collect(&self) -> PolarsResult<Node> {
        self.plan().collect_frame().map(Node::new)
    }
}
