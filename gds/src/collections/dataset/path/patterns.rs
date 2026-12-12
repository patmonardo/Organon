//! FlowQuery Patterns: compose patterns and share one MATCH uniqueness scope.
//! Adapted from Microsoft FlowQuery; MIT notice: ../node/FLOWQUERY-LICENSE.

use super::pattern::{Pattern, PatternValue, Reads};
use crate::collections::dataframe::pl::PolarsResult;
use crate::collections::dataset::base_frame::{
    data_resolver::DataResolver,
    source_provider::{SourceArguments, SourcePredicate},
};
use crate::collections::dataset::node::object::NodeRecord;
use crate::collections::dataset::{base_frame::graph_source::GraphSources, link::scope::LinkScope};
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Patterns {
    patterns: Vec<Pattern>,
    outer_bindings: BTreeMap<String, Option<NodeRecord>>,
    depth: usize,
    started: bool,
    finished: bool,
}
impl Clone for Patterns {
    fn clone(&self) -> Self {
        Self::new(self.patterns.clone())
    }
}
impl Patterns {
    pub fn new(patterns: Vec<Pattern>) -> Self {
        let scope = LinkScope::default();
        let mut result = Self {
            patterns,
            ..Self::default()
        };
        for pattern in &mut result.patterns {
            pattern.set_relationship_scope(scope.clone());
        }
        result
    }
    pub fn patterns(&self) -> &[Pattern] {
        &self.patterns
    }
    pub fn add(&mut self, pattern: Pattern) {
        self.reset();
        self.patterns.push(pattern);
        let scope = LinkScope::default();
        for pattern in &mut self.patterns {
            pattern.set_relationship_scope(scope.clone());
        }
    }
    pub fn initialize(&mut self, sources: &GraphSources) -> PolarsResult<()> {
        let mut resolver = DataResolver::new(sources);
        let result = self.initialize_with_resolver(&mut resolver);
        let closed = resolver.close().map_err(
            crate::collections::dataset::base_frame::source_provider::SourceError::into_polars,
        );
        result.and(closed)
    }
    pub fn initialize_with_resolver(&mut self, resolver: &mut DataResolver) -> PolarsResult<()> {
        self.initialize_with_args(resolver, None)
    }
    /// All patterns see the same caller scope. Validate before opening any source.
    pub fn initialize_with_args(
        &mut self,
        resolver: &mut DataResolver,
        args: Option<&SourceArguments>,
    ) -> PolarsResult<()> {
        self.reset();
        self.finished = true;
        for pattern in &mut self.patterns {
            pattern.prepare_arguments(args)?;
        }
        for pattern in &mut self.patterns {
            pattern.resolve_data(resolver, args)?;
        }
        self.finished = false;
        Ok(())
    }
    pub(super) fn plan_reads(
        &mut self,
        resolver: &DataResolver,
        args: Option<&SourceArguments>,
        mut terms: BTreeMap<String, Vec<SourcePredicate>>,
    ) -> PolarsResult<()> {
        let mut nodes = Default::default();
        let independent = self.patterns.len() == 1 && self.outer_bindings.is_empty();
        for pattern in &mut self.patterns {
            pattern.plan_reads(&mut nodes, resolver, args, independent, &mut terms)?;
        }
        Ok(())
    }
    pub fn reset(&mut self) {
        for pattern in &mut self.patterns {
            pattern.set_outer_bindings(Default::default());
        }
        self.depth = 0;
        self.started = false;
        self.finished = false;
    }
    pub(crate) fn set_outer_bindings(&mut self, bindings: BTreeMap<String, Option<NodeRecord>>) {
        self.reset();
        self.outer_bindings = bindings;
    }
    pub fn values(&self) -> Vec<PatternValue> {
        self.patterns
            .iter()
            .filter_map(|pattern| pattern.value().cloned())
            .collect()
    }
    pub fn next(&mut self) -> PolarsResult<bool> {
        let result = self.advance(None);
        if result.is_err() {
            self.reset();
        }
        result
    }
    pub(super) fn advance(&mut self, mut reads: Option<&mut Reads<'_>>) -> PolarsResult<bool> {
        if self.patterns.is_empty() || self.finished {
            return Ok(false);
        }
        if !self.started {
            self.reset();
            self.patterns[0].set_outer_bindings(self.outer_bindings.clone());
            self.started = true;
        }
        loop {
            if self.patterns[self.depth].advance(reads.as_deref_mut())? {
                if self.depth + 1 == self.patterns.len() {
                    return Ok(true);
                }
                self.depth += 1;
                let mut bindings = self.outer_bindings.clone();
                bindings.extend(
                    self.patterns[..self.depth]
                        .iter()
                        .flat_map(Pattern::bindings)
                        .map(|(name, value)| (name, Some(value))),
                );
                self.patterns[self.depth].set_outer_bindings(bindings);
            } else if self.depth > 0 {
                self.depth -= 1;
            } else {
                self.finished = true;
                return Ok(false);
            }
        }
    }
    pub fn traverse(&mut self) -> PatternsTraversal<'_> {
        self.reset();
        PatternsTraversal {
            patterns: self,
            finished: false,
        }
    }
}
pub struct PatternsTraversal<'a> {
    patterns: &'a mut Patterns,
    finished: bool,
}
impl Iterator for PatternsTraversal<'_> {
    type Item = PolarsResult<Vec<PatternValue>>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.finished {
            return None;
        }
        match self.patterns.next() {
            Ok(true) => Some(Ok(self.patterns.values())),
            Ok(false) => {
                self.finished = true;
                None
            }
            Err(error) => {
                self.finished = true;
                Some(Err(error))
            }
        }
    }
}
impl Drop for PatternsTraversal<'_> {
    fn drop(&mut self) {
        self.patterns.reset();
    }
}
