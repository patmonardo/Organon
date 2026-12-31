//! A graph record passes all tests or retains the first mismatch.

use crate::collections::dataset::core::frame::Grounded;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordScope<'a> {
    pub graph: &'a str,
    pub row: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordGround {
    Matched,
    GraphMismatch,
    LabelMismatch,
    /// Node evaluates identity and properties together in one Polars filter.
    NodeConstraintMismatch,
    LinkTypeMismatch,
    LinkPropertyMismatch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordJudgment<'a, R> {
    pub(crate) record: R,
    pub(crate) scope: RecordScope<'a>,
    pub(crate) ground: RecordGround,
}

impl<R> RecordJudgment<'_, R> {
    /// The very record tested, including traversal direction for a Link.
    pub fn record(&self) -> R
    where
        R: Copy,
    {
        self.record
    }

    pub fn holds(&self) -> bool {
        self.ground == RecordGround::Matched
    }
}

impl<'a, R> Grounded<'a> for RecordJudgment<'_, R> {
    type Scope = RecordScope<'a>;
    type Ground = RecordGround;

    fn scope(&'a self) -> Self::Scope {
        self.scope
    }

    fn ground(&'a self) -> Self::Ground {
        self.ground
    }
}
