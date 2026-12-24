//! Fixed-hop directed MATCH lowered to Polars joins, predicates and projection.
//! Registered Link type metadata takes precedence over the flat `kind` column.
//! It is a deliberately small internal operation, not full Cypher/GQL semantics.

use crate::collections::dataset::link::object::LinkObject;
use std::collections::{HashMap, HashSet};

use super::bindings::BindingFrames;
use super::compute::provenance::{Capture, LOAD_INDEX};
use super::gql_expression::ExpressionInputs;
use super::gql_ir::{
    AstNode, BindingKind, BranchNames, LinkPattern, MatchQuery, NodePattern, RowModifier,
    SubqueryValue,
};
use super::graph_source::GraphSources;
use super::kg::KnowledgeGraph;
use super::source_provider::SourceArguments;
use crate::collections::dataframe::pl::{JoinArgs, JoinCoalesce, PolarsError};
use crate::collections::dataframe::{col, lit, GDSDataFrame, GDSExpr, GDSLazyFrame, JoinType};

/// Root snapshots and the execution context for file reads driven by rows.
#[derive(Clone, Copy, Default)]
pub(super) struct LoadFrames<'a> {
    pub hop_links: &'a [GDSLazyFrame],
    pub bindings: Option<&'a BindingFrames>,
    pub file: Option<&'a GDSDataFrame>,
    pub signal: Option<&'a super::source_provider::CancellationToken>,
    pub file_fields:
        Option<&'a std::collections::BTreeMap<String, std::collections::BTreeSet<String>>>,
}

#[derive(Debug, thiserror::Error)]
pub enum MatchError {
    #[error("invalid MATCH: {0}")]
    Invalid(String),
    #[error(transparent)]
    DataFrame(#[from] PolarsError),
    #[error(transparent)]
    Source(#[from] super::source_provider::SourceError),
}

fn field(prefix: &str, name: &str) -> String {
    format!("{prefix}_{name}")
}

fn renamed(mut source: GDSLazyFrame, prefix: &str) -> Result<GDSLazyFrame, MatchError> {
    let names = source.columns()?;
    Ok(source.select_exprs(
        names
            .iter()
            .map(|name| col(name).alias(field(prefix, name)))
            .collect(),
    ))
}

fn node_frame(
    graph: &GraphSources,
    node: &NodePattern,
    prefix: &str,
) -> Result<GDSLazyFrame, MatchError> {
    renamed(graph.nodes.clone().matching(node)?.scan(), prefix)
}

fn link_frame(
    mut plan: GDSLazyFrame,
    kind: Option<&str>,
    prefix: &str,
) -> Result<GDSLazyFrame, MatchError> {
    if let Some(kind) = kind {
        let key = LinkObject::kind_expr(&plan.collect_schema()?).unwrap_or_else(|| col("kind"));
        plan = plan.filter(key.eq(lit(kind.to_owned())));
    }
    renamed(plan, prefix)
}

fn join(
    left: GDSLazyFrame,
    right: GDSLazyFrame,
    left_key: String,
    right_key: String,
) -> GDSLazyFrame {
    let mut args = JoinArgs::new(JoinType::Inner);
    args.coalesce = JoinCoalesce::KeepColumns;
    // COLLECT observes the traversal order of matching links.
    args.maintain_order = crate::collections::dataframe::pl::MaintainOrderJoin::LeftRight;
    left.join(right, vec![col(&left_key)], vec![col(&right_key)], args)
}

// Each MATCH gets a fresh physical frame. Its parent row and its own
// invocation index must coexist while a deeper branch is being evaluated.
const CALL_ROW: &str = "__fq_call_row";
const PARENT_ROW: &str = "__fq_parent_row";

#[derive(Clone)]
struct BoundFrame {
    frame: GDSLazyFrame,
    bindings: HashMap<String, (String, BindingKind)>,
    // Physical slots are disjoint from graph properties and provenance copies.
    variables: HashMap<String, String>,
}

impl MatchQuery {
    /// Prepare a lazy result over graph tables, validating the resulting schema
    /// without collecting rows. Each match retains its multiplicity. A Link
    /// cannot occur twice in this pattern; nodes may repeat, including a
    /// repeated variable, which imposes identity equality.
    ///
    /// Properties are table columns. Missing columns are errors in this subset.
    pub fn lower(&self, graph: &KnowledgeGraph) -> Result<GDSLazyFrame, MatchError> {
        self.lower_sources(&graph.sources())
    }

    /// Lower directly over deferred sources; identity integrity is the producer's contract.
    pub fn lower_sources(&self, sources: &GraphSources) -> Result<GDSLazyFrame, MatchError> {
        AstNode::from(self.clone()).lower_sources(sources)
    }
}

fn constrained(node: &NodePattern) -> bool {
    node.identity.is_some() || node.label.is_some() || !node.properties.is_empty()
}

impl KnowledgeGraph {
    /// Bound each directed join on a validated, materialized graph before
    /// building a Statement. A frontier counts prefixes by endpoint, never
    /// enumerating the paths or materializing their joined property columns.
    /// Namespace, repeated-variable and Link uniqueness checks can only reduce
    /// these counts. Leave their semantics to lower_pattern.
    pub(crate) fn check_match_expansion(
        &self,
        start: &NodePattern,
        hops: &[LinkPattern],
        limit: usize,
    ) -> Result<(), MatchError> {
        let graph = self.sources();
        let matching_ids = |node: &NodePattern| -> Result<HashSet<String>, PolarsError> {
            let nodes = graph
                .nodes
                .clone()
                .matching(node)?
                .scan()
                .select_exprs(vec![col("id")])
                .collect()?;
            Ok(nodes
                .column("id")?
                .str()?
                .iter()
                .flatten()
                .map(str::to_owned)
                .collect())
        };
        let mut frontier: HashMap<_, _> = matching_ids(start)?
            .into_iter()
            .map(|id| (id, 1usize))
            .collect();
        for (i, hop) in hops.iter().enumerate() {
            if frontier.is_empty() {
                break;
            }
            // A validated graph has one Node per id. As in lower_pattern,
            // restrict the next endpoint before multiplying by prefix counts.
            let eligible = constrained(&hop.target)
                .then(|| matching_ids(&hop.target))
                .transpose()?;
            let mut links = graph.links.scan();
            if let Some(kind) = &hop.label {
                links = LinkObject::of_types(links, &[kind]);
            }
            let from = hop.direction.anchor_column();
            let to = hop.direction.next_column();
            let edges = links.select_exprs(vec![col(from), col(to)]).collect()?;
            let sources = edges.column(from)?.str()?;
            let targets = edges.column(to)?.str()?;
            let active = std::mem::take(&mut frontier);
            let mut total = 0usize;
            for (source, target) in sources.iter().flatten().zip(targets.iter().flatten()) {
                if eligible.as_ref().is_some_and(|ids| !ids.contains(target)) {
                    continue;
                }
                if let Some(&count) = active.get(source) {
                    if count > limit - total {
                        return Err(MatchError::Invalid(format!(
                            "hop {} exceeds the budget of {limit} candidate paths after Node filters and before uniqueness checks",
                            i + 1
                        )));
                    }
                    total += count;
                    *frontier.entry(target.to_owned()).or_default() += count;
                }
            }
        }
        Ok(())
    }
}

fn lower_pattern(
    graph: &GraphSources,
    start: &NodePattern,
    links: &[LinkPattern],
    hop_links: &[GDSLazyFrame],
) -> Result<BoundFrame, MatchError> {
    let mut bindings = HashMap::new();
    bindings.insert(start.variable.clone(), ("n0".to_owned(), BindingKind::Node));
    let mut frame = node_frame(graph, start, "n0")?;
    for (i, link) in links.iter().enumerate() {
        let lp = format!("l{i}");
        let np = format!("n{}", i + 1);
        if let Some(variable) = &link.variable {
            if bindings
                .insert(variable.clone(), (lp.clone(), BindingKind::Link))
                .is_some()
            {
                return Err(MatchError::Invalid(format!(
                    "repeated or conflicting Link variable `{variable}`"
                )));
            }
        }
        let source = if hop_links.is_empty() {
            graph.links.scan()
        } else {
            hop_links[i].clone()
        };
        let links = link_frame(source, link.label.as_deref(), &lp)?;
        let nodes = node_frame(graph, &link.target, &np)?;
        let attach = |prefixes, edges| {
            join(
                prefixes,
                edges,
                field(&format!("n{i}"), "id"),
                field(&lp, link.direction.anchor_column()),
            )
        };
        let reach = |edges, nodes| {
            join(
                edges,
                nodes,
                field(&lp, link.direction.next_column()),
                field(&np, "id"),
            )
        };
        // At a fan-out, eliminate Links to ineligible Nodes before multiplying
        // them by the incoming prefixes. Both joins retain LeftRight order:
        // prefix first, then Link, then target. Keep all three physical slots.
        frame = if i > 0 && constrained(&link.target) {
            attach(frame, reach(links, nodes))
        } else {
            reach(attach(frame, links), nodes)
        };
        // IDs are local to their graph. A Link can name endpoints in
        // other graphs without changing its own namespace.
        let schema = frame.collect_schema()?;
        let namespace = |prefix: &str, side| {
            super::source_access::namespace_expr(&schema, &format!("{prefix}_"), side)
        };
        let anchor = format!("n{i}");
        let (left, right) = match link.direction {
            super::gql_ir::Direction::Outgoing => (&anchor, &np),
            super::gql_ir::Direction::Incoming => (&np, &anchor),
        };
        for (node, side) in [(left, "_leftGraph"), (right, "_rightGraph")] {
            let endpoint = namespace(&lp, Some(side));
            let actual = namespace(node, None);
            if endpoint.is_some() || actual.is_some() {
                frame = frame.filter(
                    actual
                        .unwrap_or_else(|| lit("virtual"))
                        .eq(endpoint.unwrap_or_else(|| lit("virtual"))),
                );
            }
        }
        for previous in 0..i {
            frame = frame.filter(LinkObject::distinct_links(
                &schema,
                &format!("{lp}_"),
                &format!("l{previous}_"),
            ));
        }
        if let Some((old, is_node)) = bindings.get(&link.target.variable) {
            if *is_node != BindingKind::Node {
                return Err(MatchError::Invalid(format!(
                    "node variable `{}` names a Link",
                    link.target.variable
                )));
            }
            frame = frame.filter(col(&field(old, "id")).eq(col(&field(&np, "id"))));
            if let (Some(a), Some(b)) = (namespace(old, None), namespace(&np, None)) {
                frame = frame.filter(a.eq(b));
            }
        } else {
            bindings.insert(link.target.variable.clone(), (np, BindingKind::Node));
        }
    }
    Ok(BoundFrame {
        frame,
        bindings,
        variables: HashMap::new(),
    })
}

enum Correlated<'a> {
    Filter(bool),
    Bind(&'a SubqueryValue, &'a str),
}

impl BoundFrame {
    /// Project only the referenced enclosing bindings. Hidden provenance and
    /// the parent's own caller index must stay outside this branch.
    fn outer_row(outer: &BoundFrame, names: &BranchNames) -> Result<Self, MatchError> {
        let mut frame = outer.frame.clone();
        let columns = frame.columns()?;
        let mut projection = Vec::new();
        let mut bindings = HashMap::new();
        for name in &names.graph {
            if let Some(binding) = outer.bindings.get(name) {
                let prefix = format!("{}_", binding.0);
                projection.extend(
                    columns
                        .iter()
                        .filter(|c| c.starts_with(&prefix))
                        .map(|c| col(c)),
                );
                bindings.insert(name.clone(), binding.clone());
            }
        }
        let variables = outer.project_invocation(names, &mut projection)?;
        Ok(Self {
            frame: frame.select_exprs(projection),
            bindings,
            variables,
        })
    }

