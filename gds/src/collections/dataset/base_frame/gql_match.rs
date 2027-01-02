//! Fixed and variable-length MATCH lowered to Polars joins, predicates and projection.
//! Registered Link type metadata takes precedence over the flat `kind` column.
//! It is a deliberately small internal operation, not full Cypher/GQL semantics.

mod path;
mod range;
mod unbounded;

use crate::collections::dataset::link::object::LinkObject;
use std::collections::{HashMap, HashSet};

use super::bindings::BindingFrames;
use super::compute::provenance::{Capture, LOAD_INDEX};
use super::gql_expression::ExpressionInputs;
use super::gql_ir::{
    AstNode, BindingKind, BranchNames, Direction, LinkPattern, MatchBoundary, MatchQuery,
    NodePattern, RowModifier, SubqueryValue,
};
use super::graph_source::GraphSources;
use super::kg::KnowledgeGraph;
use super::source_provider::SourceArguments;
use crate::collections::dataframe::pl::{JoinArgs, JoinCoalesce, PolarsError};
use crate::collections::dataframe::{
    col, concat_list, lit, when, GDSDataFrame, GDSExpr, GDSLazyFrame, JoinType,
};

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

pub(super) fn reverse_key(prefix: &str) -> String {
    format!("__fq_reverse_{prefix}")
}

// Keep traversal separate from the stored record. The same orientation
// selects both the ID and namespace at each end.
fn orient(
    prefix: &str,
    direction: Option<Direction>,
    left: GDSExpr,
    right: GDSExpr,
) -> [GDSExpr; 2] {
    match direction {
        Some(Direction::Outgoing) => [left, right],
        Some(Direction::Incoming) => [right, left],
        None => {
            let reverse = col(&reverse_key(prefix));
            [
                when(reverse.clone())
                    .then(right.clone())
                    .otherwise(left.clone()),
                when(reverse).then(left).otherwise(right),
            ]
        }
    }
}

fn traversal(
    mut links: GDSLazyFrame,
    prefix: &str,
    direction: Option<Direction>,
) -> Result<(GDSLazyFrame, String, String), MatchError> {
    if let Some(d) = direction {
        return Ok((
            links,
            field(prefix, d.anchor_column()),
            field(prefix, d.next_column()),
        ));
    }
    let schema = links.collect_schema()?;
    let graph = |side| {
        super::source_access::namespace_expr(&schema, &format!("{prefix}_"), Some(side))
            .unwrap_or_else(|| lit("virtual"))
    };
    let left = col(&field(prefix, "source"));
    let right = col(&field(prefix, "target"));
    let distinct = left
        .clone()
        .neq(right.clone())
        .or(graph("_leftGraph").neq(graph("_rightGraph")));
    // Explode in Link order. A self-loop has only one orientation.
    let key = reverse_key(prefix);
    let orientations = concat_list(&[
        lit(false),
        when(distinct)
            .then(lit(true))
            .otherwise(lit(crate::collections::dataframe::pl::NULL)),
    ])?
    .list()
    .drop_nulls();
    let [start, end] = orient(prefix, direction, left, right);
    let from = format!("__fq_from_{prefix}");
    let to = format!("__fq_to_{prefix}");
    let links = links
        .with_columns_exprs(vec![orientations.alias(&key)])
        .explode(&[&key], true)
        .with_columns_exprs(vec![start.alias(&from), end.alias(&to)]);
    Ok((links, from, to))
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

/// Physical slots increase across patterns, even for anonymous Links.
/// Only the lower bound of the uniqueness check resets at a new MATCH.
#[derive(Clone, Copy, Default)]
struct MatchSlots {
    nodes: usize,
    links: usize,
    clause_start: usize,
}

#[derive(Clone)]
struct BoundFrame {
    slots: MatchSlots,
    frame: GDSLazyFrame,
    bindings: HashMap<String, (String, BindingKind)>,
    // A projected property can still cite an omitted entity in its trace.
    // Keep its physical slot but remove the name from lexical lookup.
    hidden_bindings: HashSet<String>,
    // Physical slots are disjoint from graph properties and provenance copies.
    variables: HashMap<String, String>,
    path_values: HashMap<String, path::PathValue>,
    // Physical Link prefix -> matched Nodes, independent of alias scope.
    link_ends: HashMap<String, path::LinkEnds>,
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
    /// Bound each traversal on a validated, materialized graph before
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
            let links = link_frame(graph.links.scan(), hop.label.as_deref(), "l0")?;
            let (links, from, to) = traversal(links, "l0", hop.direction)?;
            let edges = links.select_exprs(vec![col(&from), col(&to)]).collect()?;
            let sources = edges.column(&from)?.str()?;
            let targets = edges.column(&to)?.str()?;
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
    slots: MatchSlots,
    ordered: bool,
) -> Result<BoundFrame, MatchError> {
    let mut bindings = HashMap::new();
    let mut link_ends = HashMap::new();
    let first = format!("n{}", slots.nodes);
    let mut frame = node_frame(graph, start, &first)?;
    if ordered {
        frame = frame.with_row_index(&range::order_key(0), None);
    }
    bindings.insert(start.variable.clone(), (first, BindingKind::Node));
    for (i, link) in links.iter().enumerate() {
        let anchor = format!("n{}", slots.nodes + i);
        let lp = format!("l{}", slots.links + i);
        let np = format!("n{}", slots.nodes + i + 1);
        if let Some(variable) = &link.variable {
            link_ends.insert(
                lp.clone(),
                path::LinkEnds::Joined {
                    from: anchor.clone(),
                    to: np.clone(),
                    direction: link.direction,
                },
            );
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
            hop_links[slots.links + i].clone()
        };
        let links = link_frame(source, link.label.as_deref(), &lp)?;
        let (mut links, from, to) = traversal(links, &lp, link.direction)?;
        if ordered {
            links = links.with_row_index(&range::order_key(i + 1), None);
        }
        let nodes = node_frame(graph, &link.target, &np)?;
        let attach = |prefixes, edges| join(prefixes, edges, field(&anchor, "id"), from.clone());
        let reach = |edges, nodes| join(edges, nodes, to.clone(), field(&np, "id"));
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
        let left = namespace(&lp, Some("_leftGraph"));
        let right = namespace(&lp, Some("_rightGraph"));
        if left.is_some()
            || right.is_some()
            || namespace(&anchor, None).is_some()
            || namespace(&np, None).is_some()
        {
            let default = || lit("virtual");
            let endpoints = orient(
                &lp,
                link.direction,
                left.unwrap_or_else(default),
                right.unwrap_or_else(default),
            );
            for (node, endpoint) in [&anchor, &np].into_iter().zip(endpoints) {
                frame = frame.filter(namespace(node, None).unwrap_or_else(default).eq(endpoint));
            }
        }
        if link.direction.is_none() {
            frame = frame.drop(&[&from, &to], true);
        }
        for previous in slots.links..slots.links + i {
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
        link_ends,
        hidden_bindings: Default::default(),
        path_values: Default::default(),
        slots: MatchSlots {
            nodes: slots.nodes + 1 + links.len(),
            links: slots.links + links.len(),
            ..slots
        },
        frame,
        bindings,
        variables: HashMap::new(),
    })
}

// The ID stays first so an OPTIONAL miss remains distinguishable from a
// matching record with a null namespace. Both plans read the same sources.
fn correlation_keys(
    schema: &crate::collections::dataframe::pl::SchemaRef,
    slot: &str,
    kind: BindingKind,
) -> Vec<GDSExpr> {
    let prefix = format!("{slot}_");
    let mut keys = vec![col(&field(slot, "id"))];
    match kind {
        BindingKind::Node => {
            keys.extend(super::source_access::namespace_expr(schema, &prefix, None))
        }
        BindingKind::Link => {
            let [graph, ty, _] = LinkObject::identity_columns(schema, &prefix);
            if schema.contains(&field(slot, "_graph")) {
                keys.push(graph);
            }
            if LinkObject::kind_expr_at(schema, &prefix).is_some() {
                keys.push(ty);
            }
        }
        BindingKind::Record => {}
    }
    keys
}

enum Correlated<'a> {
    Filter(bool),
    Bind(&'a SubqueryValue, &'a str),
}

