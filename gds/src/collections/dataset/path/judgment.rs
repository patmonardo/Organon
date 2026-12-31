//! Which bindings satisfy this Path in the supplied sources?
//!
//! The resolver and source arguments give the scope of a single MATCH.
//! Read the cursor to obtain bindings and any traversal errors.

use super::component::Path;
use super::match_operation::{Match, MatchRow, ResolvedRows};
use crate::collections::dataframe::{
    pl::{PolarsError, PolarsResult},
    GDSExpr,
};
use crate::collections::dataset::base_frame::{
    data_resolver::DataResolver, source_provider::SourceArguments,
};
use crate::collections::dataset::core::frame::{Concept, Grounded, Judgment};

impl<'s, 'p> Judgment<'s, 'p> for Path {
    type Subject = (&'s mut DataResolver, Option<&'s SourceArguments>);
    type Predicate = &'p Path;
    type Standing = ResolvedRows<'s>;
    type Error = PolarsError;

    fn judge(
        subject: Self::Subject,
        predicate: Self::Predicate,
    ) -> Result<Self::Standing, Self::Error> {
        let (resolver, args) = subject;
        predicate
            .conceive()
            .operation
            .run_with_resolver(resolver, args)
    }
}

impl<'a> Grounded<'a> for ResolvedRows<'_> {
    type Scope = MatchScope<'a>;
    type Ground = &'a Match;

    fn scope(&'a self) -> Self::Scope {
        MatchScope {
            input: self.operation().input(),
            arguments: self.arguments(),
        }
    }

    fn ground(&'a self) -> Self::Ground {
        self.operation()
    }
}

/// The bindings and arguments in force for this MATCH. The live operation
/// gives the patterns being traversed. Only iteration establishes matches.
pub struct MatchScope<'a> {
    pub input: &'a MatchRow,
    pub arguments: Option<&'a SourceArguments>,
}

impl Path {
    /// Traverse a single MATCH with left-to-right dependencies. Keep the
    /// resolver open until this cursor is exhausted or dropped.
    pub fn matches_with_resolver<'a>(
        &self,
        resolver: &'a mut DataResolver,
        args: Option<&'a SourceArguments>,
    ) -> PolarsResult<ResolvedRows<'a>> {
        Self::judge((resolver, args), self)
    }
    /// Apply a scalar WHERE to this execution only. OPTIONAL yields a null
    /// extension when no complete candidate satisfies the expression.
    pub fn matches_where<'a>(
        &self,
        resolver: &'a mut DataResolver,
        args: Option<&'a SourceArguments>,
        predicate: &GDSExpr,
    ) -> PolarsResult<ResolvedRows<'a>> {
        self.conceive()
            .operation
            .run_filtered(resolver, args, Some(predicate))
    }
}