    // The caller index keeps nulls, lists and repeated identities separate.
    fn project_invocation(
        &self,
        names: &BranchNames,
        projection: &mut Vec<GDSExpr>,
    ) -> Result<HashMap<String, String>, MatchError> {
        projection.push(col(CALL_ROW).alias(PARENT_ROW));
        let mut variables = HashMap::new();
        for (i, name) in names.values.iter().enumerate() {
            let key = self
                .variables
                .get(name)
                .ok_or_else(|| MatchError::Invalid(format!("unbound WITH variable `{name}`")))?;
            let slot = format!("__fq_with_{i}");
            projection.push(col(key).alias(&slot));
            variables.insert(name.clone(), slot);
        }
        Ok(variables)
    }

    /// Carry graph bindings needed below this MATCH through the intervening
    /// scope. Join distinct identity tuples so parallel outer rows cannot
    /// multiply the witnesses of a single invocation.
    fn inherit(mut self, outer: &BoundFrame, branch: &BranchNames) -> Result<Self, MatchError> {
        use crate::collections::dataframe::{pl::MaintainOrderJoin, UniqueKeepStrategy};
        let mut inherited = Vec::new();
        let mut shared = Vec::new();
        for name in branch.graph.iter().cloned() {
            if outer.variables.contains_key(&name) {
                return Err(MatchError::Invalid(format!(
                    "subquery cannot bind scalar `{name}` as a graph entity"
                )));
            }
            let Some((prefix, kind)) = outer.bindings.get(&name) else {
                continue;
            };
            if let Some((local, local_kind)) = self.bindings.get(&name) {
                if kind != local_kind {
                    return Err(MatchError::Invalid(format!(
                        "conflicting subquery binding `{name}`"
                    )));
                }
                shared.push((local.clone(), prefix));
            } else {
                inherited.push((name, prefix, *kind));
            }
        }
        if inherited.is_empty() && !branch.needs_index() {
            return Ok(self);
        }
        if shared.is_empty() {
            return Err(MatchError::Invalid(
                "subquery MATCH requires a shared graph binding".into(),
            ));
        }
        let mut left = Vec::new();
        let mut right = Vec::new();
        let mut keys = Vec::new();
        let mut projection = Vec::new();
        for (i, (local, prefix)) in shared.iter().enumerate() {
            let key = format!("__fq_anchor_{i}");
            left.push(col(&field(local, "id")));
            right.push(col(&key));
            projection.push(col(&field(prefix, "id")).alias(&key));
            keys.push(key);
        }
        let mut source = outer.frame.clone();
        let columns = source.columns()?;
        for (i, (name, prefix, kind)) in inherited.into_iter().enumerate() {
            let slot = format!("__fq_scope_{i}");
            let start = format!("{prefix}_");
            for column in &columns {
                if let Some(property) = column.strip_prefix(&start) {
                    projection.push(col(column).alias(field(&slot, property)));
                }
            }
            keys.push(field(&slot, "id"));
            self.bindings.insert(name, (slot, kind));
        }
        let domain = if !branch.needs_index() {
            let subset: Vec<_> = keys.iter().map(String::as_str).collect();
            source
                .select_exprs(projection)
                .unique(Some(&subset), UniqueKeepStrategy::Any)
        } else {
            self.variables = outer.project_invocation(branch, &mut projection)?;
            source.select_exprs(projection)
        };
        let mut join = JoinArgs::new(JoinType::Inner);
        join.maintain_order = MaintainOrderJoin::LeftRight;
        join.coalesce = JoinCoalesce::KeepColumns;
        self.frame = self.frame.join(domain, left, right, join);
        Ok(self)
    }