impl BoundFrame {
    /// Join pattern occurrences on every shared identity. A repeated Node
    /// constrains the row, while an unrelated pattern multiplies it.
    fn append_pattern(mut self, mut next: Self) -> Result<Self, MatchError> {
        let mut left = Vec::new();
        let mut right = Vec::new();
        let mut shared = Vec::new();
        self.link_ends.extend(next.link_ends);
        let mut names = next.bindings.into_iter().collect::<Vec<_>>();
        names.sort_by(|a, b| a.0.cmp(&b.0));
        for (name, (prefix, kind)) in names {
            if self.hidden_bindings.contains(&name) {
                return Err(MatchError::Invalid(format!(
                    "graph variable `{name}` was dropped by WITH; use a fresh name for this occurrence"
                )));
            }
            if self.variables.contains_key(&name) {
                return Err(MatchError::Invalid(format!(
                    "graph variable `{name}` conflicts with a value"
                )));
            }
            if let Some((old, previous_kind)) = self.bindings.get(&name) {
                if kind != *previous_kind {
                    return Err(MatchError::Invalid(format!(
                        "conflicting graph variable `{name}`"
                    )));
                }
                left.push(col(&field(old, "id")));
                right.push(col(&field(&prefix, "id")));
                shared.push((format!("{old}_"), format!("{prefix}_"), kind));
            } else {
                self.bindings.insert(name, (prefix, kind));
            }
        }
        // The Dataset build uses equijoins. A constant key gives disconnected
        // patterns the same left-to-right ordering as connected patterns.
        let product = left.is_empty();
        let keys = ["__fq_left_product", "__fq_right_product"];
        if product {
            self.frame = self
                .frame
                .with_columns_exprs(vec![lit(1i32).alias(keys[0])]);
            next.frame = next
                .frame
                .with_columns_exprs(vec![lit(1i32).alias(keys[1])]);
            left.push(col(keys[0]));
            right.push(col(keys[1]));
        }
        let mut args = JoinArgs::new(JoinType::Inner);
        args.coalesce = JoinCoalesce::KeepColumns;
        args.maintain_order = crate::collections::dataframe::pl::MaintainOrderJoin::LeftRight;
        let mut frame = self.frame.join(next.frame, left, right, args);
        if product {
            frame = frame.drop(&keys, true);
        }
        let schema = frame.collect_schema()?;
        for (old, new, kind) in shared {
            if kind == BindingKind::Link {
                frame = frame.filter(LinkObject::distinct_links(&schema, &old, &new).not());
            } else {
                let graph =
                    |prefix: &str| super::source_access::namespace_expr(&schema, prefix, None);
                if let (Some(a), Some(b)) = (graph(&old), graph(&new)) {
                    frame = frame.filter(a.eq(b));
                }
            }
        }
        for hop in self.slots.links..next.slots.links {
            for previous in next.slots.clause_start..self.slots.links {
                frame = frame.filter(unbounded::disjoint(&schema, hop, previous));
            }
        }
        self.frame = frame;
        self.slots = next.slots;
        Ok(self)
    }

    // A named Path or range Link list is a local value. Node and fixed
    // Link names instead refer to an existing binding when one is visible.
    fn check_comprehension_names(&self, pattern: &AstNode) -> Result<(), MatchError> {
        let check = |name: &str| {
            if name.is_empty()
                || self.bindings.contains_key(name)
                || self.variables.contains_key(name)
            {
                return Err(MatchError::Invalid(format!(
                    "comprehension value `{name}` must be fresh and nonempty"
                )));
            }
            Ok(())
        };
        let pattern = match pattern {
            AstNode::Where { input, .. } => input.as_ref(),
            other => other,
        };
        match pattern {
            AstNode::NamedPath { alias, .. } => check(alias),
            AstNode::MatchRanges {
                alias, segments, ..
            } => {
                check(alias)?;
                for segment in segments {
                    if let (Some(_), Some(name)) = (&segment.hops, &segment.link.variable) {
                        check(name)?;
                    }
                }
                Ok(())
            }
            AstNode::Match { .. } => Ok(()),
            _ => Err(MatchError::Invalid(
                "comprehension requires one Path".into(),
            )),
        }
    }

