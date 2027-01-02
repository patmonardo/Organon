//! Initial internal graph-query representation, constructed independently of text parsing.
//! GraphFrame's external parser is one consumer. Lowering and execution remain separate.

mod entity;
mod group;
pub(crate) mod pattern;
pub use entity::EntityField;
pub use group::GroupExpression;
pub use pattern::{gql_pattern, GraphPattern, PatternComprehension, PatternExpressions};
pub(crate) mod list_scope;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum BindingKind {
    Node,
    Link,
    Record,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NodePattern {
    pub variable: String,
    pub label: Option<String>,
    /// Equality constraints in this node source's column vocabulary.
    pub properties: std::collections::BTreeMap<String, crate::collections::dataframe::GDSExpr>,
    pub identity: Option<crate::collections::dataframe::GDSExpr>,
}

impl NodePattern {
    pub fn new(variable: impl Into<String>, label: Option<String>) -> Self {
        Self {
            variable: variable.into(),
            label,
            properties: Default::default(),
            identity: None,
        }
    }
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
    pub fn set_property(
        &mut self,
        name: impl Into<String>,
        expression: crate::collections::dataframe::GDSExpr,
    ) {
        self.properties.insert(name.into(), expression);
    }
    pub fn property(&self, name: &str) -> Option<&crate::collections::dataframe::GDSExpr> {
        self.properties.get(name)
    }
    pub fn with_property(
        mut self,
        name: impl Into<String>,
        expression: crate::collections::dataframe::GDSExpr,
    ) -> Self {
        self.set_property(name, expression);
        self
    }
    pub fn with_identity(mut self, expression: crate::collections::dataframe::GDSExpr) -> Self {
        self.identity = Some(expression);
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Outgoing,
    Incoming,
}

impl Direction {
    pub(crate) fn reversed(self) -> Self {
        match self {
            Self::Outgoing => Self::Incoming,
            Self::Incoming => Self::Outgoing,
        }
    }

    /// Stored endpoint at which a traversal starts.
    pub fn anchor_column(self) -> &'static str {
        match self {
            Self::Outgoing => "source",
            Self::Incoming => "target",
        }
    }