    fn correlate(
        mut self,
        inner: BoundFrame,
        operation: Correlated<'_>,
        evidence: Vec<(String, GDSExpr)>,
        keep_index: bool,
        args: ExpressionInputs<'_>,
    ) -> Result<Self, MatchError> {
        use crate::collections::dataframe::{pl::MaintainOrderJoin, UniqueKeepStrategy};

        let outer_columns = self.frame.columns()?;
        // An indexed invocation already identifies the complete outer row,
        // including records without an ID and repeated UNWIND occurrences.
        let mut aliases: Vec<_> = if outer_columns.iter().any(|name| name == CALL_ROW) {
            Vec::new()
        } else {
            inner.bindings.keys().collect()
        };
        // The existence marker must be a matched ID. An inherited OPTIONAL
        // Link can legitimately have a null ID in a successful invocation.
        aliases.sort_by_key(|name| (inner.bindings[*name].0.starts_with("__fq_scope_"), *name));
        let mut outer_keys = Vec::new();
        let mut inner_keys = Vec::new();
        let mut projection = Vec::new();
        for alias in aliases {
            let Some((outer, _)) = self.bindings.get(alias) else {
                continue;
            };
            let (prefix, _) = &inner.bindings[alias];
            let key = format!("__fq_exists_{}", outer_keys.len());
            outer_keys.push(col(&field(outer, "id")));
            inner_keys.push(col(&key));
            projection.push(col(&field(prefix, "id")).alias(key));
        }
        use crate::collections::dataframe::{
            lit,
            pl::{Scalar, Series},
        };
        const RESULT: &str = "__fq_subquery";
        // Reduce before joining. Every outer row, including repeated identities,
        // receives exactly one result without multiplying any of its bindings.
        let mut columns = Vec::new();
        for name in outer_columns {
            if name == CALL_ROW {
                if keep_index {
                    columns.push(col(CALL_ROW));
                }
                outer_keys.push(col(CALL_ROW));
                // A nested caller may itself have a PARENT_ROW. EXISTS must
                // test the nullable right-hand key, never that outer index.
                let key = "__fq_matched_call";
                inner_keys.push(col(key));
                projection.push(col(PARENT_ROW).alias(key));
            } else {
                columns.push(col(&name));
            }
        }
        let Some(witness) = inner_keys.first().cloned() else {
            return Err(MatchError::Invalid(
                "subquery requires a shared graph binding".into(),
            ));
        };
        let mut snapshots = Vec::with_capacity(evidence.len() + 1);
        for (name, snapshot) in evidence {
            columns.push(col(&name));
            snapshots.push(snapshot.alias(name));
        }
        let (candidates, result) = match operation {
            Correlated::Bind(SubqueryValue::Collect(expr), _) => {
                let value = inner.expression(expr, args)?;
                let mut rows = inner.frame.with_columns_exprs(vec![value.alias(RESULT)]);
                let schema = rows.collect_schema()?;
                let dtype = schema.get(RESULT).expect("projected subquery column");
                let empty = Scalar::new_list(Series::new_empty(Default::default(), dtype));
                snapshots.push(col(RESULT).implode(true));
                let groups = rows.group_by(projection, true).agg(snapshots);
                (groups, col(RESULT).fill_null(lit(empty)))
            }
            Correlated::Bind(SubqueryValue::Count, _) => {
                snapshots.push(crate::collections::dataframe::len().alias(RESULT));
                let count = inner.frame.group_by(projection, true).agg(snapshots);
                (count, col(RESULT).fill_null(lit(0u32)))
            }
            _ => {
                let keys = if snapshots.is_empty() {
                    inner
                        .frame
                        .select_exprs(projection)
                        .unique(None, UniqueKeepStrategy::Any)
                } else {
                    inner.frame.group_by(projection, true).agg(snapshots)
                };
                (keys, witness.is_not_null())
            }
        };
        let mut join = JoinArgs::new(JoinType::Left);
        join.coalesce = JoinCoalesce::KeepColumns;
        join.maintain_order = MaintainOrderJoin::Left;
        // A null carried from an optional binding identifies the same context
        // on both sides. Direct MATCH identities are always non-null.
        join.nulls_equal = true;
        let joined = self.frame.join(candidates, outer_keys, inner_keys, join);
        self.frame = match operation {
            Correlated::Filter(negated) => {
                joined.filter(if negated { result.not() } else { result })
            }
            Correlated::Bind(_, alias) => {
                if alias.is_empty()
                    || self.bindings.contains_key(alias)
                    || self.variables.contains_key(alias)
                {
                    return Err(MatchError::Invalid(
                        "subquery requires a fresh nonempty alias".into(),
                    ));
                }
                let slot = format!("__fq_with_{}", self.variables.len());
                columns.push(result.alias(&slot));
                self.variables.insert(alias.to_owned(), slot);
                joined
            }
        }
        .select_exprs(columns);
        Ok(self)
    }

    fn expression(
        &self,
        expression: &GDSExpr,
        args: ExpressionInputs<'_>,
    ) -> Result<GDSExpr, MatchError> {
        super::gql_expression::lower(
            expression,
            |variable, name| {
                let (prefix, _) = self.binding(variable)?;
                Ok(field(prefix, name))
            },
            &self.variables,
            args,
        )
    }

    fn unwind(
        mut self,
        items: &super::gql_ir::ExpressionItem,
        position: Option<&str>,
        args: ExpressionInputs<'_>,
        capture: Option<&mut Capture>,
    ) -> Result<Self, MatchError> {
        use crate::collections::dataframe::{int_ranges, lit, pl::DataType};
        let alias = items.alias.as_str();
        if position == Some(alias)
            || std::iter::once(alias)
                .chain(position)
                .any(|name| name.is_empty() || self.bindings.contains_key(name))
        {
            return Err(MatchError::Invalid(
                "UNWIND requires distinct nonempty names separate from entity and record bindings"
                    .into(),
            ));
        }
        let expression = self.expression(&items.expression, args)?;
        let mut slot = |name: &str| {
            let next = self.variables.len();
            self.variables
                .entry(name.to_owned())
                .or_insert_with(|| format!("__fq_with_{next}"))
                .clone()
        };
        let value = slot(alias);
        self.frame = self
            .frame
            .with_columns_exprs(vec![expression.alias(&value)]);
        match self.frame.collect_schema()?.get(&value) {
            Some(DataType::List(_)) => {}
            Some(DataType::Null) => {
                self.frame = self.frame.with_columns_exprs(vec![col(&value)
                    .cast(DataType::List(Box::new(DataType::Null)))
                    .alias(&value)]);
            }
            _ => return Err(MatchError::Invalid("UNWIND requires a list".into())),
        }
        // Polars explode normally supplies a null row for empty and null
        // lists. Filter the container first so real null elements survive.
        let length = col(&value).list().len();
        self.frame = self.frame.filter(length.clone().gt(lit(0u32)));
        if position.is_some() || capture.is_some() {
            let index = position.map(slot).unwrap_or_else(|| "__fq_position".into());
            let indices = int_ranges(lit(0i64), length, lit(1i64), DataType::UInt32);
            self.frame = self
                .frame
                .with_columns_exprs(vec![indices.alias(&index)])
                .explode(&[&value, &index], true);
            if let Some(trace) = capture {
                trace.forget_case(&value);
                trace.forget_case(&index);
                let (element_key, index_key) = trace.register_unwind(alias);
                self.frame = self.frame.with_columns_exprs(vec![
                    col(&value).alias(element_key),
                    col(&index).alias(index_key),
                ]);
            }
            if position.is_none() {
                self.frame = self.frame.drop(&[&index], true);
            }
        } else {
            self.frame = self.frame.explode(&[&value], true);
        }
        Ok(self)
    }