    // Unlike an EXISTS subquery, a scalar pattern cannot introduce a
    // named variable. Anonymous positions are local to this single Path.
    fn validate_pattern(&self, pattern: &AstNode) -> Result<(), MatchError> {
        let (start, links) = match pattern {
            AstNode::Match { start, links } if !links.is_empty() => {
                (start, links.iter().collect::<Vec<_>>())
            }
            AstNode::MatchRanges {
                start, segments, ..
            } if !segments.is_empty() => {
                if segments
                    .iter()
                    .any(|s| s.hops.is_some() && s.link.variable.is_some())
                {
                    return Err(MatchError::Invalid(
                        "scalar pattern ranges require anonymous Links".into(),
                    ));
                }
                (start, segments.iter().map(|s| &s.link).collect())
            }
            _ => {
                return Err(MatchError::Invalid(
                    "scalar pattern requires one Path with at least one Link".into(),
                ))
            }
        };
        let mut anchored = false;
        for node in std::iter::once(start).chain(links.iter().map(|l| &l.target)) {
            if super::gql_ir::pattern::anonymous(&node.variable) {
                if self.bindings.contains_key(&node.variable) {
                    return Err(MatchError::Invalid(
                        "anonymous Node conflicts with an outer binding".into(),
                    ));
                }
                continue;
            }
            if self.binding(&node.variable)?.1 != BindingKind::Node {
                return Err(MatchError::Invalid(format!(
                    "expected a bound Node: {}",
                    node.variable
                )));
            }
            anchored = true;
        }
        for name in links.iter().filter_map(|link| link.variable.as_deref()) {
            if self.binding(name)?.1 != BindingKind::Link {
                return Err(MatchError::Invalid(format!(
                    "expected a bound Link: {name}"
                )));
            }
        }
        if !anchored {
            return Err(MatchError::Invalid(
                "scalar pattern requires a bound Node".into(),
            ));
        }
        Ok(())
    }

    /// Project only the referenced enclosing bindings. Hidden provenance and
    /// the parent's own caller index must stay outside this branch.
    fn outer_row(outer: &BoundFrame, names: &BranchNames) -> Result<Self, MatchError> {
        let mut frame = outer.frame.clone();
        let columns = frame.columns()?;
        let mut projection = Vec::new();
        let mut bindings = HashMap::new();
        let mut link_ends = HashMap::new();
        for name in &names.graph {
            if let Some(binding) = outer.visible_binding(name) {
                let prefix = format!("{}_", binding.0);
                projection.extend(
                    columns
                        .iter()
                        .filter(|c| c.starts_with(&prefix))
                        .map(|c| col(c)),
                );
                if let Some(ends) = outer.link_ends.get(&binding.0) {
                    let projected = ends.project(
                        &frame.collect_schema()?,
                        &binding.0,
                        &binding.0,
                        &mut projection,
                    );
                    link_ends.insert(binding.0.clone(), projected);
                }
                bindings.insert(name.clone(), binding.clone());
            }
        }
        let variables = outer.project_invocation(names, &mut projection, 0)?;
        Ok(Self {
            hidden_bindings: Default::default(),
            link_ends,
            path_values: outer.inherited_paths(&variables),
            slots: MatchSlots::default(),
            frame: frame.select_exprs(projection),
            bindings,
            variables,
        })
    }

    fn inherited_paths(
        &self,
        variables: &HashMap<String, String>,
    ) -> HashMap<String, path::PathValue> {
        self.path_values
            .iter()
            .filter(|(name, _)| variables.contains_key(*name))
            .map(|(name, origin)| (name.clone(), origin.clone()))
            .collect()
    }

