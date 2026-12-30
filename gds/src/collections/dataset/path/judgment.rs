//! A match must satisfy its pattern and any predicate in the caller’s scope.

use super::component::Path;
use super::match_operation::ResolvedRows;
use crate::collections::dataframe::{pl::PolarsResult, GDSExpr};
use crate::collections::dataset::base_frame::{
    data_resolver::DataResolver, source_provider::SourceArguments,
};

impl Path {
    /// Traverse a single MATCH with left-to-right dependencies. Keep the
    /// resolver open until this cursor is exhausted or dropped.
    pub fn matches_with_resolver<'a>(
        &self,
        resolver: &'a mut DataResolver,
        args: Option<&'a SourceArguments>,
    ) -> PolarsResult<ResolvedRows<'a>> {
        self.match_operation().run_with_resolver(resolver, args)
    }
    /// Apply a scalar WHERE to this execution only. OPTIONAL yields a null
    /// extension when no complete candidate satisfies the expression.
    pub fn matches_where<'a>(
        &self,
        resolver: &'a mut DataResolver,
        args: Option<&'a SourceArguments>,
        predicate: &GDSExpr,
    ) -> PolarsResult<ResolvedRows<'a>> {
        self.match_operation()
            .run_filtered(resolver, args, Some(predicate))
    }
}