    fn with_expressions(
        mut self,
        columns: &[super::gql_ir::ExpressionItem],
        args: ExpressionInputs<'_>,
        capture: Option<&mut Capture>,
    ) -> Result<Self, MatchError> {
        if columns.is_empty() {
            return Err(MatchError::Invalid(
                "WITH needs at least one expression".into(),
            ));
        }
        // Resolve the whole projection before installing any aliases. A sibling
        // reads the old value even when this clause replaces its slot.
        let mut slots = HashMap::new();
        let mut next = self.variables.len();
        let mut expressions = Vec::with_capacity(columns.len());
        for column in columns {
            let alias = &column.alias;
            if alias.is_empty() || slots.contains_key(alias) || self.bindings.contains_key(alias) {
                return Err(MatchError::Invalid(
                    "WITH aliases must be nonempty, unique and distinct from entity or record bindings".into(),
                ));
            }
            let key = self.variables.get(alias).cloned().unwrap_or_else(|| {
                let key = format!("__fq_with_{next}");
                next += 1;
                key
            });
            expressions.push(self.expression(&column.expression, args)?.alias(&key));
            slots.insert(alias.clone(), key);
        }
        if let Some(trace) = capture {
            trace.capture_with_cases(&mut expressions);
        }
        self.frame = self.frame.with_columns_exprs(expressions);
        self.frame.collect_schema()?;
        self.variables.extend(slots);
        Ok(self)
    }

    fn aggregate(
        self,
        keys: &[super::gql_ir::ExpressionItem],
        aggregates: &[super::gql_ir::AggregateItem],
        args: ExpressionInputs<'_>,
        capture: Option<&mut Capture>,
        parent: Option<&BoundFrame>,
    ) -> Result<GDSLazyFrame, MatchError> {
        use super::gql_ir::Reducer;
        use crate::collections::dataframe::{lit, pl::NULL, when};
        if keys.is_empty() && aggregates.is_empty() {
            return Err(MatchError::Invalid(
                "grouping requires a key or reducer".into(),
            ));
        }
        // Project before reducing: even a literal must have one value per match.
        // Resolve all expressions together so aliases cannot mask source fields.
        let mut seen = std::collections::HashSet::new();
        let mut values = Vec::new();
        for item in keys.iter().chain(aggregates.iter().map(|a| &a.input)) {
            if parent.is_some() && matches!(item.alias.as_str(), PARENT_ROW | "__fq_present") {
                return Err(MatchError::Invalid("reserved local aggregate alias".into()));
            }
            if item.alias.is_empty() || !seen.insert(&item.alias) {
                return Err(MatchError::Invalid(
                    "aggregate aliases must be nonempty and unique".into(),
                ));
            }
            values.push(self.expression(&item.expression, args)?.alias(&item.alias));
        }
        let mut frame = self.frame.with_columns_exprs(values);
        // A global reduction produces a row even for an empty invocation.
        // Seed missing invocations, excluding the placeholder from every
        // reducer and every snapshot (real null inputs still count as rows).
        let seed = parent.filter(|_| keys.is_empty());
        if let Some(outer) = seed {
            let domain = outer
                .frame
                .clone()
                .select_exprs(vec![col(CALL_ROW).alias(PARENT_ROW)]);
            // Keep matching rows in traversal order for COLLECT and its inputs.
            let mut join = JoinArgs::new(JoinType::Left);
            join.maintain_order = crate::collections::dataframe::pl::MaintainOrderJoin::LeftRight;
            frame = domain.join(
                frame.with_columns_exprs(vec![lit(true).alias("__fq_present")]),
                vec![col(PARENT_ROW)],
                vec![col(PARENT_ROW)],
                join,
            );
        }
        let operand = |name: &str| {
            if seed.is_some() {
                col(name).filter(col("__fq_present").is_not_null())
            } else {
                col(name)
            }
        };
        let mut reductions = Vec::new();
        for item in aggregates {
            let name = &item.input.alias;
            let value = operand(name);
            let result = match item.reducer {
                Reducer::Count => value.count(),
                Reducer::CountDistinct => value.drop_nulls().n_unique(),
                Reducer::Sum | Reducer::Avg => {
                    // FQ avg counts every input, including null positions.
                    let sum = when(value.clone().count().gt(lit(0u32)))
                        .then(value.clone().sum())
                        .otherwise(lit(NULL));
                    if item.reducer == Reducer::Avg {
                        sum.cast(crate::collections::dataframe::pl::DataType::Float64) / value.len()
                    } else {
                        sum
                    }
                }
                Reducer::Min => value.min(),
                Reducer::Max => value.max(),
                Reducer::Collect => value.drop_nulls().implode(true),
                Reducer::CollectDistinct => value.drop_nulls().unique_stable().implode(true),
            };
            reductions.push(result.alias(name));
        }
        if let Some(capture) = capture {
            reductions.extend(
                capture
                    .hidden
                    .iter()
                    .map(|key| operand(key).implode(true).alias(key)),
            );
            capture.begin_group();
            // A DISTINCT projection is a group with keys alone. Retain the
            // duplicate key values in input order, just like reducer operands.
            let mut snapshot = |alias: &str| {
                let key = capture.register_input(alias);
                reductions.push(operand(alias).implode(true).alias(key));
            };
            if aggregates.is_empty() {
                for key in keys {
                    snapshot(&key.alias);
                }
            } else {
                for item in aggregates {
                    snapshot(&item.input.alias);
                }
            }
        }
        let mut by: Vec<_> = keys.iter().map(|k| col(&k.alias)).collect();
        if parent.is_some() {
            by.push(col(PARENT_ROW));
        }
        let mut result = if by.is_empty() {
            frame.select_exprs(reductions)
        } else {
            frame.group_by(by, true).agg(reductions)
        };
        result.collect_schema()?;
        Ok(result)
    }

    /// Filter a half-open interval of positions within each invocation.
    /// The caller index is non-null, so its cumulative count is one-based.
    fn local_page(mut self, start: u32, end: u32) -> Result<Self, MatchError> {
        use crate::collections::dataframe::lit;
        if start >= end {
            self.frame = self.frame.limit(0);
        } else {
            let position = col(PARENT_ROW).cum_count(false).over([col(PARENT_ROW)])?;
            let keep = match (start, end) {
                (0, u32::MAX) => return Ok(self),
                (0, _) => position.lt_eq(lit(end)),
                (_, u32::MAX) => position.gt(lit(start)),
                _ => position
                    .clone()
                    .gt(lit(start))
                    .and(position.lt_eq(lit(end))),
            };
            self.frame = self.frame.filter(keep);
        }
        Ok(self)
    }

    fn modify(
        mut self,
        modifier: &RowModifier,
        args: ExpressionInputs<'_>,
    ) -> Result<Self, MatchError> {
        use crate::collections::dataframe::pl::{IdxSize, SortMultipleOptions};
        self.frame = match modifier {
            RowModifier::Skip(n) => self.frame.slice(i64::from(*n), IdxSize::MAX),
            RowModifier::Limit(n) => self.frame.limit(*n),
            RowModifier::OrderBy(keys) => {
                if keys.is_empty() {
                    return Err(MatchError::Invalid("ORDER BY requires a key".into()));
                }
                let expressions = keys
                    .iter()
                    .map(|k| self.expression(&k.expression, args))
                    .collect::<Result<Vec<_>, _>>()?;
                // FQ compares null below every non-null value, then reverses
                // the comparison for DESC. Preserve input order for equal keys.
                let descending = keys.iter().map(|k| k.descending);
                let options = SortMultipleOptions::default()
                    .with_order_descending_multi(descending.clone())
                    .with_nulls_last_multi(descending)
                    .with_maintain_order(true);
                self.frame.sort_by_exprs(expressions, options)
            }
        };
        Ok(self)
    }

    fn binding(&self, variable: &str) -> Result<&(String, BindingKind), MatchError> {
        self.bindings
            .get(variable)
            .ok_or_else(|| MatchError::Invalid(format!("unbound variable `{variable}`")))
    }

    fn property(&self, property: &super::gql_ir::Property) -> Result<GDSExpr, MatchError> {
        let (prefix, _) = self.binding(&property.variable)?;
        Ok(col(&field(prefix, &property.name)))
    }