    // The caller index keeps nulls, lists and repeated identities separate.
    fn project_invocation(
        &self,
        names: &BranchNames,
        projection: &mut Vec<GDSExpr>,
        offset: usize,
    ) -> Result<HashMap<String, String>, MatchError> {
        projection.push(col(CALL_ROW).alias(PARENT_ROW));
        let mut variables = HashMap::new();
        for (i, name) in names.values.iter().enumerate() {
            let key = self
                .variables
                .get(name)
                .ok_or_else(|| MatchError::Invalid(format!("unbound WITH variable `{name}`")))?;
            let slot = format!("__fq_with_{}", offset + i);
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
            let Some((prefix, kind)) = outer.visible_binding(&name) else {
                continue;
            };
            if let Some((local, local_kind)) = self.bindings.get(&name) {
                if kind != local_kind {
                    return Err(MatchError::Invalid(format!(
                        "conflicting subquery binding `{name}`"
                    )));
                }
                shared.push((local.clone(), prefix, *kind));
            } else {
                inherited.push((name, prefix, *kind));
            }
        }
        // Restrict a comprehension to real input anchors before evaluating
        // its projection. An unrelated Node must not cause a conversion error.
        if inherited.is_empty()
            && !branch.needs_index()
            && (!branch.comprehension || shared.is_empty())
        {
            return Ok(self);
        }
        if shared.is_empty() && !branch.comprehension {
            return Err(MatchError::Invalid(
                "subquery MATCH requires a shared graph binding".into(),
            ));
        }
        let mut left = Vec::new();
        let mut right = Vec::new();
        let mut keys = Vec::new();
        let mut projection = Vec::new();
        let mut source = outer.frame.clone();
        if shared.is_empty() {
            // A local pattern can still read an outer expression, for
            // example a threshold from WITH. Keep each invocation separate.
            let key = "__fq_pattern_domain";
            self.frame = self.frame.with_columns_exprs(vec![lit(1i32).alias(key)]);
            left.push(col(key));
            right.push(col("__fq_pattern_input"));
            projection.push(lit(1i32).alias("__fq_pattern_input"));
        }
        let source_schema = source.collect_schema()?;
        let local_schema = self.frame.collect_schema()?;
        for (local, prefix, kind) in shared {
            left.extend(correlation_keys(&local_schema, &local, kind));
            for expr in correlation_keys(&source_schema, prefix, kind) {
                let key = format!("__fq_anchor_{}", keys.len());
                right.push(col(&key));
                projection.push(expr.alias(&key));
                keys.push(key);
            }
        }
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
            if let Some(ends) = outer.link_ends.get(prefix) {
                self.link_ends.insert(
                    slot.clone(),
                    ends.project(&source_schema, prefix, &slot, &mut projection),
                );
            }
            self.bindings.insert(name, (slot, kind));
        }
        let domain = if !branch.needs_index() {
            let subset: Vec<_> = keys.iter().map(String::as_str).collect();
            source
                .select_exprs(projection)
                .unique(Some(&subset), UniqueKeepStrategy::Any)
        } else {
            // Earlier patterns in this branch may already own Path slots.
            let inherited =
                outer.project_invocation(branch, &mut projection, self.variables.len())?;
            self.path_values.extend(outer.inherited_paths(&inherited));
            self.variables.extend(inherited);
            source.select_exprs(projection)
        };
        let mut join = JoinArgs::new(JoinType::Inner);
        join.maintain_order = MaintainOrderJoin::LeftRight;
        join.coalesce = JoinCoalesce::KeepColumns;
        // Link graph metadata may be null on both sides.
        join.nulls_equal = true;
        self.frame = self.frame.join(domain, left, right, join);
        Ok(self)
    }

    fn correlate(
        mut self,
        mut inner: BoundFrame,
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
        let scalar_pattern = matches!(
            operation,
            Correlated::Bind(SubqueryValue::PatternExists | SubqueryValue::PatternSize, _)
        );
        let outer_schema = self.frame.collect_schema()?;
        let inner_schema = inner.frame.collect_schema()?;
        let mut missing = None::<GDSExpr>;
        for alias in aliases {
            let Some((outer, kind)) = self.visible_binding(alias) else {
                continue;
            };
            let (prefix, _) = &inner.bindings[alias];
            if scalar_pattern {
                let absent = col(&field(outer, "id")).is_null();
                missing = Some(match missing {
                    Some(previous) => previous.or(absent),
                    None => absent,
                });
            }
            outer_keys.extend(correlation_keys(&outer_schema, outer, *kind));
            for expr in correlation_keys(&inner_schema, prefix, *kind) {
                let key = format!("__fq_exists_{}", inner_keys.len());
                inner_keys.push(col(&key));
                projection.push(expr.alias(key));
            }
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
        if inner_keys.is_empty()
            && matches!(
                operation,
                Correlated::Bind(SubqueryValue::Comprehension(_), _)
            )
        {
            // A wholly local pattern has the same list for every outer row.
            // Group it once, including when the pattern matches no rows.
            let key = "__fq_pattern_group";
            self.frame = self.frame.with_columns_exprs(vec![lit(1i32).alias(key)]);
            inner.frame = inner.frame.with_columns_exprs(vec![lit(1i32).alias(key)]);
            outer_keys.push(col(key));
            inner_keys.push(col("__fq_pattern_matches"));
            projection.push(col(key).alias("__fq_pattern_matches"));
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
            Correlated::Bind(
                SubqueryValue::Collect(expr) | SubqueryValue::Comprehension(expr),
                alias,
            ) => {
                let value = inner.expression(expr, args)?;
                // Only the projected list escapes the local pattern.
                if let Some(origin) = inner.path_origin(expr) {
                    self.path_values.insert(alias.to_owned(), origin.list());
                }
                let mut rows = inner.frame.with_columns_exprs(vec![value.alias(RESULT)]);
                let schema = rows.collect_schema()?;
                let dtype = schema.get(RESULT).expect("projected subquery column");
                let empty = Scalar::new_list(Series::new_empty(Default::default(), dtype));
                snapshots.push(col(RESULT).implode(true));
                let groups = rows.group_by(projection, true).agg(snapshots);
                (groups, col(RESULT).fill_null(lit(empty)))
            }
            Correlated::Bind(SubqueryValue::Count | SubqueryValue::PatternSize, _) => {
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
        // An unbound optional endpoint gives an unknown pattern value.
        // A present endpoint with no matching path gives false or zero.
        let result = match missing {
            Some(absent) => when(absent)
                .then(lit(crate::collections::dataframe::pl::NULL))
                .otherwise(result),
            None => result,
        };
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

    fn filter_where(
        mut self,
        predicate: &GDSExpr,
        args: ExpressionInputs<'_>,
    ) -> Result<Self, MatchError> {
        let predicate = self.expression(predicate, args)?;
        let schema = self
            .frame
            .clone()
            .select_exprs(vec![predicate.clone().alias("__predicate")])
            .collect_schema()?;
        if schema.get("__predicate") != Some(&crate::collections::dataframe::pl::DataType::Boolean)
        {
            return Err(MatchError::Invalid(
                "WHERE requires a Boolean expression".into(),
            ));
        }
        self.frame = self.frame.filter(predicate);
        // WHERE owns the trailing temporary slots. Drop them before the
        // next clause so no generated value can escape or shadow a name.
        let mut drop = Vec::new();
        self.variables.retain(|name, slot| {
            if super::gql_ir::pattern::temporary(name) {
                self.path_values.remove(name);
                drop.push(slot.clone());
                false
            } else {
                true
            }
        });
        if !drop.is_empty() {
            self.frame = self
                .frame
                .drop(&drop.iter().map(String::as_str).collect::<Vec<_>>(), true);
        }
        Ok(self)
    }

    fn expression(
        &self,
        expression: &GDSExpr,
        args: ExpressionInputs<'_>,
    ) -> Result<GDSExpr, MatchError> {
        // Resolve graph reads and equality while aliases and list binders
        // still carry their graph origin. Polars treats dtype probes as leaves.
        let resolved;
        let expression = if path::needs_resolution(expression) {
            resolved = self.entity_expressions(expression.clone(), args, &mut Vec::new())?;
            &resolved
        } else {
            expression
        };
        let mut schema = None;
        super::gql_expression::lower_row(
            expression,
            |variable, name| self.property_expr(variable, name),
            &self.variables,
            args,
            |alias, op| {
                if let Some((slot, kind)) = self.path_element(alias) {
                    return self.element_expression(slot, kind, op);
                }
                let (prefix, kind) = self.binding(alias)?;
                op.check(*kind)?;
                if op == super::gql_ir::EntityField::Id {
                    return Ok(col(&field(prefix, "id")));
                }
                let schema = match &schema {
                    Some(schema) => schema,
                    None => schema.insert(self.frame.clone().collect_schema()?),
                };
                if op == super::gql_ir::EntityField::Value && *kind == BindingKind::Link {
                    return self.link_value(schema, prefix);
                }
                if let Some(side) = op.endpoint() {
                    let ends = self.link_ends.get(prefix).ok_or_else(|| {
                        MatchError::Invalid(format!("missing endpoint bindings for Link `{alias}`"))
                    })?;
                    return Ok(ends.read(schema, prefix, side));
                }
                Ok(op.expression(schema, &format!("{prefix}_"), *kind)?)
            },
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
        let origin = self.path_origin(&items.expression);
        self.path_values.remove(alias);
        if let Some(name) = position {
            self.path_values.remove(name);
        }
        if let Some(element) = origin.and_then(path::PathValue::element) {
            self.path_values.insert(alias.to_owned(), element);
        }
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
        keep: Option<&[String]>,
        order: Option<&RowModifier>,
        args: ExpressionInputs<'_>,
        capture: Option<&mut Capture>,
    ) -> Result<Self, MatchError> {
        if columns.is_empty() && keep.is_none_or(|names| names.is_empty()) {
            return Err(MatchError::Invalid(
                "WITH needs at least one expression or binding".into(),
            ));
        }
        let retained = if let Some(names) = keep {
            let mut unique = HashSet::new();
            for name in names {
                self.binding(name)?;
                if !unique.insert(name) {
                    return Err(MatchError::Invalid(format!(
                        "duplicate WITH binding `{name}`"
                    )));
                }
            }
            Some(unique)
        } else {
            None
        };
        // Resolve the whole projection before installing any aliases. A sibling
        // reads the old value even when this clause replaces its slot.
        let mut slots = HashMap::new();
        let mut origins = HashMap::new();
        let mut next = if retained.is_some() {
            0
        } else {
            self.variables.len()
        };
        let mut expressions = Vec::with_capacity(columns.len());
        for column in columns {
            let alias = &column.alias;
            if alias.is_empty() || slots.contains_key(alias) || self.bindings.contains_key(alias) {
                return Err(MatchError::Invalid(
                    "WITH aliases must be nonempty, unique and distinct from entity or record bindings".into(),
                ));
            }
            // A closed projection starts the value slots at zero. All
            // siblings still read the input slots until the clause ends.
            let key = self
                .variables
                .get(alias)
                .filter(|_| retained.is_none())
                .cloned()
                .unwrap_or_else(|| {
                    let key = format!("__fq_with_{next}");
                    next += 1;
                    key
                });
            expressions.push(self.expression(&column.expression, args)?.alias(&key));
            if let Some(origin) = self.path_origin(&column.expression) {
                origins.insert(alias.clone(), origin);
            }
            slots.insert(alias.clone(), key);
        }
        // A later OPTIONAL can join another Path at the first free slot.
        // Discard old columns and CASE probes after reading their values.
        let mut dropped: Vec<_> = (next..self.variables.len())
            .map(|i| format!("__fq_with_{i}"))
            .collect();
        if let Some(trace) = capture {
            trace.capture_with_cases(columns, &self.variables, &mut expressions);
            for key in &dropped {
                trace.forget_case(key);
            }
        }
        self.path_values.retain(|name, _| !slots.contains_key(name));
        self.path_values.extend(origins);
        if order.is_some() {
            // WITH ONLY reuses dense physical slots. Snapshot unshadowed
            // inputs in the same Polars projection before overwriting them.
            for (name, slot) in &mut self.variables {
                if !slots.contains_key(name) {
                    let saved = format!("__fq_order{slot}");
                    expressions.push(col(slot.as_str()).alias(&saved));
                    *slot = saved.clone();
                    dropped.push(saved);
                }
            }
        }
        if !expressions.is_empty() {
            self.frame = self.frame.with_columns_exprs(expressions);
            self.frame.collect_schema()?;
        }
        if let Some(order) = order {
            self.variables.extend(slots.clone());
            self = self.modify(order, args)?;
        }
        if !dropped.is_empty() {
            self.frame = self.frame.drop(
                &dropped.iter().map(String::as_str).collect::<Vec<_>>(),
                true,
            );
        }
        if let Some(retained) = retained {
            self.hidden_bindings.extend(
                self.bindings
                    .keys()
                    .filter(|name| !retained.contains(name))
                    .cloned(),
            );
            self.variables.clear();
            self.path_values.retain(|name, _| slots.contains_key(name));
        }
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
    ) -> Result<Self, MatchError> {
        use super::gql_ir::Reducer;
        use crate::collections::dataframe::{lit, pl::NULL, when};
        if keys.is_empty() && aggregates.is_empty() {
            return Err(MatchError::Invalid(
                "grouping requires a key or reducer".into(),
            ));
        }
        // Project before reducing: even a literal must have one value per match.
        // Resolve all expressions together so aliases cannot mask source fields.
        let mut seen = HashSet::new();
        let mut path_values = HashMap::new();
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
            if let Some(origin) = self.path_origin(&item.expression) {
                path_values.insert(item.alias.clone(), origin);
            }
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
        use crate::collections::dataframe::pl::{DataType, QuantileMethod};
        let mut statistics = aggregates
            .iter()
            .filter(|item| {
                matches!(
                    item.reducer,
                    Reducer::StDev
                        | Reducer::StDevP
                        | Reducer::PercentileCont(_)
                        | Reducer::PercentileDisc(_)
                )
            })
            .peekable();
        if statistics.peek().is_some() {
            let schema = frame.collect_schema()?;
            for item in statistics {
                let name = &item.input.alias;
                let dtype = schema.get(name).expect("projected operand");
                if !dtype.is_primitive_numeric() && dtype != &DataType::Null {
                    return Err(MatchError::Invalid(format!(
                        "{:?} requires numeric input, got {dtype}",
                        item.reducer
                    )));
                }
            }
        }
        for item in aggregates {
            let name = &item.input.alias;
            let value = operand(name);
            // Derive identity from the projected operand. Keep the original
            // traversal for COLLECT and every occurrence for the trace.
            let origin = path_values.remove(name);
            let result = match item.reducer {
                Reducer::Count => value.count(),
                Reducer::CountDistinct => match &origin {
                    Some(origin) => {
                        origin.identity_key(value, frame.collect_schema()?.try_get(name)?)?
                    }
                    None => value,
                }
                .drop_nulls()
                .n_unique(),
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
                Reducer::StDev | Reducer::StDevP => {
                    let ddof = u8::from(item.reducer == Reducer::StDev);
                    value
                        .cast(DataType::Float64)
                        .std(ddof)
                        .fill_null(lit(0.0f64))
                }
                Reducer::PercentileCont(p) => value
                    .cast(DataType::Float64)
                    .quantile(lit(p.value()), QuantileMethod::Linear),
                Reducer::PercentileDisc(p) => {
                    // Index the original column to keep integers beyond f64 precision.
                    let samples = value.drop_nulls();
                    let rank = (samples.clone().len().cast(DataType::Float64) * lit(p.value()))
                        .ceil()
                        .cast(DataType::Int64);
                    let index = when(rank.clone().eq(lit(0i64)))
                        .then(lit(0i64))
                        .otherwise(rank - lit(1i64));
                    samples.sort(Default::default()).get(index, true)
                }
                Reducer::Min => value.min(),
                Reducer::Max => value.max(),
                Reducer::Collect => value.drop_nulls().implode(true),
                Reducer::CollectDistinct => match &origin {
                    Some(origin) => {
                        origin.collect_distinct(value, frame.collect_schema()?.try_get(name)?)?
                    }
                    None => value.drop_nulls().unique_stable().implode(true),
                },
            };
            if let (Reducer::Collect | Reducer::CollectDistinct, Some(origin)) =
                (item.reducer, origin)
            {
                path_values.insert(name.clone(), origin.list());
            }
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
        // WITH/RETURN DISTINCT and ordinary grouping use the same
        // equivalence as the reducers. Keep the first actual value in
        // each group so callers see its properties and traversal order.
        let mut by = Vec::new();
        let mut first = Vec::new();
        let mut restore = Vec::new();
        for key in keys {
            let name = &key.alias;
            let Some(origin) = path_values.get(name) else {
                by.push(col(name));
                continue;
            };
            let dtype = frame.collect_schema()?;
            by.push(
                origin
                    .identity_key(col(name), dtype.try_get(name)?)?
                    .alias(name),
            );
            let mut slot = format!("__fq_first_{}", first.len());
            while seen.contains(&slot) {
                slot.push('_');
            }
            reductions.push(col(name).first().alias(&slot));
            restore.push(col(&slot).alias(name));
            first.push(slot);
        }
        if parent.is_some() {
            by.push(col(PARENT_ROW));
        }
        let mut result = if by.is_empty() {
            frame.select_exprs(reductions)
        } else {
            frame.group_by(by, true).agg(reductions)
        };
        if !first.is_empty() {
            result = result
                .with_columns_exprs(restore)
                .drop(&first.iter().map(String::as_str).collect::<Vec<_>>(), true);
        }
        result.collect_schema()?;
        Ok(Self {
            hidden_bindings: Default::default(),
            path_values,
            link_ends: Default::default(),
            slots: MatchSlots::default(),
            frame: result,
            bindings: HashMap::new(),
            variables: seen
                .into_iter()
                .map(|name| (name.clone(), name.clone()))
                .collect(),
        })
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
            RowModifier::OrderBy(keys) | RowModifier::OrderByCypher(keys) => {
                if keys.is_empty() {
                    return Err(MatchError::Invalid("ORDER BY requires a key".into()));
                }
                let expressions = keys
                    .iter()
                    .map(|k| self.expression(&k.expression, args))
                    .collect::<Result<Vec<_>, _>>()?;
                // FlowQuery ranks null below every value, openCypher above.
                // Apply the direction independently to each key.
                let null_high = matches!(modifier, RowModifier::OrderByCypher(_));
                let options = SortMultipleOptions::default()
                    .with_order_descending_multi(keys.iter().map(|k| k.descending))
                    .with_nulls_last_multi(keys.iter().map(|k| k.descending != null_high))
                    .with_maintain_order(true);
                self.frame.sort_by_exprs(expressions, options)
            }
        };
        Ok(self)
    }

    fn visible_binding(&self, variable: &str) -> Option<&(String, BindingKind)> {
        self.bindings
            .get(variable)
            .filter(|_| !self.hidden_bindings.contains(variable))
    }

    fn binding(&self, variable: &str) -> Result<&(String, BindingKind), MatchError> {
        self.visible_binding(variable)
            .ok_or_else(|| MatchError::Invalid(format!("unbound variable `{variable}`")))
    }

    fn property_expr(&self, alias: &str, name: &str) -> Result<GDSExpr, MatchError> {
        use crate::collections::dataframe::struct_ns;
        if let Some((slot, kind)) = self.path_element(alias) {
            let mut value = col(slot);
            // Link envelope fields may share a name with a user property.
            if kind == BindingKind::Link && kind.is_graph_property(name) {
                value = struct_ns(value).field_exact("properties");
            }
            return Ok(struct_ns(value).field_exact(name));
        }
        let (prefix, _) = self.binding(alias)?;
        Ok(col(&field(prefix, name)))
    }

    fn project(
        mut self,
        columns: Vec<(String, GDSExpr, Option<path::PathValue>)>,
        mut values: Vec<GDSExpr>,
        capture: Option<&mut Capture>,
        modifiers: &[&RowModifier],
        args: ExpressionInputs<'_>,
    ) -> Result<GDSLazyFrame, MatchError> {
        if columns.is_empty() {
            return Err(MatchError::Invalid(
                "RETURN needs at least one column".into(),
            ));
        }
        let mut aliases = std::collections::HashSet::new();
        values.reserve(columns.len());
        let mut projected = Vec::with_capacity(columns.len());
        for (i, (alias, expression, origin)) in columns.into_iter().enumerate() {
            if alias.is_empty() || !aliases.insert(alias.clone()) {
                return Err(MatchError::Invalid(
                    "RETURN aliases must be nonempty and unique".into(),
                ));
            }
            // Keep projected aliases and input properties independently
            // addressable until ORDER BY has consumed both scopes.
            let slot = format!("__fq_return_{i}");
            values.push(expression.alias(&slot));
            projected.push(col(&slot).alias(&alias));
            // A RETURN alias shadows an incoming variable with the same name.
            if self.bindings.contains_key(&alias) {
                self.hidden_bindings.insert(alias.clone());
            }
            if let Some(origin) = origin {
                self.path_values.insert(alias.clone(), origin);
            } else {
                self.path_values.remove(&alias);
            }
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

    // A Link name may be carried into the next MATCH but cannot designate
    // two hops in the same clause, even if it was first bound earlier.
    fn check_comma(&self, links: &[LinkPattern]) -> Result<(), MatchError> {
        let names: HashSet<_> = links
            .iter()
            .filter_map(|link| link.variable.as_deref())
            .collect();
        let mut pattern = self;
        loop {
            let check = |link: &LinkPattern| {
                if let Some(name) = link.variable.as_deref().filter(|name| names.contains(name)) {
                    return Err(MatchError::Invalid(format!(
                        "repeated Link variable `{name}` in MATCH"
                    )));
                }
                Ok(())
            };
            let (earlier, previous) = match pattern {
                Self::NamedPath { input, .. } => {
                    pattern = input;
                    continue;
                }
                Self::MatchRange { .. } | Self::MatchRanges { .. } => {
                    return pattern
                        .path_segments()
                        .iter()
                        .try_for_each(|s| check(&s.link));
                }
                Self::Match { links, .. } => (links, None),
                Self::MatchNext {
                    input,
                    boundary,
                    links,
                    ..
                } => (
                    links,
                    (*boundary == MatchBoundary::Comma).then_some(input.as_ref()),
                ),
                _ => {
                    return Err(MatchError::Invalid(
                        "a comma must immediately follow a MATCH pattern".into(),
                    ))
                }
            };
            earlier.iter().try_for_each(check)?;
            let Some(input) = previous else { return Ok(()) };
            pattern = input;
        }
    }

    fn lower_bindings(
        &self,
        graph: &GraphSources,
        args: ExpressionInputs<'_>,
        records: LoadFrames<'_>,
        scope: Option<(&BoundFrame, &BranchNames)>,
        mut capture: Option<&mut Capture>,
    ) -> Result<BoundFrame, MatchError> {
        let (clause, order) = self.split_ordered_with();
        match clause {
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
                    hidden_bindings: Default::default(),
                    path_values: Default::default(),
                    link_ends: Default::default(),
                    slots: MatchSlots::default(),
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
            Self::MatchRange { alias, start, .. } | Self::MatchRanges { alias, start, .. } => {
                let matched = range::lower(
                    graph,
                    alias,
                    start,
                    &self.path_segments(),
                    MatchSlots::default(),
                    0,
                    false,
                )?;
                match scope {
                    Some((outer, branch)) => matched.inherit(outer, branch),
                    None => Ok(matched),
                }
            }
            Self::NamedPath { input, alias } => {
                let (Self::Match { links, .. } | Self::MatchNext { links, .. }) = input.as_ref()
                else {
                    return Err(MatchError::Invalid(
                        "a Path must name a MATCH pattern".into(),
                    ));
                };
                let mut bound = input.lower_bindings(graph, args, records, scope, capture)?;
                if alias.is_empty()
                    || bound.bindings.contains_key(alias)
                    || bound.variables.contains_key(alias)
                {
                    return Err(MatchError::Invalid(format!(
                        "Path variable `{alias}` must be fresh and nonempty"
                    )));
                }
                let value = bound.path_value(graph, links.len())?;
                let slot = format!("__fq_with_{}", bound.variables.len());
                bound.frame = bound.frame.with_columns_exprs(vec![value.alias(&slot)]);
                bound.variables.insert(alias.clone(), slot);
                bound
                    .path_values
                    .insert(alias.clone(), path::PathValue::Path);
                Ok(bound)
            }
            Self::Match { start, links } => {
                let matched = lower_pattern(
                    graph,
                    start,
                    links,
                    records.hop_links,
                    MatchSlots::default(),
                    false,
                )?;
                match scope {
                    Some((outer, branch)) => matched.inherit(outer, branch),
                    None => Ok(matched),
                }
            }
            Self::MatchNext {
                input,
                boundary,
                start,
                links,
            } => {
                if *boundary == MatchBoundary::Comma {
                    input.check_comma(links)?;
                }
                // Correlate the entire group once, including names first
                // encountered in a later pattern.
                let previous = input.lower_bindings(graph, args, records, None, capture)?;
                let mut slots = previous.slots;
                if slots.nodes == 0 {
                    return Err(MatchError::Invalid(
                        "another MATCH requires an earlier ungrouped MATCH".into(),
                    ));
                }
                if *boundary == MatchBoundary::NewClause {
                    slots.clause_start = slots.links;
                }
                let next = lower_pattern(graph, start, links, records.hop_links, slots, false)?;
                let matched = previous.append_pattern(next)?;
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
                let ends = path::LinkEnds::Joined {
                    from: left.clone(),
                    to: right.clone(),
                    direction: Some(Direction::Outgoing),
                };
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
                bound.slots.links += 1;
                bound.link_ends.insert(prefix.clone(), ends);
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
                let mut grouped = bound.aggregate(
                    keys,
                    aggregates,
                    args,
                    capture.as_deref_mut(),
                    scope.map(|(parent, _)| parent),
                )?;
                // Keep the public aliases separate from physical slots. Scalar
                // WITH can now rebind a key without changing its captured value.
                let mut projection = Vec::new();
                if scope.is_some() {
                    projection.push(col(PARENT_ROW));
                }
                if let Some(trace) = capture.as_deref() {
                    projection.extend(trace.hidden.iter().map(|key| col(key)));
                }
                for (index, item) in keys
                    .iter()
                    .chain(aggregates.iter().map(|a| &a.input))
                    .enumerate()
                {
                    let slot = format!("__fq_with_{index}");
                    projection.push(col(&item.alias).alias(&slot));
                    grouped.variables.insert(item.alias.clone(), slot);
                    if let Some(trace) = capture.as_deref_mut() {
                        projection.push(col(&item.alias).alias(trace.register_value(&item.alias)));
                    }
                }
                grouped.frame = grouped.frame.select_exprs(projection);
                Ok(grouped)
            }
            Self::Unwind {
                input,
                items,
                position,
            } => input
                .lower_bindings(graph, args, records, scope, capture.as_deref_mut())?
                .unwind(items, position.as_deref(), args, capture),
            Self::With { input, columns }
            | Self::WithOnly { input, columns, .. }
            | Self::GroupResults { input, columns } => {
                let keep = match clause {
                    Self::WithOnly { keep, .. } => Some(keep.as_slice()),
                    Self::GroupResults { .. } => Some([].as_slice()),
                    _ => None,
                };
                let mut bound = input
                    .lower_bindings(graph, args, records, scope, capture.as_deref_mut())?
                    .with_expressions(columns, keep, order, args, capture.as_deref_mut())?;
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
                        RowModifier::OrderBy(_) | RowModifier::OrderByCypher(_) => break,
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
                // domain for sibling comprehensions so each new projection
                // does not duplicate the entire preceding plan. Group indexed
                // branches separately since they use a different join key.
                if matches!(self, Self::Subquery { .. }) {
                    while let Self::Subquery { input, pattern, .. } = source {
                        let names = source.branch_names();
                        if names.needs_index() != indexed {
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
                    if matches!(
                        node,
                        Self::Subquery {
                            value: SubqueryValue::PatternExists | SubqueryValue::PatternSize,
                            ..
                        }
                    ) {
                        bound.validate_pattern(pattern)?;
                    }
                    if names.comprehension {
                        bound.check_comprehension_names(pattern)?;
                    }
                    let mut root = pattern.as_ref();
                    let mut starts_with_unwind = false;
                    while let Self::Where { input, .. }
                    | Self::Modify { input, .. }
                    | Self::Unwind { input, .. }
                    | Self::With { input, .. }
                    | Self::WithOnly { input, .. }
                    | Self::GroupResults { input, .. }
                    | Self::NamedPath { input, .. }
                    | Self::AggregatedWith { input, .. }
                    | Self::Exists { input, .. }
                    | Self::Subquery { input, .. } = root
                    {
                        starts_with_unwind = matches!(root, Self::Unwind { .. });
                        root = input;
                    }
                    let local = starts_with_unwind && matches!(root, Self::OuterRow);
                    if !local
                        && !matches!(
                            root,
                            Self::MatchNext { .. }
                                | Self::MatchRange { .. }
                                | Self::MatchRanges { .. }
                                | Self::OptionalPath { .. }
                        )
                        && !matches!(root, Self::Match { links, .. } if !links.is_empty())
                    {
                        return Err(MatchError::Invalid(
                            "subquery requires a Link pattern or local UNWIND".into(),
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
                                    (!super::gql_ir::pattern::temporary(alias)).then_some(alias),
                                    match value {
                                        SubqueryValue::Exists | SubqueryValue::PatternExists => {
                                            SubqueryKind::Exists
                                        }
                                        SubqueryValue::Count | SubqueryValue::PatternSize => {
                                            SubqueryKind::Count
                                        }
                                        SubqueryValue::Collect(_)
                                        | SubqueryValue::Comprehension(_) => SubqueryKind::Collect,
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
            Self::OptionalPath { .. } | Self::Where { .. } => {
                // A WHERE directly on OPTIONAL or shortest constrains its candidates.
                // A WHERE after WITH sees the completed, null-extended rows.
                let (pattern, predicate) = match self {
                    Self::Where { input, predicate } => (input.as_ref(), Some(predicate)),
                    _ => (self, None),
                };
                if let Self::OptionalPath {
                    input,
                    alias,
                    start,
                    segments,
                } = pattern
                {
                    let bound = input.lower_bindings(graph, args, records, scope, capture)?;
                    if bound.slots.nodes == 0 {
                        return Err(MatchError::Invalid(
                            "an optional Path requires an earlier ungrouped MATCH".into(),
                        ));
                    }
                    let slots = MatchSlots {
                        clause_start: bound.slots.links,
                        ..bound.slots
                    };
                    let deferred = range::deferred_shortest(alias, segments, predicate);
                    let path = range::lower(
                        graph,
                        alias,
                        start,
                        segments,
                        slots,
                        bound.variables.len(),
                        deferred.is_some(),
                    )?;
                    bound.optional_path(path, predicate, args, deferred)
                } else if let Self::MatchRanges {
                    alias,
                    start,
                    segments,
                } = pattern
                {
                    let deferred = range::deferred_shortest(alias, segments, predicate);
                    let slots = MatchSlots::default();
                    let mut matched =
                        range::lower(graph, alias, start, segments, slots, 0, deferred.is_some())?;
                    if let Some((outer, branch)) = scope {
                        matched = matched.inherit(outer, branch)?;
                    }
                    matched = matched.filter_where(predicate.expect("WHERE predicate"), args)?;
                    if let Some(all) = deferred {
                        range::select_shortest(&mut matched, slots, all, None)?;
                    }
                    Ok(matched)
                } else {
                    pattern
                        .lower_bindings(graph, args, records, scope, capture)?
                        .filter_where(predicate.expect("WHERE predicate"), args)
                }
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
    let mut probes = Vec::new();
    let mut property_column = |alias: String, property: &super::gql_ir::Property| {
        let value = bound.property_expr(&property.variable, &property.name)?;
        if let (Some(trace), Some((slot, _))) = (
            capture.as_deref_mut(),
            bound.path_element(&property.variable),
        ) {
            trace.capture_return_property(&alias, slot);
        }
        Ok::<_, MatchError>((alias, value, None))
    };
    let columns = match projection {
        AstNode::Aggregate {
            keys, aggregates, ..
        } => {
            let mut result = bound.aggregate(keys, aggregates, args, capture, None)?;
            for modifier in modifiers {
                result = result.modify(modifier, args)?;
            }
            result.frame.collect_schema()?;
            return Ok(result.frame);
        }
        AstNode::Project { property, .. } => vec![property_column(
            format!("{}.{}", property.variable, property.name),
            property,
        )?],
        AstNode::Return { columns, .. } => columns
            .iter()
            .map(|c| property_column(c.alias.clone(), &c.property))
            .collect::<Result<Vec<_>, MatchError>>()?,
        AstNode::ReturnExpressions { columns, .. } => columns
            .iter()
            .map(|c| {
                let expression = bound.expression(&c.expression, args)?;
                if let Some(trace) = capture.as_deref_mut() {
                    trace.capture_return_case(c, &expression, &bound.variables, &mut probes);
                }
                Ok((
                    c.alias.clone(),
                    expression,
                    bound.path_origin(&c.expression),
                ))
            })
            .collect::<Result<Vec<_>, MatchError>>()?,
        _ => unreachable!("checked projection"),
    };
    bound.project(columns, probes, capture, &modifiers, args)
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
    fn match_boundaries_join_nodes_by_namespace_and_id() {
        use super::super::{gql_ir::Property, graph_source::NodeSource};
        use crate::collections::dataset::dsl::functions::graph::{matching, node};
        let nodes = table(vec![
            ("id", vec!["a", "a"]),
            ("_graph", vec!["first", "second"]),
        ]);
        let graph = GraphSources::new(
            NodeSource::from_lazy(nodes.lazy()).unwrap(),
            KnowledgeGraph::empty().unwrap().sources().links,
        );
        let first = matching(node("n"), []);
        for pattern in [
            first.clone().and_pattern(node("n"), []),
            first.then_match(node("n"), []),
        ] {
            let query = pattern.returning([Property::new("n", "_graph").alias("graph")]);
            let result = query.lower_sources(&graph).unwrap().collect().unwrap();
            assert_eq!(result.height(), 2);
        }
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
        assert_eq!(
            names(&graph, "MATCH (a)-[r]-(b) RETURN r.id"),
            ["aa", "ab1", "ab1", "ab2", "ab2", "ba", "ba"]
        );
        // Each of the three non-loop Links has two distinct return Links.
        assert_eq!(
            names(&graph, "MATCH (a)-->(b)--(a) RETURN a.name"),
            ["Ada", "Ada", "Ada", "Ada", "Ben", "Ben"]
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
