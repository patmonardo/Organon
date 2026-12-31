//! FlowQuery parsing/operations/match.ts, executed through Path's Patterns.
//! Adapted from Microsoft FlowQuery; MIT notice: ../node/FLOWQUERY-LICENSE.
//! Graph bindings with an optional execution-scoped WHERE expression.

use super::{
    pattern::{error, Pattern, PatternElement, PatternValue, Reads},
    patterns::Patterns,
};
use crate::collections::dataframe::{pl::PolarsResult, GDSExpr};
use crate::collections::dataset::{
    base_frame::{
        ast_node::AstNode,
        data_resolver::{DataResolver, TraversalPlan},
        graph_source::GraphSources,
        source_provider::SourceArguments,
        source_where::RowPredicate,
    },
    link::match_collector::LinkMatchRecord,
    node::object::NodeRecord,
};
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub enum MatchBinding {
    Node(NodeRecord),
    Link(LinkMatchRecord),
    Links(Vec<LinkMatchRecord>),
    Path(PatternValue),
    Null,
}
/// Current query-row graph bindings, not FQ's separate LET Bindings registry.
pub type MatchRow = BTreeMap<String, MatchBinding>;
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Node,
    Link,
    Links,
    Path,
}

#[derive(Default)]
pub struct Match {
    patterns: Patterns,
    optional: bool,
    input: MatchRow,
    value: Option<MatchRow>,
    started: bool,
    matched: bool,
    finished: bool,
    null_reference: bool,
}
impl Clone for Match {
    fn clone(&self) -> Self {
        Self {
            patterns: self.patterns.clone(),
            optional: self.optional,
            ..Self::default()
        }
    }
}
impl Match {
    pub fn new(patterns: Vec<Pattern>, optional: bool) -> Self {
        Self {
            patterns: Patterns::new(patterns),
            optional,
            ..Self::default()
        }
    }
    pub fn patterns(&self) -> &Patterns {
        &self.patterns
    }
    pub fn optional(&self) -> bool {
        self.optional
    }
    pub fn set_optional(&mut self, optional: bool) {
        self.reset();
        self.optional = optional;
    }
    pub fn set_patterns(&mut self, patterns: Patterns) {
        self.reset();
        self.patterns = patterns;
    }
    pub fn add_pattern(&mut self, pattern: Pattern) {
        self.reset();
        self.patterns.add(pattern);
    }
    pub fn input(&self) -> &MatchRow {
        &self.input
    }
    pub fn bind_input(&mut self, input: MatchRow) {
        self.reset();
        self.input = input;
    }
    pub fn value(&self) -> Option<&MatchRow> {
        self.value.as_ref()
    }
    fn declarations(&self) -> PolarsResult<BTreeMap<String, Kind>> {
        let mut names = BTreeMap::new();
        for pattern in self.patterns.patterns() {
            if let Some(name) = pattern.identifier() {
                if names.insert(name.to_owned(), Kind::Path).is_some() {
                    return Err(error(format!(
                        "repeated or conflicting Path variable `{name}`"
                    )));
                }
            }
            for element in pattern.chain() {
                let (name, kind) = match element {
                    PatternElement::Node(node) => (node.identifier(), Kind::Node),
                    PatternElement::Link(link) if link.hops().multi() => {
                        (link.identifier(), Kind::Links)
                    }
                    PatternElement::Link(link) => (link.identifier(), Kind::Link),
                };
                if let Some(name) = name {
                    if let Some(previous) = names.insert(name.to_owned(), kind) {
                        if previous != Kind::Node || kind != Kind::Node {
                            return Err(error(format!(
                                "repeated or conflicting graph variable `{name}`"
                            )));
                        }
                    }
                }
            }
        }
        Ok(names)
    }
    pub fn verify(&self) -> PolarsResult<()> {
        for pattern in self.patterns.patterns() {
            pattern.verify()?;
        }
        self.declarations()?;
        Ok(())
    }
    pub fn initialize(&mut self, sources: &GraphSources) -> PolarsResult<()> {
        self.reset();
        self.verify()?;
        self.patterns.initialize(sources)
    }
    pub fn initialize_with_resolver(&mut self, resolver: &mut DataResolver) -> PolarsResult<()> {
        self.initialize_with_args(resolver, None)
    }
    /// Stage a new caller scope. Failed initialization preserves the previous Match.
    pub fn initialize_with_args(
        &mut self,
        resolver: &mut DataResolver,
        args: Option<&SourceArguments>,
    ) -> PolarsResult<()> {
        self.verify()?;
        let mut patterns = self.patterns.clone();
        patterns.initialize_with_args(resolver, args)?;
        self.reset();
        self.patterns = patterns;
        Ok(())
    }
    pub fn reset(&mut self) {
        self.patterns.set_outer_bindings(Default::default());
        self.value = None;
        self.started = false;
        self.matched = false;
        self.finished = false;
        self.null_reference = false;
    }
    fn begin(&mut self) -> PolarsResult<()> {
        self.verify()?;
        let declarations = self.declarations()?;
        let mut nodes = BTreeMap::new();
        for (name, binding) in &self.input {
            let Some(kind) = declarations.get(name) else {
                continue;
            };
            match (kind, binding) {
                (Kind::Node, MatchBinding::Node(node)) => {
                    nodes.insert(name.clone(), Some(node.clone()));
                }
                (_, MatchBinding::Null) => {
                    self.null_reference = true;
                }
                (Kind::Link | Kind::Links, MatchBinding::Link(_) | MatchBinding::Links(_)) => return Err(error(
                    "bound Link references in MATCH require the pending AST reference integration",
                )),
                _ => {
                    return Err(error(format!(
                        "incoming binding `{name}` conflicts with its pattern type"
                    )))
                }
            }
        }
        self.patterns.set_outer_bindings(nodes);
        self.started = true;
        Ok(())
    }
    fn bound_row(&self) -> MatchRow {
        let mut row = self.input.clone();
        for pattern in self.patterns.patterns() {
            if let Some(name) = pattern.identifier() {
                row.entry(name.to_owned()).or_insert_with(|| {
                    MatchBinding::Path(pattern.value().expect("bound pattern").clone())
                });
            }
            for element in pattern.chain() {
                match element {
                    PatternElement::Node(node) => {
                        if let Some(name) = node.identifier() {
                            row.entry(name.to_owned()).or_insert_with(|| {
                                MatchBinding::Node(node.value().expect("bound Node").clone())
                            });
                        }
                    }
                    PatternElement::Link(link) => {
                        if let Some(name) = link.identifier() {
                            row.entry(name.to_owned())
                                .or_insert_with(|| match link.matches() {
                                    [] => MatchBinding::Null,
                                    [single] => {
                                        let mut binding = single.clone();
                                        if pattern.reversed() {
                                            std::mem::swap(
                                                &mut binding.start_node,
                                                &mut binding.end_node,
                                            );
                                        }
                                        MatchBinding::Link(binding)
                                    }
                                    hops => MatchBinding::Links(hops.to_vec()),
                                });
                        }
                    }
                }
            }
        }
        row
    }
    /// Resume this clause for one incoming row. Rebind input for each upstream
    /// row; a separate clause owns a separate relationship uniqueness scope.
    pub fn next(&mut self) -> PolarsResult<bool> {
        let result = self.advance(None, None);
        if result.is_err() {
            self.reset();
        }
        result
    }
    fn advance(
        &mut self,
        mut reads: Option<&mut Reads<'_>>,
        predicate: Option<&RowPredicate>,
    ) -> PolarsResult<bool> {
        self.value = None;
        if self.finished {
            return Ok(false);
        }
        if !self.started {
            self.begin()?;
        }
        while !self.null_reference && self.patterns.advance(reads.as_deref_mut())? {
            let row = self.bound_row();
            if let Some(predicate) = predicate {
                if let Some(reads) = reads.as_ref() {
                    reads
                        .resolver
                        .source_context()
                        .signal()
                        .check()
                        .map_err(|e| e.into_polars())?;
                }
                if !predicate.accepts(&row)? {
                    continue;
                }
            }
            self.matched = true;
            self.value = Some(row);
            return Ok(true);
        }
        self.finished = true;
        self.patterns.reset(); // Never leak a partially matched prefix.
        if !self.matched && self.optional {
            let mut row = self.input.clone();
            for name in self.declarations()?.keys() {
                row.entry(name.clone()).or_insert(MatchBinding::Null);
            }
            self.value = Some(row);
            return Ok(true);
        }
        Ok(false)
    }
    /// Resolve independent candidates once. Read dependent elements only
    /// when earlier bindings in this MATCH are available.
    pub fn run_with_resolver<'a>(
        &self,
        resolver: &'a mut DataResolver,
        args: Option<&'a SourceArguments>,
    ) -> PolarsResult<ResolvedRows<'a>> {
        self.run_filtered(resolver, args, None)
    }

    pub(super) fn run_filtered<'a>(
        &self,
        resolver: &'a mut DataResolver,
        args: Option<&'a SourceArguments>,
        expression: Option<&GDSExpr>,
    ) -> PolarsResult<ResolvedRows<'a>> {
        let mut operation = self.clone();
        operation.input = self.input.clone();
        operation.begin()?;
        let mut terms = BTreeMap::new();
        let predicate = if let Some(expression) = expression {
            let declarations = self.declarations()?;
            let predicate = RowPredicate::prepare(expression, args, |name| {
                matches!(declarations.get(name), Some(Kind::Node | Kind::Link))
                    || matches!(
                        self.input.get(name),
                        Some(MatchBinding::Node(_) | MatchBinding::Link(_) | MatchBinding::Null)
                    )
            })?;
            if !self.optional {
                terms = predicate.terms();
                terms.retain(|alias, _| !self.input.contains_key(alias));
            }
            Some(predicate)
        } else {
            None
        };
        operation.patterns.plan_reads(resolver, args, terms)?;
        if !operation.null_reference {
            operation.patterns.initialize_with_args(resolver, args)?;
        }
        Ok(ResolvedRows {
            operation,
            predicate,
            reads: Reads { resolver, args },
        })
    }

    /// Resolve a fresh MATCH for one upstream row. Candidates are materialized
    /// now, so the caller can reuse the resolver while iterating the matches.
    pub fn run_for_input(
        &self,
        input: MatchRow,
        resolver: &mut DataResolver,
        args: Option<&SourceArguments>,
    ) -> PolarsResult<CorrelatedRows> {
        use crate::collections::dataframe::{lit, pl::AnyValue};
        use crate::collections::dataset::base_frame::data_resolver::arguments::scalar;
        let mut null_reference = false;
        let mut lookup = |alias: &str, field: &str| {
            let value = match input.get(alias) {
                Some(MatchBinding::Node(node)) => node.property(field)?,
                Some(MatchBinding::Link(link)) => link.record.property(field)?,
                Some(MatchBinding::Null) => AnyValue::Null,
                Some(_) => {
                    return Err(error(format!(
                        "incoming binding `{alias}` is not a single Node or Link"
                    )))
                }
                None => {
                    return Err(error(format!(
                        "missing incoming binding `{alias}` for {alias}.{field}"
                    )))
                }
            };
            if matches!(value, AnyValue::Null) {
                // A null dependency cannot select a source. OPTIONAL still emits
                // the incoming row with nulls for the new declarations.
                null_reference = true;
                return Ok(lit(crate::collections::dataframe::pl::NULL));
            }
            Ok(scalar(&format!("{alias}.{field}"), value)?.expression())
        };
        let patterns = self
            .patterns
            .patterns()
            .iter()
            .map(|pattern| pattern.for_input(&mut lookup))
            .collect::<PolarsResult<Vec<_>>>()?;
        let mut operation = Self::new(patterns, self.optional);
        operation.input = input;
        operation.begin()?;
        operation.null_reference |= null_reference;
        if !operation.null_reference {
            operation.patterns.initialize_with_args(resolver, args)?;
        }
        Ok(CorrelatedRows(operation))
    }

    /// Cursor equivalent of FQ Match.run's repeated downstream invocation.
    /// Each yielded row is a snapshot; dropping early releases active claims.
    pub fn run(&mut self) -> MatchRows<'_> {
        self.reset();
        MatchRows {
            operation: self,
            finished: false,
        }
    }
}
impl AstNode for Match {
    type Value = MatchRow;
    fn value(&self) -> Option<&MatchRow> {
        self.value.as_ref()
    }
}
pub struct MatchRows<'a> {
    operation: &'a mut Match,
    finished: bool,
}
impl Iterator for MatchRows<'_> {
    type Item = PolarsResult<MatchRow>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.finished {
            return None;
        }
        match self.operation.next() {
            Ok(true) => Some(Ok(self.operation.value().expect("yielded row").clone())),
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
impl Drop for MatchRows<'_> {
    fn drop(&mut self) {
        self.operation.reset();
    }
}