    fn project(
        mut self,
        columns: Vec<(String, GDSExpr)>,
        mut capture: Option<&mut Capture>,
        modifiers: &[&RowModifier],
        args: ExpressionInputs<'_>,
    ) -> Result<GDSLazyFrame, MatchError> {
        if columns.is_empty() {
            return Err(MatchError::Invalid(
                "RETURN needs at least one column".into(),
            ));
        }
        let mut aliases = std::collections::HashSet::new();
        let mut values = Vec::with_capacity(columns.len());
        let mut projected = Vec::with_capacity(columns.len());
        for (i, (alias, expression)) in columns.into_iter().enumerate() {
            if alias.is_empty() || !aliases.insert(alias.clone()) {
                return Err(MatchError::Invalid(
                    "RETURN aliases must be nonempty and unique".into(),
                ));
            }
            // Keep projected aliases and input properties independently
            // addressable until ORDER BY has consumed both scopes.
            let slot = format!("__fq_return_{i}");
            if let Some(trace) = capture.as_deref_mut() {
                trace.capture_return_case(&alias, &expression, &mut values);
            }
            values.push(expression.alias(&slot));
            projected.push(col(&slot).alias(&alias));
            self.variables.insert(alias, slot);
        }
        if let Some(trace) = capture {
            projected.extend(trace.hidden.iter().map(|name| col(name)));
        }
        // Broadcast even literal-only projections over the matched rows.
        self.frame = self.frame.with_columns_exprs(values);
        for modifier in modifiers {
            self = self.modify(modifier, args)?;
        }
        let mut result = self.frame.select_exprs(projected);
        result.collect_schema()?;
        Ok(result)
    }
}

impl AstNode {
    /// Lower a result projection over the supported internal graph operations.
    pub fn lower(&self, graph: &KnowledgeGraph) -> Result<GDSLazyFrame, MatchError> {
        self.lower_sources(&graph.sources())
    }

    /// Lower against one graph's lazy Node and Link definitions without collecting.
    pub fn lower_sources(&self, sources: &GraphSources) -> Result<GDSLazyFrame, MatchError> {
        crate::collections::dataset::link::component::Link::match_pattern(self, sources)
            .map(|link| link.into_lazyframe())
    }