    /// Stored endpoint reached by that traversal; storage direction is unchanged.
    pub fn next_column(self) -> &'static str {
        match self {
            Self::Outgoing => "target",
            Self::Incoming => "source",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LinkPattern {
    pub variable: Option<String>,
    pub label: Option<String>,
    /// An arrow constrains traversal. With no arrow each Link may be
    /// followed either way, once per distinct endpoint.
    pub direction: Option<Direction>,
    pub target: NodePattern,
}

#[derive(Debug, Clone, PartialEq)]
pub enum HopRange {
    Bounded(std::ops::RangeInclusive<u8>),
    Unbounded(usize),
    /// Select by Link count for each eligible pair of endpoints.
    Shortest {
        min: usize,
        max: Option<usize>,
        all: bool,
    },
}

impl From<std::ops::RangeInclusive<u8>> for HopRange {
    fn from(hops: std::ops::RangeInclusive<u8>) -> Self {
        Self::Bounded(hops)
    }
}

impl From<std::ops::RangeFrom<usize>> for HopRange {
    fn from(hops: std::ops::RangeFrom<usize>) -> Self {
        Self::Unbounded(hops.start)
    }
}

/// A fixed Link binds a single record. A range always binds a list,
/// even for an exact bound of one.
#[derive(Debug, Clone, PartialEq)]
pub struct PathSegment {
    pub link: LinkPattern,
    pub hops: Option<HopRange>,
}

impl PathSegment {
    pub(super) fn uses_list_slot(&self) -> bool {
        matches!(
            self.hops,
            Some(HopRange::Unbounded(_) | HopRange::Shortest { .. })
        )
    }

    pub(super) fn width(&self) -> usize {
        // Open and shortest searches own one list slot regardless of length.
        match &self.hops {
            Some(HopRange::Bounded(h)) => usize::from(*h.end()),
            _ => 1,
        }
    }
}

impl LinkPattern {
    pub fn fixed(self) -> PathSegment {
        PathSegment {
            link: self,
            hops: None,
        }
    }

    pub fn hops(self, hops: impl Into<HopRange>) -> PathSegment {
        PathSegment {
            link: self,
            hops: Some(hops.into()),
        }
    }

    /// One minimum-hop Path per endpoint pair, including in OPTIONAL MATCH.
    pub fn shortest(self, hops: impl Into<HopRange>) -> PathSegment {
        self.select_shortest(hops.into(), false)
    }

    /// Every minimum-hop Path per endpoint pair, including parallel Links.
    pub fn all_shortest(self, hops: impl Into<HopRange>) -> PathSegment {
        self.select_shortest(hops.into(), true)
    }

    fn select_shortest(self, bounds: HopRange, all: bool) -> PathSegment {
        let (min, max) = match bounds {
            HopRange::Bounded(h) => (usize::from(*h.start()), Some(usize::from(*h.end()))),
            HopRange::Unbounded(min) => (min, None),
            HopRange::Shortest { min, max, .. } => (min, max),
        };
        self.hops(HopRange::Shortest { min, max, all })
    }

    pub fn with_type(mut self, kind: impl Into<String>) -> Self {
        self.label = Some(kind.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Property {
    pub variable: String,
    pub name: String,
}

impl Property {
    pub fn new(variable: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            variable: variable.into(),
            name: name.into(),
        }
    }
    pub fn alias(self, alias: impl Into<String>) -> ReturnItem {
        ReturnItem {
            property: self,
            alias: alias.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatchQuery {
    pub start: NodePattern,
    pub links: Vec<LinkPattern>,
    pub projection: Property,
}

/// One FQ RETURN property with an explicit result-column name.
#[derive(Debug, Clone, PartialEq)]
pub struct ReturnItem {
    pub property: Property,
    pub alias: String,
}

/// One computed row expression and its explicit result-column name.
#[derive(Debug, Clone, PartialEq)]
pub struct ExpressionItem {
    pub expression: crate::collections::dataframe::GDSExpr,
    pub alias: String,
}

impl ExpressionItem {
    pub fn new(
        expression: crate::collections::dataframe::GDSExpr,
        alias: impl Into<String>,
    ) -> Self {
        Self {
            expression,
            alias: alias.into(),
        }
    }
}

/// A finite percentile fixed when the query is built.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Percentile(f64);

// The private constructor excludes NaN.
impl Eq for Percentile {}

impl Percentile {
    pub fn new(value: f64) -> Result<Self, InvalidPercentile> {
        if (0.0..=1.0).contains(&value) {
            Ok(Self(value))
        } else {
            Err(InvalidPercentile(value))
        }
    }

    pub fn value(self) -> f64 {
        self.0
    }
}

#[derive(Debug, thiserror::Error)]
#[error("percentile must be between 0 and 1 inclusive, got {0}")]
pub struct InvalidPercentile(f64);

/// Reducers operate on one evaluated value per input binding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reducer {
    Count,
    CountDistinct,
    Sum,
    Avg,
    Min,
    Max,
    Collect,
    CollectDistinct,
    /// Sample standard deviation (N - 1).
    StDev,
    /// Population standard deviation (N).
    StDevP,
    PercentileCont(Percentile),
    PercentileDisc(Percentile),
}

#[derive(Debug, Clone, PartialEq)]
pub struct AggregateItem {
    pub reducer: Reducer,
    pub input: ExpressionItem,
}

/// One expression in a WITH or RETURN. Only an explicit reducer changes
/// the cardinality of a clause. Plain Polars expressions stay row-scoped.
#[derive(Clone, Debug, PartialEq)]
pub enum Projection {
    Row(crate::collections::dataframe::GDSExpr),
    Reduce(Reducer, crate::collections::dataframe::GDSExpr),
    Computed(GroupExpression),
}

impl From<crate::collections::dataframe::GDSExpr> for Projection {
    fn from(value: crate::collections::dataframe::GDSExpr) -> Self {
        Self::Row(value)
    }
}

/// A named column, with or without a reducer.
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectionItem {
    pub alias: String,
    pub value: Projection,
}

impl ProjectionItem {
    pub fn new(value: impl Into<Projection>, alias: impl Into<String>) -> Self {
        Self {
            alias: alias.into(),
            value: value.into(),
        }
    }
}

impl From<ExpressionItem> for ProjectionItem {
    fn from(item: ExpressionItem) -> Self {
        Self::new(item.expression, item.alias)
    }
}

impl From<AggregateItem> for ProjectionItem {
    fn from(item: AggregateItem) -> Self {
        Self::new(item.reducer.on(item.input.expression), item.input.alias)
    }
}

impl Reducer {
    /// Use a reducer beside the grouping expressions in gql_with! or gql_return!.
    pub fn on(self, expression: crate::collections::dataframe::GDSExpr) -> Projection {
        Projection::Reduce(self, expression)
    }

    pub fn of(
        self,
        expression: crate::collections::dataframe::GDSExpr,
        alias: impl Into<String>,
    ) -> AggregateItem {
        AggregateItem {
            reducer: self,
            input: ExpressionItem::new(expression, alias),
        }
    }
}

/// One ORDER BY expression. Keys are evaluated in the scope of the clause.
#[derive(Debug, Clone, PartialEq)]
pub struct OrderItem {
    pub expression: crate::collections::dataframe::GDSExpr,
    pub descending: bool,
}

impl OrderItem {
    pub fn asc(expression: crate::collections::dataframe::GDSExpr) -> Self {
        Self {
            expression,
            descending: false,
        }
    }

    pub fn desc(expression: crate::collections::dataframe::GDSExpr) -> Self {
        Self {
            expression,
            descending: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum RowModifier {
    OrderBy(Vec<OrderItem>),
    OrderByCypher(Vec<OrderItem>),
    Skip(u32),
    Limit(u32),
}

/// One value per outer row, computed over all matching inner rows.
#[derive(Debug, Clone, PartialEq)]
pub enum SubqueryValue {
    PatternExists,
    PatternSize,
    Comprehension(crate::collections::dataframe::GDSExpr),
    Exists,
    Count,
    Collect(crate::collections::dataframe::GDSExpr),
}

/// Graph names and free expression variables occupy separate DSL namespaces.
#[derive(Default)]
pub(super) struct BranchNames {
    pub from_outer: bool,
    /// A comprehension may introduce every Node locally.
    pub comprehension: bool,
    pub properties: std::collections::BTreeSet<(String, String)>,
    /// Grouping and pagination need an independent partition per invocation.
    pub partitioned: bool,
    pub graph: std::collections::BTreeSet<String>,
    pub values: std::collections::BTreeSet<String>,
}

impl BranchNames {
    pub fn needs_index(&self) -> bool {
        self.from_outer || self.partitioned || !self.values.is_empty()
    }

    // A free property can refer to a LOAD record without an ID. Partition
    // by invocation instead of grouping these reads by graph identity.
    fn check_external_reads<'a>(
        &mut self,
        start: &NodePattern,
        links: impl Iterator<Item = &'a LinkPattern> + Clone,
    ) {
        self.partitioned |= self.graph.iter().any(|name| {
            name != &start.variable
                && !links
                    .clone()
                    .any(|l| l.variable.as_ref() == Some(name) || &l.target.variable == name)
        });
    }

    fn expression(&mut self, expr: &crate::collections::dataframe::GDSExpr) {
        for part in expr {
            if let crate::collections::dataframe::GDSExpr::Column(name) = part {
                if let Some((_, alias)) = EntityField::parse(name) {
                    self.graph.insert(alias.to_owned());
                    continue;
                }
                match name.split_once('.') {
                    Some(("$with", alias)) => {
                        self.values.insert(alias.to_owned());
                    }
                    Some(("$args" | "$let", _)) | None => {}
                    Some((alias, property)) => {
                        self.properties
                            .insert((alias.to_owned(), property.to_owned()));
                        self.graph.insert(alias.to_owned());
                    }
                }
            }
        }
    }
}

/// FlowQuery's local file formats. Text and CSV emit the entire UTF-8 document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum FileFormat {
    Json,
    Text,
    Csv,
}

/// A local file URI resolved before reading any input rows.
#[derive(Debug, Clone, PartialEq)]
pub enum FileUri {
    Literal(String),
    Argument(String),
    /// Ordered string expressions, corresponding to FlowQuery FString children.
    Template(Vec<crate::collections::dataframe::GDSExpr>),
}

impl From<String> for FileUri {
    fn from(uri: String) -> Self {
        Self::Literal(uri)
    }
}

impl From<&str> for FileUri {
    fn from(uri: &str) -> Self {
        Self::Literal(uri.into())
    }
}

/// A comma shares Link uniqueness. A new MATCH keeps the bindings but
/// starts a fresh set of Link claims for each incoming row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchBoundary {
    Comma,
    NewClause,
}

/// A typed query tree. A Match establishes graph bindings; Project reads a
/// property from its input. These nodes describe work, not cursor state.
#[derive(Debug, Clone, PartialEq)]
pub enum AstNode {
    /// One row per enclosing invocation. Only valid as the input to a
    /// subquery's initial UNWIND, e.g. OuterRow.unwind(gql_var("words"), "w").
    OuterRow,
    /// LOAD of a JSON or Polars LET binding AS variable.
    LoadBinding { name: String, variable: String },
    /// Explicit local file URI, resolved only at statement execution.
    LoadFile {
        uri: FileUri,
        format: FileFormat,
        variable: String,
    },
    Match {
        start: NodePattern,
        links: Vec<LinkPattern>,
    },
    /// One bounded segment, optionally between fixed chains. Its Link
    /// alias denotes a list, while fixed Link aliases denote single records.
    MatchRange {
        alias: String,
        start: NodePattern,
        prefix: Vec<LinkPattern>,
        link: LinkPattern,
        hops: std::ops::RangeInclusive<u8>,
        suffix: Vec<LinkPattern>,
    },
    /// Ordered segments of one named Path, sharing MATCH uniqueness.
    MatchRanges {
        alias: String,
        start: NodePattern,
        segments: Vec<PathSegment>,
    },
    MatchNext {
        input: Box<AstNode>,
        boundary: MatchBoundary,
        start: NodePattern,
        links: Vec<LinkPattern>,
    },
    /// Name only the immediately preceding pattern, including anonymous hops.
    NamedPath { input: Box<AstNode>, alias: String },
    /// OPTIONAL MATCH of one named Path. Its WHERE constrains
    /// candidates before missing rows receive nulls.
    OptionalPath {
        input: Box<AstNode>,
        alias: String,
        start: NodePattern,
        segments: Vec<PathSegment>,
    },
    /// One optional directed Link between two already-bound nodes. Its fresh
    /// Link variable is null when no candidate satisfies the whole pattern.
    OptionalLink {
        input: Box<AstNode>,
        source: String,
        target: String,
        variable: String,
        kind: Option<String>,
    },
    /// A post-match binding test (`IS NULL`, or `IS NOT NULL` when negated).
    IsNull {
        input: Box<AstNode>,
        variable: String,
        negated: bool,
    },
    Project {
        input: Box<AstNode>,
        property: Property,
    },
    Return {
        input: Box<AstNode>,
        columns: Vec<ReturnItem>,
    },
    /// Evaluate a local file URI for each incoming row and expand its records.
    LoadEach {
        input: Box<AstNode>,
        parts: Vec<crate::collections::dataframe::GDSExpr>,
        format: FileFormat,
        variable: String,
    },
    /// One row per list element, preserving the incoming binding scope.
    Unwind {
        input: Box<AstNode>,
        items: ExpressionItem,
        position: Option<String>,
    },
    /// Bind row expressions for subsequent clauses, preserving incoming bindings.
    With {
        input: Box<AstNode>,
        columns: Vec<ExpressionItem>,
    },
    /// A row-preserving WITH that closes the incoming scope. Keep listed
    /// graph and record bindings by name, and expose only the new values.
    WithOnly {
        input: Box<AstNode>,
        keep: Vec<String>,
        columns: Vec<ExpressionItem>,
    },
    /// Finish a grouped expression. ORDER BY can only see these outputs,
    /// never the intermediate reducer operands.
    GroupResults {
        input: Box<AstNode>,
        columns: Vec<ExpressionItem>,
    },
    /// Group rows and expose only the keys and reducers to subsequent clauses.
    AggregatedWith {
        input: Box<AstNode>,
        keys: Vec<ExpressionItem>,
        aggregates: Vec<AggregateItem>,
    },
    /// Final grouped RETURN. Empty keys reduce the entire input.
    Aggregate {
        input: Box<AstNode>,
        keys: Vec<ExpressionItem>,
        aggregates: Vec<AggregateItem>,
    },
    /// Row-preserving computed RETURN, using graph-qualified Polars expressions.
    ReturnExpressions {
        input: Box<AstNode>,
        columns: Vec<ExpressionItem>,
    },
    Modify {
        input: Box<AstNode>,
        modifier: RowModifier,
    },
    Subquery {
        input: Box<AstNode>,
        pattern: Box<AstNode>,
        value: SubqueryValue,
        alias: String,
    },
    /// A correlated MATCH with its own local graph bindings.
    Exists {
        input: Box<AstNode>,
        pattern: Box<AstNode>,
        negated: bool,
    },
    /// WHERE evaluated after its input establishes graph or record bindings.
    Where {
        input: Box<AstNode>,
        predicate: crate::collections::dataframe::GDSExpr,
    },
    /// The initial parameter-expression slice: property = $args.argument.
    ArgumentEquals {
        input: Box<AstNode>,
        property: Property,
        argument: String,
    },
}

impl AstNode {
    /// An adjacent sort can still read the input of a non-grouping WITH.
    /// Let execution and metadata consume it before closing the name scope.
    pub(super) fn split_ordered_with(&self) -> (&Self, Option<&RowModifier>) {
        if let Self::Modify { input, modifier } = self {
            if matches!(input.as_ref(), Self::WithOnly { .. })
                && matches!(
                    modifier,
                    RowModifier::OrderBy(_) | RowModifier::OrderByCypher(_)
                )
            {
                return (input, Some(modifier));
            }
        }
        (self, None)
    }

    /// Both authoring forms use the same traversal, scope and evidence rules.
    pub(super) fn path_segments(&self) -> std::borrow::Cow<'_, [PathSegment]> {
        match self {
            Self::MatchRanges { segments, .. } | Self::OptionalPath { segments, .. } => {
                std::borrow::Cow::Borrowed(segments)
            }
            Self::MatchRange {
                prefix,
                link,
                hops,
                suffix,
                ..
            } => {
                let segments = prefix
                    .iter()
                    .cloned()
                    .map(LinkPattern::fixed)
                    .chain(std::iter::once(link.clone().hops(hops.clone())))
                    .chain(suffix.iter().cloned().map(LinkPattern::fixed))
                    .collect();
                std::borrow::Cow::Owned(segments)
            }
            _ => unreachable!("only segmented MATCH patterns have segments"),
        }
    }

    /// OPTIONAL MATCH one named Path using the same fixed and variable
    /// segments as matching_ranges. A directly attached where_expr is
    /// part of the pattern. A miss preserves every incoming binding.
    pub fn optional_path(
        self,
        alias: impl Into<String>,
        start: NodePattern,
        segments: impl IntoIterator<Item = PathSegment>,
    ) -> Self {
        Self::OptionalPath {
            input: Box::new(self),
            alias: alias.into(),
            start,
            segments: segments.into_iter().collect(),
        }
    }

    /// Bind the current MATCH pattern as an ordered Path value.
    pub fn named_path(self, alias: impl Into<String>) -> Self {
        Self::NamedPath {
            input: Box::new(self),
            alias: alias.into(),
        }
    }

    /// Append a comma-separated pattern within the current MATCH.
    pub fn and_pattern(
        self,
        start: NodePattern,
        links: impl IntoIterator<Item = LinkPattern>,
    ) -> Self {
        Self::MatchNext {
            input: Box::new(self),
            boundary: MatchBoundary::Comma,
            start,
            links: links.into_iter().collect(),
        }
    }

    /// Begin another MATCH over the previous rows. Links are eligible again.
    pub fn then_match(
        self,
        start: NodePattern,
        links: impl IntoIterator<Item = LinkPattern>,
    ) -> Self {
        Self::MatchNext {
            input: Box::new(self),
            boundary: MatchBoundary::NewClause,
            start,
            links: links.into_iter().collect(),
        }
    }

    fn modify(self, modifier: RowModifier) -> Self {
        Self::Modify {
            input: Box::new(self),
            modifier,
        }
    }

    /// Stable FlowQuery sort. Nulls precede values in ASC and follow them in DESC.
    /// Use gql_var for projected aliases.
    pub fn order_by(self, keys: impl IntoIterator<Item = OrderItem>) -> Self {
        self.modify(RowModifier::OrderBy(keys.into_iter().collect()))
    }

    /// Stable openCypher sort. Nulls follow values in ASC and precede them in DESC.
    pub fn order_by_cypher(self, keys: impl IntoIterator<Item = OrderItem>) -> Self {
        self.modify(RowModifier::OrderByCypher(keys.into_iter().collect()))
    }

    /// Discard the first n rows in the current order, per invocation in a subquery.
    pub fn skip(self, n: u32) -> Self {
        self.modify(RowModifier::Skip(n))
    }

    /// Keep at most n rows in the current order, per invocation in a subquery.
    pub fn limit(self, n: u32) -> Self {
        self.modify(RowModifier::Limit(n))
    }

    fn subquery(self, pattern: AstNode, value: SubqueryValue, alias: impl Into<String>) -> Self {
        Self::Subquery {
            input: Box::new(self),
            pattern: Box::new(pattern),
            value,
            alias: alias.into(),
        }
    }

    /// Bind EXISTS as a Boolean readable through gql_var.
    pub fn with_exists(self, pattern: AstNode, alias: impl Into<String>) -> Self {
        self.subquery(pattern, SubqueryValue::Exists, alias)
    }

    /// Count matching rows, including parallel paths. An empty match yields zero.
    pub fn with_count(self, pattern: AstNode, alias: impl Into<String>) -> Self {
        self.subquery(pattern, SubqueryValue::Count, alias)
    }

    /// Collect one expression per matching row, retaining duplicates and nulls.
    pub fn with_collect(
        self,
        pattern: AstNode,
        expression: crate::collections::dataframe::GDSExpr,
        alias: impl Into<String>,
    ) -> Self {
        self.subquery(pattern, SubqueryValue::Collect(expression), alias)
    }

    /// Keep rows with a witness in a correlated MATCH or local UNWIND.
    /// Shared graph aliases correlate by identity. Other aliases stay local.
    pub fn where_exists(self, pattern: AstNode) -> Self {
        Self::Exists {
            input: Box::new(self),
            pattern: Box::new(pattern),
            negated: false,
        }
    }

    /// Keep rows without a witness in the correlated MATCH.
    pub fn where_not_exists(self, pattern: AstNode) -> Self {
        Self::Exists {
            input: Box::new(self),
            pattern: Box::new(pattern),
            negated: true,
        }
    }

    /// A WHERE directly on an optional or shortest Path filters candidates. Elsewhere
    /// it filters the existing graph or record rows.
    pub fn where_expr(self, predicate: crate::collections::dataframe::GDSExpr) -> Self {
        Self::Where {
            input: Box::new(self),
            predicate,
        }
    }

    /// Read a trusted file template once per incoming row, in order.
    pub fn load_file_each(
        self,
        parts: impl IntoIterator<Item = crate::collections::dataframe::GDSExpr>,
        format: FileFormat,
        variable: impl Into<String>,
    ) -> Self {
        Self::LoadEach {
            input: Box::new(self),
            parts: parts.into_iter().collect(),
            format,
            variable: variable.into(),
        }
    }

    /// Expand a list into rows. Read each element with gql_var(alias).
    pub fn unwind(
        self,
        expression: crate::collections::dataframe::GDSExpr,
        alias: impl Into<String>,
    ) -> Self {
        Self::Unwind {
            input: Box::new(self),
            items: ExpressionItem::new(expression, alias),
            position: None,
        }
    }

    /// Also expose the original zero-based position within each list.
    pub fn unwind_indexed(
        self,
        expression: crate::collections::dataframe::GDSExpr,
        alias: impl Into<String>,
        position: impl Into<String>,
    ) -> Self {
        Self::Unwind {
            input: Box::new(self),
            items: ExpressionItem::new(expression, alias),
            position: Some(position.into()),
        }
    }

    /// Non-reduced columns become grouping keys when a WITH contains a reducer.
    pub fn with_projection(
        self,
        columns: impl IntoIterator<Item = impl Into<ProjectionItem>>,
    ) -> Self {
        self.project_columns(columns, false)
    }

    /// Infer grouping keys and retain the authored order of result columns.
    pub fn returning_projection(
        self,
        columns: impl IntoIterator<Item = impl Into<ProjectionItem>>,
    ) -> Self {
        self.project_columns(columns, true)
    }

    /// Evaluate all aliases against the same incoming scope.
    pub fn with_exprs(self, columns: impl IntoIterator<Item = ExpressionItem>) -> Self {
        Self::With {
            input: Box::new(self),
            columns: columns.into_iter().collect(),
        }
    }

    /// Retain named Node, Link and LOAD bindings plus the computed columns.
    /// Carry a value or Path with `gql_var`. Duplicates remain separate.
    pub fn with_only<'a>(
        self,
        keep: impl IntoIterator<Item = &'a str>,
        columns: impl IntoIterator<Item = ExpressionItem>,
    ) -> Self {
        Self::WithOnly {
            input: Box::new(self),
            keep: keep.into_iter().map(str::to_owned).collect(),
            columns: columns.into_iter().collect(),
        }
    }

    /// WITH DISTINCT groups by the complete projected tuple, with no reducers.
    pub fn with_distinct(self, columns: impl IntoIterator<Item = ExpressionItem>) -> Self {
        self.with_aggregates(columns, [])
    }

    /// RETURN DISTINCT retains the first occurrence order of projected tuples.
    pub fn returning_distinct(self, columns: impl IntoIterator<Item = ExpressionItem>) -> Self {
        self.aggregate(columns, [])
    }

    /// Start a new scalar scope populated by one row per group.
    pub fn with_aggregates(
        self,
        keys: impl IntoIterator<Item = ExpressionItem>,
        aggregates: impl IntoIterator<Item = AggregateItem>,
    ) -> Self {
        Self::AggregatedWith {
            input: Box::new(self),
            keys: keys.into_iter().collect(),
            aggregates: aggregates.into_iter().collect(),
        }
    }

    pub fn aggregate(
        self,
        keys: impl IntoIterator<Item = ExpressionItem>,
        aggregates: impl IntoIterator<Item = AggregateItem>,
    ) -> Self {
        Self::Aggregate {
            input: Box::new(self),
            keys: keys.into_iter().collect(),
            aggregates: aggregates.into_iter().collect(),
        }
    }

    /// Project computed row expressions. Aggregation/grouping is a separate operation.
    pub fn returning_exprs(self, columns: impl IntoIterator<Item = ExpressionItem>) -> Self {
        Self::ReturnExpressions {
            input: Box::new(self),
            columns: columns.into_iter().collect(),
        }
    }

    /// RETURN named properties from this query's bindings.
    pub fn returning(self, columns: impl IntoIterator<Item = ReturnItem>) -> Self {
        Self::Return {
            input: Box::new(self),
            columns: columns.into_iter().collect(),
        }
    }
    /// Names used anywhere in this branch, including graph references inside
    /// deeper predicates. Intersect with the caller's bindings at each level.
    pub(super) fn branch_names(&self) -> BranchNames {
        let mut names = BranchNames::default();
        let pattern = match self {
            Self::Exists { pattern, .. } => pattern,
            Self::Subquery { pattern, value, .. } => {
                names.comprehension = matches!(value, SubqueryValue::Comprehension(_));
                if let SubqueryValue::Collect(expr) | SubqueryValue::Comprehension(expr) = value {
                    names.expression(expr);
                }
                pattern
            }
            _ => return names,
        };
        // Walk backwards from the projection. A local subquery supplies its
        // own alias to subsequent operations, but not to its own input.
        for node in std::iter::successors(Some(pattern.as_ref()), |n| n.children().next()) {
            match node {
                Self::MatchRange { alias, start, .. }
                | Self::MatchRanges { alias, start, .. }
                | Self::OptionalPath { alias, start, .. } => {
                    names.values.remove(alias);
                    let segments = node.path_segments();
                    if names.comprehension {
                        names.check_external_reads(start, segments.iter().map(|s| &s.link));
                    }
                    names.graph.insert(start.variable.clone());
                    for segment in segments.iter() {
                        names.graph.insert(segment.link.target.variable.clone());
                        if let Some(name) = &segment.link.variable {
                            if segment.hops.is_some() {
                                names.values.remove(name);
                            } else {
                                names.graph.insert(name.clone());
                            }
                        }
                    }
                }
                Self::Match { start, links } | Self::MatchNext { start, links, .. } => {
                    if names.comprehension {
                        names.check_external_reads(start, links.iter());
                    }
                    names.graph.insert(start.variable.clone());
                    for link in links {
                        names.graph.extend(link.variable.iter().cloned());
                        names.graph.insert(link.target.variable.clone());
                    }
                }
                Self::NamedPath { alias, .. } => {
                    names.values.remove(alias);
                }
                Self::OuterRow => names.from_outer = true,
                Self::Unwind {
                    items, position, ..
                } => {
                    // Resolve the input list before installing either output.
                    names.values.remove(&items.alias);
                    if let Some(position) = position {
                        names.values.remove(position);
                    }
                    names.expression(&items.expression);
                }
                Self::Where { predicate, .. } => names.expression(predicate),
                Self::Modify { modifier, .. } => match modifier {
                    RowModifier::OrderBy(keys) | RowModifier::OrderByCypher(keys) => {
                        for key in keys {
                            names.expression(&key.expression);
                        }
                    }
                    RowModifier::Skip(_) | RowModifier::Limit(_) => names.partitioned = true,
                },
                Self::AggregatedWith {
                    keys, aggregates, ..
                } => {
                    names.partitioned = true;
                    let items = keys.iter().chain(aggregates.iter().map(|a| &a.input));
                    for item in items.clone() {
                        names.values.remove(&item.alias);
                    }
                    for item in items {
                        names.expression(&item.expression);
                    }
                }
                Self::With { columns, .. }
                | Self::WithOnly { columns, .. }
                | Self::GroupResults { columns, .. } => {
                    if let Self::WithOnly { keep, .. } = node {
                        // The output can omit the anchor. Correlate by invocation.
                        names.partitioned = true;
                        names.graph.extend(keep.iter().cloned());
                    }
                    // All outputs become visible together. Remove them before
                    // finding incoming reads, including a sibling's old value.
                    for item in columns {
                        names.values.remove(&item.alias);
                    }
                    for item in columns {
                        names.expression(&item.expression);
                    }
                }
                Self::Subquery { .. } | Self::Exists { .. } => {
                    if let Self::Subquery { alias, .. } = node {
                        names.values.remove(alias);
                    }
                    let child = node.branch_names();
                    names.graph.extend(child.graph);
                    names.properties.extend(child.properties);
                    names.values.extend(child.values);
                }
                _ => {}
            }
        }
        names
    }

    /// Direct children in query-tree order. Match patterns are typed payloads.
    pub fn children(&self) -> impl Iterator<Item = &AstNode> {
        let mut branch = None;
        match self {
            Self::Exists { input, pattern, .. } | Self::Subquery { input, pattern, .. } => {
                branch = Some(pattern.as_ref());
                Some(input.as_ref())
            }
            Self::OuterRow
            | Self::Match { .. }
            | Self::MatchRange { .. }
            | Self::MatchRanges { .. }
            | Self::LoadBinding { .. }
            | Self::LoadFile { .. } => None,
            Self::Project { input, .. }
            | Self::NamedPath { input, .. }
            | Self::MatchNext { input, .. }
            | Self::OptionalPath { input, .. }
            | Self::OptionalLink { input, .. }
            | Self::IsNull { input, .. }
            | Self::Return { input, .. }
            | Self::ReturnExpressions { input, .. }
            | Self::AggregatedWith { input, .. }
            | Self::Aggregate { input, .. }
            | Self::LoadEach { input, .. }
            | Self::Unwind { input, .. }
            | Self::With { input, .. }
            | Self::WithOnly { input, .. }
            | Self::GroupResults { input, .. }
            | Self::Modify { input, .. }
            | Self::Where { input, .. }
            | Self::ArgumentEquals { input, .. } => Some(input.as_ref()),
        }
        .into_iter()
        .chain(branch)
    }
}

impl From<MatchQuery> for AstNode {
    fn from(query: MatchQuery) -> Self {
        Self::Project {
            input: Box::new(Self::Match {
                start: query.start,
                links: query.links,
            }),
            property: query.projection,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs_a_query_tree_without_an_external_parser() {
        let query = MatchQuery {
            start: NodePattern {
                variable: "a".into(),
                label: Some("A".into()),
                properties: Default::default(),
                identity: None,
            },
            links: vec![LinkPattern {
                variable: Some("r".into()),
                label: Some("KNOWS".into()),
                direction: Some(Direction::Outgoing),
                target: NodePattern {
                    variable: "b".into(),
                    label: None,
                    properties: Default::default(),
                    identity: None,
                },
            }],
            projection: Property {
                variable: "b".into(),
                name: "name".into(),
            },
        };
        let tree = AstNode::from(query);
        let child = tree.children().next().unwrap();
        match child {
            AstNode::Match { start, links } => {
                assert_eq!(start.variable, "a");
                assert_eq!(links[0].target.variable, "b");
                assert_eq!(links[0].variable.as_deref(), Some("r"));
            }
            _ => panic!("expected Match input"),
        }
        assert_eq!(child.children().count(), 0);
    }
}
