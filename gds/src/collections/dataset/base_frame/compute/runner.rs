//! The initial native slice of FQ compute/runner.ts: an existing AST, arguments,
//! cancellation and results. No external parser or second pipeline is added.
//! Adapted in part from Microsoft FlowQuery; MIT notice: ../../node/FLOWQUERY-LICENSE.

use super::super::BaseFrame;
use super::super::{
    bindings::{BindingFrames, BindingValue, Bindings},
    gql_ir::AstNode,
    gql_match::MatchError,
    source_provider::*,
    statement::Statement,
};
use crate::collections::dataframe::{GDSDataFrame, GDSPlan};
use crate::collections::dataset::{link::component::Link, path::component::Path};
use std::collections::BTreeSet;

pub struct Runner {
    statement: Statement,
    args: Option<SourceArguments>,
    signal: CancellationToken,
    plan: Option<GDSPlan>,
    base: Option<BaseFrame>,
}
impl Runner {
    /// Rust requires a statement; FQ's string-or-AST constructor can reject
    /// missing input at runtime. Text parsing remains GraphFrame's concern.
    pub fn new(statement: Statement, args: Option<SourceArguments>) -> Self {
        Self {
            statement,
            args,
            signal: CancellationToken::default(),
            plan: None,
            base: None,
        }
    }
    pub fn with_signal(mut self, signal: CancellationToken) -> Self {
        self.signal = signal;
        self
    }
    pub fn statement(&self) -> &Statement {
        &self.statement
    }
    pub fn args(&self) -> Option<&SourceArguments> {
        self.args.as_ref()
    }
    pub fn set_args(&mut self, args: Option<SourceArguments>) {
        self.args = args;
        self.plan = None;
        self.base = None;
    }
    pub fn signal(&self) -> CancellationToken {
        self.signal.clone()
    }
    pub fn cancel(&self) {
        self.signal.cancel();
    }
    pub fn plan(&self) -> Option<&GDSPlan> {
        self.plan.as_ref()
    }
    pub fn results(&self) -> Option<&GDSDataFrame> {
        self.base.as_ref().map(BaseFrame::dataframe)
    }
    /// The executed Node, deferred Link and replayable Path travel together.
    pub fn base(&self) -> Option<&BaseFrame> {
        self.base.as_ref()
    }
    pub fn into_base(self) -> SourceResult<BaseFrame> {
        self.base
            .ok_or_else(|| SourceError::Request("statement has not completed successfully".into()))
    }
    pub fn run(&mut self) -> SourceResult<()> {
        self.run_with_bindings(&mut Bindings::default())
    }
    /// FQ refreshes referenced LET values before running a statement. The
    /// registry is explicit here rather than a process-global singleton.
    pub fn run_with_bindings(&mut self, bindings: &mut Bindings) -> SourceResult<()> {
        self.base = None;
        self.plan = None;
        self.signal.check()?;
        let mut names = BTreeSet::new();
        fn collect(ast: &AstNode, names: &mut BTreeSet<String>) {
            if let AstNode::LoadBinding { name, .. } = ast {
                names.insert(name.clone());
            }
            for child in ast.children() {
                collect(child, names);
            }
        }
        collect(self.statement.ast(), &mut names);
        let mut records = BindingFrames::new();
        for name in names {
            bindings.materialize_with_signal(&name, Some(&self.signal))?;
            let value = bindings
                .get(&name)
                .ok_or_else(|| SourceError::Request(format!("Binding '{name}' is not defined")))?;
            match value {
                BindingValue::Records(frame) => { records.insert(name, frame.clone()); }
                BindingValue::Json(_) => return Err(SourceError::Unsupported(format!("LOAD binding '{name}' currently requires Polars records; JSON value loading is pending"))),
            }
        }
        self.signal.check()?;
        let link = Link::match_pattern_with_bindings(
            self.statement.ast(),
            self.statement.sources(),
            self.args.as_ref(),
            &records,
        )
        .map_err(|error| match error {
            MatchError::DataFrame(error) => SourceError::Backend(error),
            error => SourceError::Request(error.to_string()),
        })?;
        let path = Path::from_link(&link);
        self.plan = Some(path.plan().clone());
        self.signal.check()?;
        let node = path.collect()?;
        self.signal.check()?;
        self.base = Some(BaseFrame::from_components(node, link, path));
        Ok(())
    }
    pub fn into_results(self) -> SourceResult<GDSDataFrame> {
        self.into_base().map(BaseFrame::into_dataframe)
    }
}