    fn lower_bindings(
        &self,
        graph: &GraphSources,
        args: ExpressionInputs<'_>,
        records: LoadFrames<'_>,
        scope: Option<(&BoundFrame, &BranchNames)>,
        mut capture: Option<&mut Capture>,
    ) -> Result<BoundFrame, MatchError> {
        match self {
            Self::OuterRow => {
                let (outer, names) = scope.ok_or_else(|| {
                    MatchError::Invalid("local UNWIND requires an enclosing query".into())
                })?;
                BoundFrame::outer_row(outer, names)
            }
            Self::LoadBinding { variable, .. } | Self::LoadFile { variable, .. } => {
                if variable.is_empty() {
                    return Err(MatchError::Invalid(
                        "LOAD requires a named row variable".into(),
                    ));
                }
                let frame = match self {
                    Self::LoadFile { .. } => records.file.ok_or_else(|| {
                        MatchError::Invalid("LOAD requires a matching Runner source".into())
                    })?,
                    Self::LoadBinding { name, .. } => records
                        .bindings
                        .and_then(|frames| frames.get(name))
                        .ok_or_else(|| {
                            MatchError::Invalid(format!(
                                "Binding '{name}' is not defined as records"
                            ))
                        })?,
                    _ => unreachable!(),
                };
                let prefix = "load".to_owned();
                let mut frame = renamed(frame.lazy(), &prefix)?;
                if capture.is_some() {
                    frame = frame.with_row_index(LOAD_INDEX, None);
                }
                Ok(BoundFrame {
                    frame,
                    variables: HashMap::new(),
                    bindings: HashMap::from([(variable.clone(), (prefix, BindingKind::Record))]),
                })
            }
            Self::LoadEach {
                input,
                parts,
                format,
                variable,
            } => {
                if scope.is_some()
                    || std::iter::successors(Some(input.as_ref()), |node| node.children().next())
                        .any(|node| matches!(node, Self::AggregatedWith { .. }))
                {
                    return Err(MatchError::Invalid(
                        "row-driven LOAD requires an ungrouped outer input".into(),
                    ));
                }
                let Some((signal, fields)) = records
                    .signal
                    .zip(records.file_fields.and_then(|m| m.get(variable)))
                else {
                    return Err(MatchError::Invalid(
                        "row-driven LOAD requires a Runner".into(),
                    ));
                };
                let mut bound =
                    input.lower_bindings(graph, args, records, scope, capture.as_deref_mut())?;
                if variable.is_empty()
                    || bound.bindings.contains_key(variable)
                    || bound.variables.contains_key(variable)
                    || parts.is_empty()
                {
                    return Err(MatchError::Invalid(
                        "row-driven LOAD requires a path and a fresh nonempty variable".into(),
                    ));
                }
                let prefix = format!("file{}", bound.bindings.len());
                let parts = parts
                    .iter()
                    .map(|part| bound.expression(part, args))
                    .collect::<Result<Vec<_>, _>>()?;
                bound.frame = super::compute::file_load::expand(
                    bound.frame,
                    parts,
                    *format,
                    &prefix,
                    fields,
                    signal,
                    capture.is_some(),
                )?;
                bound
                    .bindings
                    .insert(variable.clone(), (prefix, BindingKind::Record));
                Ok(bound)
            }
            Self::Match { start, links } => {
                let matched = lower_pattern(graph, start, links, records.hop_links)?;
                match scope {
                    Some((outer, branch)) => matched.inherit(outer, branch),
                    None => Ok(matched),
                }
            }
            Self::OptionalLink {
                input,
                source,
                target,
                variable,
                kind,
            } => {
                let mut bound = input.lower_bindings(graph, args, records, scope, capture)?;
                if bound.bindings.contains_key(variable) || bound.variables.contains_key(variable) {
                    return Err(MatchError::Invalid(format!(
                        "optional Link variable `{variable}` must be fresh"
                    )));
                }
                let inputs = bound.frame.collect_schema()?;
                let (left, left_is_node) = bound.binding(source)?;
                let (right, right_is_node) = bound.binding(target)?;
                if *left_is_node != BindingKind::Node || *right_is_node != BindingKind::Node {
                    return Err(MatchError::Invalid(
                        "optional endpoints must name nodes".into(),
                    ));
                }
                let prefix = format!("o{}", bound.bindings.len());
                let mut candidates = link_frame(graph.links.scan(), kind.as_deref(), &prefix)?;
                let links = candidates.collect_schema()?;
                let mut left_keys = vec![col(&field(left, "id")), col(&field(right, "id"))];
                let mut right_keys = vec![
                    col(&field(&prefix, "source")),
                    col(&field(&prefix, "target")),
                ];
                // Namespace belongs in the join. Filtering afterwards would
                // discard an input whose only candidates are in other graphs.
                for (node, side) in [(left, "_leftGraph"), (right, "_rightGraph")] {
                    let actual =
                        super::source_access::namespace_expr(&inputs, &format!("{node}_"), None);
                    let endpoint = super::source_access::namespace_expr(
                        &links,
                        &format!("{prefix}_"),
                        Some(side),
                    );
                    if actual.is_none() && endpoint.is_none() {
                        continue;
                    }
                    let a = actual.unwrap_or_else(|| lit("virtual"));
                    let b = endpoint.unwrap_or_else(|| lit("virtual"));
                    // A self-loop can use the same graph key on both ends.
                    if left_keys.last() != Some(&a) || right_keys.last() != Some(&b) {
                        left_keys.push(a);
                        right_keys.push(b);
                    }
                }
                let mut args = JoinArgs::new(JoinType::Left);
                args.coalesce = JoinCoalesce::KeepColumns;
                args.maintain_order =
                    crate::collections::dataframe::pl::MaintainOrderJoin::LeftRight;
                bound.frame = bound.frame.join(candidates, left_keys, right_keys, args);
                bound
                    .bindings
                    .insert(variable.clone(), (prefix, BindingKind::Link));
                Ok(bound)
            }
            Self::IsNull {
                input,
                variable,
                negated,
            } => {
                let mut bound = input.lower_bindings(graph, args, records, scope, capture)?;
                let (prefix, kind) = bound.binding(variable)?;
                if *kind == BindingKind::Record {
                    return Err(MatchError::Invalid(
                        "binding IS NULL currently requires a graph entity".into(),
                    ));
                }
                let id = col(&field(prefix, "id"));
                let predicate = if *negated {
                    id.is_not_null()
                } else {
                    id.is_null()
                };
                bound.frame = bound.frame.filter(predicate);
                Ok(bound)
            }
            Self::ArgumentEquals {
                input,
                property,
                argument,
            } => {
                let mut bound = input.lower_bindings(graph, args, records, scope, capture)?;
                let value = args
                    .args
                    .and_then(|args| args.get(argument))
                    .ok_or_else(|| {
                        MatchError::Invalid(format!("missing statement argument `{argument}`"))
                    })?;
                let (prefix, _) = bound.binding(&property.variable)?;
                let name = field(prefix, &property.name);
                let predicate = crate::collections::dataset::node::object::property_equality(
                    &mut bound.frame,
                    &name,
                    &value.expression(),
                )?;
                bound.frame = bound.frame.filter(predicate);
                Ok(bound)
            }
            Self::AggregatedWith {
                input,
                keys,
                aggregates,
            } => {
                let mut bound =
                    input.lower_bindings(graph, args, records, scope, capture.as_deref_mut())?;
                if let Some(trace) = capture.as_deref_mut() {
                    bound.frame = trace.prepare(self, bound.frame, &bound.bindings)?;
                }
                let frame = bound.aggregate(
                    keys,
                    aggregates,
                    args,
                    capture.as_deref_mut(),
                    scope.map(|(parent, _)| parent),
                )?;
                // Keep the public aliases separate from physical slots. Scalar
                // WITH can now rebind a key without changing its captured value.
                let mut variables = HashMap::new();
                let mut projection = Vec::new();
                if scope.is_some() {
                    projection.push(col(PARENT_ROW));
                }
                if let Some(trace) = capture.as_deref() {
                    projection.extend(trace.hidden.iter().map(|key| col(key)));
                }
                for item in keys.iter().chain(aggregates.iter().map(|a| &a.input)) {
                    let slot = format!("__fq_with_{}", variables.len());
                    projection.push(col(&item.alias).alias(&slot));
                    variables.insert(item.alias.clone(), slot);
                    if let Some(trace) = capture.as_deref_mut() {
                        projection.push(col(&item.alias).alias(trace.register_value(&item.alias)));
                    }
                }
                Ok(BoundFrame {
                    frame: frame.select_exprs(projection),
                    variables,
                    bindings: HashMap::new(),
                })
            }
            Self::Unwind {
                input,
                items,
                position,
            } => input
                .lower_bindings(graph, args, records, scope, capture.as_deref_mut())?
                .unwind(items, position.as_deref(), args, capture),
            Self::With { input, columns } => {
                let mut bound = input
                    .lower_bindings(graph, args, records, scope, capture.as_deref_mut())?
                    .with_expressions(columns, args, capture.as_deref_mut())?;
                if let (Some(_), Some(trace)) = (scope, capture) {
                    let copies = trace.capture_local_with(columns, &bound.variables);
                    bound.frame = bound.frame.with_columns_exprs(copies);
                }
                Ok(bound)
            }
            Self::Modify {
                modifier: RowModifier::Skip(_) | RowModifier::Limit(_),
                ..
            } if scope.is_some() => {
                // Walk adjacent slices backwards to express the requested
                // interval in the input's coordinates. Emit one window even
                // for a long chain. A sort or filter starts a new interval.
                let (mut start, mut end) = (0u32, u32::MAX);
                let mut source = self;
                while let Self::Modify { input, modifier } = source {
                    match modifier {
                        RowModifier::Skip(n) => {
                            start = start.saturating_add(*n);
                            end = end.saturating_add(*n);
                        }
                        RowModifier::Limit(n) => end = end.min(*n),
                        RowModifier::OrderBy(_) => break,
                    }
                    source = input;
                }
                source
                    .lower_bindings(graph, args, records, scope, capture)?
                    .local_page(start, end)
            }
            // A stable sort also preserves the requested order within
            // each invocation, including ties and their witness columns.
            Self::Modify { input, modifier } => input
                .lower_bindings(graph, args, records, scope, capture)?
                .modify(modifier, args),
            Self::Exists { input, pattern, .. } | Self::Subquery { input, pattern, .. } => {
                let names = self.branch_names();
                let indexed = names.needs_index();
                let mut branches = vec![(self, pattern, names)];
                let mut source = input.as_ref();
                // Consecutive value subqueries preserve cardinality. Reuse one
                // indexed domain instead of copying every preceding join into
                // each sibling's plan. Stop at filters or unindexed branches.
                if indexed && matches!(self, Self::Subquery { .. }) {
                    while let Self::Subquery { input, pattern, .. } = source {
                        let names = source.branch_names();
                        if !names.needs_index() {
                            break;
                        }
                        branches.push((source, pattern, names));
                        source = input;
                    }
                }
                let mut bound =
                    source.lower_bindings(graph, args, records, scope, capture.as_deref_mut())?;
                if indexed {
                    bound.frame = bound.frame.with_row_index(CALL_ROW, None).cache();
                }
                let mut domain = bound.clone();
                while let Some((node, pattern, names)) = branches.pop() {
                    // An explicit read of a sibling result introduces a new
                    // dependency, while preserving the original row numbers.
                    if names.values.iter().chain(&names.graph).any(|name| {
                        !domain.variables.contains_key(name) && bound.variables.contains_key(name)
                    }) {
                        bound.frame = bound.frame.cache();
                        domain = bound.clone();
                    }
                    let mut root = pattern.as_ref();
                    let mut starts_with_unwind = false;
                    while let Self::Where { input, .. }
                    | Self::Modify { input, .. }
                    | Self::Unwind { input, .. }
                    | Self::With { input, .. }
                    | Self::AggregatedWith { input, .. }
                    | Self::Exists { input, .. }
                    | Self::Subquery { input, .. } = root
                    {
                        starts_with_unwind = matches!(root, Self::Unwind { .. });
                        root = input;
                    }
                    let local = starts_with_unwind && matches!(root, Self::OuterRow);
                    if !local && !matches!(root, Self::Match { links, .. } if !links.is_empty()) {
                        return Err(MatchError::Invalid(
                            "subquery requires a fixed-hop MATCH or local UNWIND".into(),
                        ));
                    }
                    let mut branch = capture.as_ref().map(|_| {
                        let mut child = Capture::default();
                        child.initialize(pattern);
                        child
                    });
                    let mut inner = pattern.lower_bindings(
                        graph,
                        args,
                        records,
                        Some((&domain, &names)),
                        branch.as_mut(),
                    )?;
                    let operation = match node {
                        Self::Exists { negated, .. } => Correlated::Filter(*negated),
                        Self::Subquery { value, alias, .. } => Correlated::Bind(value, alias),
                        _ => unreachable!(),
                    };
                    let snapshots =
                        if let (Some(parent), Some(mut child)) = (capture.as_deref_mut(), branch) {
                            use super::compute::SubqueryKind;
                            inner.frame = child.prepare(pattern, inner.frame, &inner.bindings)?;
                            let (alias, kind) = match operation {
                                Correlated::Filter(true) => (None, SubqueryKind::NotExists),
                                Correlated::Filter(false) => (None, SubqueryKind::Exists),
                                Correlated::Bind(value, alias) => (
                                    Some(alias),
                                    match value {
                                        SubqueryValue::Exists => SubqueryKind::Exists,
                                        SubqueryValue::Count => SubqueryKind::Count,
                                        SubqueryValue::Collect(_) => SubqueryKind::Collect,
                                    },
                                ),
                            };
                            parent.register_branch(child, alias, kind)
                        } else {
                            Vec::new()
                        };
                    bound =
                        bound.correlate(inner, operation, snapshots, !branches.is_empty(), args)?;
                }
                Ok(bound)
            }
            Self::Where { input, predicate } => {
                let mut bound = input.lower_bindings(graph, args, records, scope, capture)?;
                let predicate = bound.expression(predicate, args)?;
                let schema = bound
                    .frame
                    .clone()
                    .select_exprs(vec![predicate.clone().alias("__predicate")])
                    .collect_schema()?;
                if schema.get("__predicate")
                    != Some(&crate::collections::dataframe::pl::DataType::Boolean)
                {
                    return Err(MatchError::Invalid(
                        "WHERE requires a Boolean expression".into(),
                    ));
                }
                bound.frame = bound.frame.filter(predicate);
                Ok(bound)
            }
            Self::Aggregate { .. }
            | Self::Project { .. }
            | Self::Return { .. }
            | Self::ReturnExpressions { .. } => Err(MatchError::Invalid(
                "projection must be the final operation".into(),
            )),
        }
    }
}

/// The lowering implementation called by the Link Component. The public
/// execution path is Link -> Path -> Node, assembled by BaseFrame.
pub(crate) fn lower_query(
    tree: &AstNode,
    sources: &GraphSources,
) -> Result<GDSLazyFrame, MatchError> {
    lower_query_with_args(tree, sources, None)
}

pub(crate) fn lower_query_with_args(
    tree: &AstNode,
    sources: &GraphSources,
    args: Option<&SourceArguments>,
) -> Result<GDSLazyFrame, MatchError> {
    lower_query_with_bindings(tree, sources, args, None)
}

pub(crate) fn lower_query_with_bindings(
    tree: &AstNode,
    sources: &GraphSources,
    args: Option<&SourceArguments>,
    records: Option<&BindingFrames>,
) -> Result<GDSLazyFrame, MatchError> {
    lower_with_capture(
        tree,
        sources,
        ExpressionInputs {
            args,
            ..Default::default()
        },
        LoadFrames {
            bindings: records,
            ..Default::default()
        },
        None,
    )
}

pub(super) fn lower_with_capture(
    tree: &AstNode,
    sources: &GraphSources,
    args: ExpressionInputs<'_>,
    records: LoadFrames<'_>,
    capture: Option<&mut Capture>,
) -> Result<GDSLazyFrame, MatchError> {
    // A RETURN owns its trailing modifiers. Earlier modifiers run inline
    // before the next WITH, WHERE or aggregation.
    let mut projection = tree;
    let mut modifiers = Vec::new();
    while let AstNode::Modify { input, modifier } = projection {
        modifiers.push(modifier);
        projection = input;
    }
    modifiers.reverse();
    let input = match projection {
        AstNode::Aggregate { input, .. }
        | AstNode::Project { input, .. }
        | AstNode::Return { input, .. }
        | AstNode::ReturnExpressions { input, .. } => input,
        _ => {
            return Err(MatchError::Invalid(
                "a result projection is required".into(),
            ))
        }
    };
    let mut capture = capture;
    if let Some(trace) = capture.as_deref_mut() {
        trace.initialize(tree);
    }
    let mut bound = input.lower_bindings(sources, args, records, None, capture.as_deref_mut())?;
    if let Some(capture) = capture.as_deref_mut() {
        bound.frame = capture.prepare(tree, bound.frame, &bound.bindings)?;
    }
    let columns = match projection {
        AstNode::Aggregate {
            keys, aggregates, ..
        } => {
            let frame = bound.aggregate(keys, aggregates, args, capture, None)?;
            let variables = keys
                .iter()
                .chain(aggregates.iter().map(|a| &a.input))
                .map(|c| (c.alias.clone(), c.alias.clone()))
                .collect();
            let mut result = BoundFrame {
                frame,
                bindings: HashMap::new(),
                variables,
            };
            for modifier in modifiers {
                result = result.modify(modifier, args)?;
            }
            result.frame.collect_schema()?;
            return Ok(result.frame);
        }
        AstNode::Project { property, .. } => vec![(
            format!("{}.{}", property.variable, property.name),
            bound.property(property)?,
        )],
        AstNode::Return { columns, .. } => columns
            .iter()
            .map(|c| Ok((c.alias.clone(), bound.property(&c.property)?)))
            .collect::<Result<Vec<_>, MatchError>>()?,
        AstNode::ReturnExpressions { columns, .. } => columns
            .iter()
            .map(|c| Ok((c.alias.clone(), bound.expression(&c.expression, args)?)))
            .collect::<Result<Vec<_>, MatchError>>()?,
        _ => unreachable!("checked projection"),
    };
    bound.project(columns, capture, &modifiers, args)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::pl::{DataFrame, NamedFrom, Series};
    use crate::collections::dataframe::GDSDataFrame;
    use crate::collections::graphframe::gql::parse_match;

    fn table(columns: Vec<(&str, Vec<&str>)>) -> GDSDataFrame {
        GDSDataFrame::new(
            DataFrame::new(
                columns[0].1.len(),
                columns
                    .into_iter()
                    .map(|(name, values)| Series::new(name.into(), values).into())
                    .collect(),
            )
            .unwrap(),
        )
    }

    #[test]
    fn directory_prefixes_preserve_parallel_witnesses_and_replay() {
        use crate::collections::dataset::{
            base_frame::{compute::Runner, statement::Statement},
            dsl::functions::graph::{matching, node, outgoing},
        };
        let graph = KnowledgeGraph::new(
            table(vec![
                (
                    "id",
                    vec!["studio", "algorithms", "pageRank", "other", "wcc"],
                ),
                (
                    "label",
                    vec!["Application", "Plugin", "Method", "Plugin", "Method"],
                ),
                (
                    "name",
                    vec!["Studio", "Algorithms", "pageRank", "Other", "wcc"],
                ),
            ]),
            table(vec![
                ("id", vec!["a", "b", "c", "d", "skip", "e"]),
                (
                    "source",
                    vec![
                        "studio",
                        "studio",
                        "algorithms",
                        "other",
                        "algorithms",
                        "algorithms",
                    ],
                ),
                (
                    "target",
                    vec![
                        "algorithms",
                        "algorithms",
                        "pageRank",
                        "pageRank",
                        "pageRank",
                        "wcc",
                    ],
                ),
                ("kind", vec!["CONTAINS"; 6]),
                (
                    "_type",
                    vec![
                        "CONTAINS", "CONTAINS", "CONTAINS", "CONTAINS", "OTHER", "CONTAINS",
                    ],
                ),
            ]),
        )
        .unwrap();
        let start = node("s").with_label("Application");
        let mut hops = [
            outgoing("r", node("p").with_label("Plugin")).with_type("CONTAINS"),
            outgoing("t", node("m").with_label("Method")).with_type("CONTAINS"),
        ];
        assert!(graph.check_match_expansion(&start, &hops, 2).is_err());
        hops[1].target.set_property("name", lit("pageRank"));
        graph.check_match_expansion(&start, &hops, 2).unwrap();
        assert!(graph.check_match_expansion(&start, &hops, 1).is_err());
        let query = crate::gql_return!(matching(start, hops); r.id as first, t.id as second, m.id as method);
        let mut runner =
            Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
        runner.run().unwrap();
        let base = runner.base().unwrap();
        let witnesses: Vec<_> = runner
            .provenance()
            .iter()
            .map(|row| ["r", "t", "m"].map(|name| row.binding(name).unwrap().id.clone().unwrap()))
            .collect();
        assert_eq!(witnesses, [["a", "c", "pageRank"], ["b", "c", "pageRank"]]);
        assert_eq!(
            base.path().collect().unwrap().fingerprint(),
            base.node().fingerprint()
        );
    }

    fn names(graph: &KnowledgeGraph, query: &str) -> Vec<String> {
        let tree = AstNode::from(parse_match(query).unwrap());
        let lazy = tree.lower(graph).unwrap();
        assert!(lazy.plan().kinds().contains(&"Join"));
        let result = lazy.collect().unwrap();
        let mut values: Vec<_> = result.columns()[0]
            .str()
            .unwrap()
            .iter()
            .map(|name| name.unwrap().to_owned())
            .collect();
        values.sort();
        values
    }

    fn optional(input: AstNode, source: &str, target: &str, kind: Option<&str>) -> AstNode {
        AstNode::OptionalLink {
            input: Box::new(input),
            source: source.into(),
            target: target.into(),
            variable: "r".into(),
            kind: kind.map(str::to_owned),
        }
    }

    fn null_test(input: AstNode, negated: bool) -> AstNode {
        AstNode::IsNull {
            input: Box::new(input),
            variable: "r".into(),
            negated,
        }
    }

    fn project(input: AstNode, variable: &str, name: &str) -> AstNode {
        AstNode::Project {
            input: Box::new(input),
            property: super::super::gql_ir::Property {
                variable: variable.into(),
                name: name.into(),
            },
        }
    }

    fn values(graph: &KnowledgeGraph, tree: AstNode) -> Vec<Option<String>> {
        let result = tree.lower(graph).unwrap().collect().unwrap();
        let mut values: Vec<_> = result.columns()[0]
            .str()
            .unwrap()
            .iter()
            .map(|value| value.map(str::to_owned))
            .collect();
        values.sort();
        values
    }

    #[test]
    fn triadic_selection_lowers_into_polars_and_preserves_source_tables() {
        // Binary-tree-1 graph supplied alongside the openCypher scenario.
        let graph = KnowledgeGraph::new(
            table(vec![
                (
                    "id",
                    vec![
                        "a", "b1", "b2", "b3", "b4", "c11", "c12", "c21", "c22", "c31", "c32",
                        "c41", "c42",
                    ],
                ),
                (
                    "label",
                    vec![
                        "A", "X", "X", "X", "X", "X", "X", "X", "X", "X", "X", "X", "X",
                    ],
                ),
                (
                    "name",
                    vec![
                        "a", "b1", "b2", "b3", "b4", "c11", "c12", "c21", "c22", "c31", "c32",
                        "c41", "c42",
                    ],
                ),
            ]),
            table(vec![
                (
                    "id",
                    vec![
                        "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14",
                        "15", "16",
                    ],
                ),
                (
                    "source",
                    vec![
                        "a", "a", "a", "a", "b1", "b1", "b2", "b2", "b3", "b3", "b4", "b4", "b1",
                        "b2", "b3", "b4",
                    ],
                ),
                (
                    "target",
                    vec![
                        "b1", "b2", "b3", "b4", "c11", "c12", "c21", "c22", "c31", "c32", "c41",
                        "c42", "b2", "b3", "b4", "b1",
                    ],
                ),
                (
                    "kind",
                    vec![
                        "KNOWS", "KNOWS", "FOLLOWS", "FOLLOWS", "FRIEND", "FRIEND", "FRIEND",
                        "FRIEND", "FRIEND", "FRIEND", "FRIEND", "FRIEND", "FRIEND", "FRIEND",
                        "FRIEND", "FRIEND",
                    ],
                ),
            ]),
        )
        .unwrap();
        let before = (graph.nodes().fingerprint(), graph.links().fingerprint());
        let q = parse_match("MATCH (a:A)-[:KNOWS]->(b)-->(c) RETURN c.name").unwrap();
        let matched = AstNode::Match {
            start: q.start,
            links: q.links,
        };
        let opt = optional(matched, "a", "c", Some("KNOWS"));
        // openCypher TriadicSelection1 scenario 2; the optional binding is
        // a separate clause, so it may reuse a Link from the earlier MATCH.
        assert_eq!(
            values(&graph, project(null_test(opt.clone(), false), "c", "name")),
            ["b3", "c11", "c12", "c21", "c22"].map(|v| Some(v.to_owned()))
        );
        assert_eq!(
            values(&graph, project(null_test(opt, true), "c", "name")),
            [Some("b2".to_owned())]
        );
        assert_eq!(
            names(&graph, "MATCH (a:A)-[:KNOWS]->(b)-->(c) RETURN c.name"),
            ["b2", "b3", "c11", "c12", "c21", "c22"]
        );
        assert_eq!(
            before,
            (graph.nodes().fingerprint(), graph.links().fingerprint())
        );
    }

    #[test]
    fn optional_preserves_input_multiplicity_and_null_extends_only_the_new_binding() {
        let graph = KnowledgeGraph::new(
            table(vec![
                ("id", vec!["a", "b1", "b2", "c"]),
                ("name", vec!["Ada", "B1", "B2", "Cat"]),
            ]),
            table(vec![
                ("id", vec!["ab1", "ab2", "b1c", "b2c", "ac1", "ac2"]),
                ("source", vec!["a", "a", "b1", "b2", "a", "a"]),
                ("target", vec!["b1", "b2", "c", "c", "c", "c"]),
                (
                    "kind",
                    vec!["FIRST", "FIRST", "SECOND", "SECOND", "OPT", "OPT"],
                ),
            ]),
        )
        .unwrap();
        let q = parse_match("MATCH (a)-[:FIRST]->(b)-[:SECOND]->(c) RETURN c.name").unwrap();
        let matched = AstNode::Match {
            start: q.start,
            links: q.links,
        };
        let hit = optional(matched.clone(), "a", "c", Some("OPT"));
        assert_eq!(
            values(&graph, project(hit, "r", "id")),
            ["ac1", "ac1", "ac2", "ac2"].map(|v| Some(v.to_owned()))
        );
        let miss = optional(matched.clone(), "a", "c", Some("MISSING"));
        assert_eq!(
            values(&graph, project(miss.clone(), "r", "id")),
            [None, None]
        );
        assert_eq!(
            values(&graph, project(miss, "c", "name")),
            [Some("Cat".into()), Some("Cat".into())]
        );
        let reverse = optional(matched.clone(), "c", "a", None);
        assert_eq!(values(&graph, project(reverse, "r", "id")), [None, None]);
        let invalid = optional(matched, "unknown", "c", None);
        assert!(matches!(
            project(invalid, "r", "id").lower(&graph),
            Err(MatchError::Invalid(_))
        ));
    }

    #[test]
    fn match_retains_parallel_links_and_node_reuse_but_refuses_link_reuse() {
        let graph = KnowledgeGraph::new(
            table(vec![("id", vec!["a", "b"]), ("name", vec!["Ada", "Ben"])]),
            table(vec![
                ("id", vec!["ab1", "ab2", "ba", "aa"]),
                ("source", vec!["a", "a", "b", "a"]),
                ("target", vec!["b", "b", "a", "a"]),
            ]),
        )
        .unwrap();
        // A self-link cannot be used twice; each ab Link can pair with ba.
        assert_eq!(
            names(&graph, "MATCH (a)-->(b)-->(a) RETURN a.name"),
            ["Ada", "Ada", "Ben", "Ben"]
        );
        assert_eq!(
            names(&graph, "MATCH (a)-[r]->(b) RETURN r.id"),
            ["aa", "ab1", "ab2", "ba"]
        );
        let bad = parse_match("MATCH (a)-[r]->(b)-[r]->(c) RETURN c.name").unwrap();
        assert!(matches!(bad.lower(&graph), Err(MatchError::Invalid(_))));
        let missing = parse_match("MATCH (a)-->(b) RETURN b.missing").unwrap();
        assert!(matches!(
            missing.lower(&graph),
            Err(MatchError::DataFrame(_))
        ));
    }
}
