//! FlowQuery source_provider.ts contracts, with Relationship named Link.
//! Adapted from Microsoft FlowQuery; MIT notice: ../node/FLOWQUERY-LICENSE.
//! Native Rust reads are synchronous page iterators; async providers and
//! arbitrary JS IDs/argument objects remain outside this first graph slice.

use crate::collections::dataframe::{
    col, lit,
    pl::{DataType, PolarsError, SchemaRef},
    GDSDataFrame, GDSExpr, GDSLazyFrame,
};
use std::{
    any::Any,
    collections::BTreeMap,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};

pub const SOURCE_CONTRACT_VERSION: u32 = 1;
pub type SourceResult<T> = Result<T, SourceError>;
pub type SourcePages = Box<dyn Iterator<Item = SourceResult<GDSDataFrame>> + Send>;
pub type SourceArguments = BTreeMap<String, SourceValue>;
pub type ReadSnapshot = Arc<dyn Any + Send + Sync>;

#[derive(Debug, thiserror::Error)]
pub enum SourceError {
    #[error("source capability: {0}")]
    Capability(String),
    #[error("source request: {0}")]
    Request(String),
    #[error("source response: {0}")]
    Response(String),
    #[error("source operation not supported: {0}")]
    Unsupported(String),
    #[error("query cancelled or closed")]
    Cancelled,
    #[error(transparent)]
    Backend(#[from] PolarsError),
}
impl SourceError {
    pub fn into_polars(self) -> PolarsError {
        match self {
            Self::Backend(error) => error,
            error => PolarsError::ComputeError(error.to_string().into()),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum SourceValue {
    Number(f64),
    String(String),
    Bool(bool),
}
impl SourceValue {
    pub(crate) fn expression(&self) -> GDSExpr {
        match self {
            Self::Number(value) => lit(*value),
            Self::String(value) => lit(value.clone()),
            Self::Bool(value) => lit(*value),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PredicateOperator {
    Eq,
    Gt,
    Gte,
    Lt,
    Lte,
    In,
}
#[derive(Debug, Clone, PartialEq)]
pub enum SourcePredicate {
    And(Vec<SourcePredicate>),
    Compare {
        op: PredicateOperator,
        property: String,
        value: SourceValue,
    },
    In {
        property: String,
        values: Vec<SourceValue>,
    },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StringOrdering {
    Binary,
    Codepoint,
}
#[derive(Debug, Clone, Default)]
pub struct PredicateCapabilities {
    pub operators: Vec<PredicateOperator>,
    pub properties: Option<Vec<String>>,
    pub string_ordering: Option<StringOrdering>,
}
impl PredicateCapabilities {
    pub fn pushed(&self, predicate: &SourcePredicate) -> Option<SourcePredicate> {
        let (operator, property, range_string) = match predicate {
            SourcePredicate::And(terms) => {
                let terms: Vec<_> = terms.iter().filter_map(|term| self.pushed(term)).collect();
                return (!terms.is_empty()).then_some(SourcePredicate::And(terms));
            }
            SourcePredicate::Compare {
                op,
                property,
                value,
            } => (
                *op,
                property,
                if matches!(
                    op,
                    PredicateOperator::Gt
                        | PredicateOperator::Gte
                        | PredicateOperator::Lt
                        | PredicateOperator::Lte
                ) {
                    match value {
                        SourceValue::String(value) => Some(value),
                        _ => None,
                    }
                } else {
                    None
                },
            ),
            SourcePredicate::In { property, .. } => (PredicateOperator::In, property, None),
        };
        if !self.operators.contains(&operator)
            || self
                .properties
                .as_ref()
                .is_some_and(|names| !names.contains(property))
        {
            return None;
        }
        if let Some(value) = range_string {
            // TS binary order and Polars Unicode order can disagree above D7FF.
            if self.string_ordering.is_none() || value.encode_utf16().any(|unit| unit >= 0xd800) {
                return None;
            }
        }
        Some(predicate.clone())
    }
}

#[derive(Debug, Clone)]
pub struct BaseSourceCapabilities {
    pub version: u32,
    pub predicates: Option<PredicateCapabilities>,
    pub streaming: bool,
    pub cacheable: bool,
    pub max_batch_size: Option<usize>,
    pub writes: bool,
    pub transactions: bool,
}
impl Default for BaseSourceCapabilities {
    fn default() -> Self {
        Self {
            version: SOURCE_CONTRACT_VERSION,
            predicates: None,
            streaming: false,
            cacheable: false,
            max_batch_size: None,
            writes: false,
            transactions: false,
        }
    }
}
impl BaseSourceCapabilities {
    pub fn validate(&self) -> SourceResult<()> {
        if self.version != SOURCE_CONTRACT_VERSION {
            return Err(SourceError::Capability(
                "unsupported contract version".into(),
            ));
        }
        if self.max_batch_size == Some(0) {
            return Err(SourceError::Capability(
                "maxBatchSize must be positive".into(),
            ));
        }
        if self.transactions && !self.writes {
            return Err(SourceError::Capability(
                "transactions requires writes".into(),
            ));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Default)]
pub struct NodeSourceCapabilities {
    pub base: BaseSourceCapabilities,
    pub lookup: bool,
}
#[derive(Debug, Clone, Default)]
pub struct LinkSourceCapabilities {
    pub base: BaseSourceCapabilities,
    pub expand_source: bool,
    pub expand_target: bool,
}

#[derive(Debug, Clone)]
pub struct ReadOptions {
    pub version: u32,
    pub predicate: Option<SourcePredicate>,
    pub args: Option<SourceArguments>,
    pub page_size: usize,
}
impl Default for ReadOptions {
    fn default() -> Self {
        Self {
            version: SOURCE_CONTRACT_VERSION,
            predicate: None,
            args: None,
            page_size: 256,
        }
    }
}
impl ReadOptions {
    pub fn validate(&self) -> SourceResult<()> {
        if self.version != SOURCE_CONTRACT_VERSION || self.page_size == 0 {
            return Err(SourceError::Request(
                "version must be 1 and pageSize must be positive".into(),
            ));
        }
        Ok(())
    }
    pub(crate) fn pushed(&self, capabilities: &BaseSourceCapabilities) -> Self {
        let mut options = self.clone();
        options.predicate = self
            .predicate
            .as_ref()
            .and_then(|predicate| capabilities.predicates.as_ref()?.pushed(predicate));
        options
    }
}
#[derive(Debug, Clone, Default)]
pub struct NodeScanRequest {
    pub options: ReadOptions,
    pub label: Option<String>,
    pub labels: Vec<String>,
}
#[derive(Debug, Clone)]
pub struct NodeLookupRequest {
    pub scan: NodeScanRequest,
    pub ids: Vec<String>,
}
#[derive(Debug, Clone, Default)]
pub struct LinkScanRequest {
    pub options: ReadOptions,
    pub kind: Option<String>,
    pub source_label: Option<String>,
    pub target_label: Option<String>,
}
/// FQ's stored left/right sides, not traversal direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EndpointSide {
    Source,
    Target,
}
impl EndpointSide {
    pub(super) fn anchor(direction: super::gql_ir::Direction) -> Self {
        use super::gql_ir::Direction;
        match direction {
            Direction::Outgoing => Self::Source,
            Direction::Incoming => Self::Target,
        }
    }

    pub fn column(self) -> &'static str {
        match self {
            Self::Source => "source",
            Self::Target => "target",
        }
    }
}
#[derive(Debug, Clone)]
pub struct LinkExpandRequest {
    pub scan: LinkScanRequest,
    pub side: EndpointSide,
    pub ids: Vec<String>,
}

#[derive(Clone, Default)]
pub struct CancellationToken {
    cancelled: Arc<AtomicBool>,
    parent: Option<Arc<CancellationToken>>,
}
impl CancellationToken {
    /// Closing a query cancels its outstanding reads without cancelling the caller.
    pub(super) fn child(&self) -> Self {
        Self {
            parent: Some(Arc::new(self.clone())),
            ..Self::default()
        }
    }
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }
    pub fn check(&self) -> SourceResult<()> {
        if self.cancelled.load(Ordering::Acquire) {
            Err(SourceError::Cancelled)
        } else if let Some(parent) = &self.parent {
            parent.check()
        } else {
            Ok(())
        }
    }
}
#[derive(Clone)]
pub struct SourceReadContext {
    pub signal: CancellationToken,
    pub snapshot: ReadSnapshot,
}
pub trait SourceProvider: Send + Sync {
    fn name(&self) -> &str;
    fn open_read_context(&self) -> SourceResult<ReadSnapshot> {
        Ok(Arc::new(()))
    }
    fn close_read_context(&self, _snapshot: ReadSnapshot) -> SourceResult<()> {
        Ok(())
    }
}
pub trait NodeSourceProvider: SourceProvider {
    fn capabilities(&self) -> NodeSourceCapabilities;
    fn scan(
        &self,
        request: NodeScanRequest,
        context: SourceReadContext,
    ) -> SourceResult<SourcePages>;
    /// Statement-backed scans can execute a nested query in the caller's scope.
    fn scan_in_context(
        &self,
        request: NodeScanRequest,
        read: SourceReadContext,
        _query: &mut super::source_context::SourceContext,
    ) -> SourceResult<SourcePages> {
        self.scan(request, read)
    }
    fn lookup(
        &self,
        _request: NodeLookupRequest,
        _context: SourceReadContext,
    ) -> SourceResult<SourcePages> {
        Err(SourceError::Unsupported("lookup".into()))
    }
    fn estimate(&self, _request: &NodeScanRequest) -> Option<usize> {
        None
    }
}
pub trait LinkSourceProvider: SourceProvider {
    /// Exact scan schema when it is stable across requests and snapshots.
    /// Providers needing a read to determine columns should keep the default.
    fn link_schema(&self) -> SourceResult<Option<SchemaRef>> {
        Ok(None)
    }

    /// Within one expansion, Links for different IDs retain their relative
    /// scan order. Per-ID order alone is sufficient for forward traversal.
    fn expansion_preserves_scan_order(&self) -> bool {
        false
    }

    fn capabilities(&self) -> LinkSourceCapabilities;
    fn scan(
        &self,
        request: LinkScanRequest,
        context: SourceReadContext,
    ) -> SourceResult<SourcePages>;
    /// Statement-backed scans can execute a nested query in the caller's scope.
    fn scan_in_context(
        &self,
        request: LinkScanRequest,
        read: SourceReadContext,
        _query: &mut super::source_context::SourceContext,
    ) -> SourceResult<SourcePages> {
        self.scan(request, read)
    }
    fn expand(
        &self,
        _request: LinkExpandRequest,
        _context: SourceReadContext,
    ) -> SourceResult<SourcePages> {
        Err(SourceError::Unsupported("expand".into()))
    }
}

impl SourcePredicate {
    pub(super) fn pinned_id(&self) -> Option<&String> {
        match self {
            SourcePredicate::Compare {
                op: PredicateOperator::Eq,
                property,
                value: SourceValue::String(value),
            } if property == "id" => Some(value),
            SourcePredicate::And(terms) => terms.iter().find_map(Self::pinned_id),
            _ => None,
        }
    }

    /// Conservative provider filtering, following FQ matchesPredicate. This is
    /// deliberately not the final Cypher WHERE or Node constraint semantics.
    pub fn expression(&self, plan: &mut GDSLazyFrame) -> SourceResult<GDSExpr> {
        match self {
            Self::And(terms) => {
                let mut result = lit(true);
                for term in terms {
                    result = result.and(term.expression(plan)?);
                }
                Ok(result)
            }
            Self::In { property, values } => equality(plan, property, values),
            Self::Compare {
                op: PredicateOperator::Eq,
                property,
                value,
            } => equality(plan, property, std::slice::from_ref(value)),
            Self::Compare {
                op: PredicateOperator::In,
                ..
            } => Err(SourceError::Request("IN requires a values list".into())),
            Self::Compare {
                op,
                property,
                value,
            } => {
                let schema = plan.collect_schema()?;
                let comparable = match (schema.get(property), value) {
                    (Some(dtype), SourceValue::Number(_)) => dtype.is_numeric(),
                    (Some(DataType::String), SourceValue::String(bound)) => {
                        !bound.encode_utf16().any(|unit| unit >= 0xd800)
                    }
                    _ => false,
                };
                if !comparable {
                    return Ok(lit(true));
                }
                let (left, right) = (col(property), value.expression());
                let expression = match op {
                    PredicateOperator::Gt => left.gt(right),
                    PredicateOperator::Gte => left.gt_eq(right),
                    PredicateOperator::Lt => left.lt(right),
                    PredicateOperator::Lte => left.lt_eq(right),
                    _ => unreachable!(),
                };
                Ok(expression.fill_null(lit(true)))
            }
        }
    }
}
fn equality(
    plan: &mut GDSLazyFrame,
    property: &str,
    values: &[SourceValue],
) -> SourceResult<GDSExpr> {
    let schema = plan.collect_schema()?;
    let Some(dtype) = schema.get(property) else {
        return Ok(lit(false));
    };
    if !dtype.is_numeric() && dtype != &DataType::String {
        return Ok(lit(true));
    }
    let mut result = lit(false);
    for value in values {
        let compatible = match value {
            SourceValue::Number(_) => dtype.is_numeric(),
            SourceValue::String(_) => dtype == &DataType::String,
            SourceValue::Bool(_) => false,
        };
        if compatible {
            result = result.or(col(property).eq(value.expression()));
        }
    }
    Ok(col(property).is_null().or(result.fill_null(lit(false))))
}
