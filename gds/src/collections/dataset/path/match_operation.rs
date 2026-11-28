//! FlowQuery parsing/operations/match.ts, executed through Path's Patterns.
//! Adapted from Microsoft FlowQuery; MIT notice: ../node/FLOWQUERY-LICENSE.
//! This is the graph-binding slice of Match, not a full Operation/WHERE AST.

use super::{
    pattern::{error, Pattern, PatternElement, PatternValue},
    patterns::Patterns,
};
use crate::collections::dataframe::pl::PolarsResult;
use crate::collections::dataset::{
    base_frame::{ast_node::AstNode, data_resolver::DataResolver, graph_source::GraphSources},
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
        self.verify()?;
        let mut patterns = self.patterns.clone();
        patterns.initialize_with_resolver(resolver)?;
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
                (Kind::Node, MatchBinding::Null) => {
                    nodes.insert(name.clone(), None);
                }
                (_, MatchBinding::Null) => {
                    self.null_reference = true;
                }
                (Kind::Link, MatchBinding::Link(_) | MatchBinding::Links(_)) => return Err(error(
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
                                    [single] => MatchBinding::Link(single.clone()),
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
        let result = self.advance();
        if result.is_err() {
            self.reset();
        }
        result
    }
    fn advance(&mut self) -> PolarsResult<bool> {
        self.value = None;
        if self.finished {
            return Ok(false);
        }
        if !self.started {
            self.begin()?;
        }
        if !self.null_reference && self.patterns.next()? {
            self.matched = true;
            self.value = Some(self.bound_row());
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