/// An independent, single-input cursor. Its Match owns the relationship scope.
pub struct CorrelatedRows(Match);
impl Iterator for CorrelatedRows {
    type Item = PolarsResult<MatchRow>;
    fn next(&mut self) -> Option<Self::Item> {
        match self.0.next() {
            Ok(true) => Some(Ok(self.0.value.take().expect("yielded row"))),
            Ok(false) => None,
            Err(error) => {
                self.0.finished = true;
                Some(Err(error))
            }
        }
    }
}

/// A MATCH cursor that keeps the query context live for dependent reads.
pub struct ResolvedRows<'a> {
    predicate: Option<RowPredicate>,
    operation: Match,
    reads: Reads<'a>,
}
impl ResolvedRows<'_> {
    pub(super) fn operation(&self) -> &Match {
        &self.operation
    }

    pub(super) fn arguments(&self) -> Option<&SourceArguments> {
        self.reads.args
    }


    /// Endpoint choice for an eligible resolver-backed pattern, indexed from zero.
    pub fn traversal_plan(&self, index: usize) -> Option<TraversalPlan> {
        self.operation
            .patterns
            .patterns()
            .get(index)?
            .traversal_plan
    }
}
impl Iterator for ResolvedRows<'_> {
    type Item = PolarsResult<MatchRow>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.operation.finished {
            return None;
        }
        let result = self
            .reads
            .resolver
            .source_context()
            .signal()
            .check()
            .map_err(|e| e.into_polars())
            .and_then(|_| {
                self.operation
                    .advance(Some(&mut self.reads), self.predicate.as_ref())
            });
        match result {
            Ok(true) => Some(Ok(self.operation.value.take().expect("yielded row"))),
            Ok(false) => None,
            Err(error) => {
                self.operation.reset();
                self.operation.finished = true;
                Some(Err(error))
            }
        }
    }
}
