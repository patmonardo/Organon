//! Expand each bounded segment separately and join at the shared Node.
//! Each length contributes one lazy branch, even if other segments also
//! have ranges. Empty slots sort before continuations of the same prefix.
use super::super::gql_ir::{HopRange, PathSegment};
use super::{
    col, constrained, field, lit, lower_pattern, node_frame, BindingKind, BoundFrame, GraphSources,
    HashMap, HashSet, LinkPattern, MatchError, MatchSlots, NodePattern,
};
use crate::collections::dataframe::{
    concat_list,
    pl::{DataType, JoinArgs, SchemaRef, SortMultipleOptions, NULL},
    record, struct_ns, GDSLazyFrame, JoinType,
};
use std::ops::RangeInclusive;

pub(super) fn order_key(index: usize) -> String {
    format!("__fq_walk_order_{index}")
}

pub(super) fn lower(
    graph: &GraphSources,
    alias: &str,
    start: &NodePattern,
    segments: &[PathSegment],
    initial: MatchSlots,
    offset: usize,
    filtered: bool,
) -> Result<BoundFrame, MatchError> {
    use super::unbounded::Search;
    let mut names = HashSet::from([start.variable.as_str()]);
    for segment in segments {
        names.insert(&segment.link.target.variable);
        if matches!(segment.hops, Some(HopRange::Shortest { .. })) && segments.len() != 1 {
            return Err(MatchError::Invalid(
                "shortest Path requires a single Link pattern".into(),
            ));
        }
        if matches!(&segment.hops, Some(HopRange::Bounded(h)) if h.is_empty())
            || matches!(segment.hops, Some(HopRange::Shortest { min, max: Some(max), .. }) if min > max)
        {
            return Err(MatchError::Invalid(
                "minimum hops exceeds maximum hops".into(),
            ));
        }
    }
    // Validate all names before constructing plans. A zero-hop segment
    // still introduces its list variable and destination.
    for name in
        std::iter::once(alias).chain(segments.iter().filter_map(|s| s.link.variable.as_deref()))
    {
        if name.is_empty() || !names.insert(name) {
            return Err(MatchError::Invalid(format!(
                "empty or conflicting Path or Link variable `{name}`"
            )));
        }
    }
    let path_slot = format!("__fq_with_{offset}");
    let mut variables = HashMap::from([(alias.to_owned(), path_slot.clone())]);
    let mut path_values = HashMap::from([(alias.to_owned(), super::path::PathValue::Path)]);
    if segments.is_empty() {
        let mut bound = lower_pattern(graph, start, &[], &[], initial, false)?;
        let path = bound.path_value(graph, 0)?;
        bound.frame = bound.frame.with_columns_exprs(vec![path.alias(path_slot)]);
        bound.variables = variables;
        bound.path_values = path_values;
        return Ok(bound);
    }
    let mut result: Option<BoundFrame> = None;
    let mut columns = Vec::new();
    let mut parts = Vec::new();
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    let mut anchor = start;
    let mut rest = segments;
    while let Some(first) = rest.first() {
        let slots = result.as_ref().map_or(initial, |b| b.slots);
        let key = format!("__fq_part_{}", parts.len());
        let (part, count) = if let Some(hops) = &first.hops {
            let part = match hops {
                HopRange::Bounded(bounds) => {
                    bounded(graph, anchor, &first.link, bounds.clone(), slots, &key)?
                }
                HopRange::Unbounded(min) => super::unbounded::lower(
                    graph,
                    anchor,
                    &first.link,
                    Search::Trails(*min),
                    slots,
                    &key,
                )?,
                &HopRange::Shortest { min, max, all } => {
                    let search = Search::Shortest {
                        min,
                        max,
                        all,
                        filtered,
                    };
                    super::unbounded::lower(graph, anchor, &first.link, search, slots, &key)?
                }
            };
            if let Some(name) = &first.link.variable {
                let slot = format!("__fq_with_{}", offset + variables.len());
                columns.push(
                    struct_ns(col(&key))
                        .field_exact("relationships")
                        .alias(&slot),
                );
                variables.insert(name.clone(), slot);
                path_values.insert(
                    name.clone(),
                    super::path::PathValue::Element(BindingKind::Link).list(),
                );
            }
            (part, 1)
        } else {
            // Keep contiguous fixed Links in a single ordinary MATCH plan.
            let links: Vec<_> = rest
                .iter()
                .take_while(|s| s.hops.is_none())
                .map(|s| s.link.clone())
                .collect();
            let mut fixed = lower_pattern(graph, anchor, &links, &[], slots, false)?;
            let value = fixed.path_value(graph, links.len())?;
            fixed.frame = fixed.frame.with_columns_exprs(vec![value.alias(&key)]);
            (fixed, links.len())
        };
        let visits = struct_ns(col(&key)).field_exact("nodes");
        // A junction belongs to both partial Paths but is only one visit.
        nodes.push(if parts.is_empty() {
            visits
        } else {
            visits.clone().list().slice(lit(1i64), visits.list().len())
        });
        edges.push(struct_ns(col(&key)).field_exact("relationships"));
        parts.push(key);
        result = Some(match result {
            Some(previous) => previous.append_pattern(part)?,
            None => part,
        });
        anchor = &rest[count - 1].link.target;
        rest = &rest[count..];
    }
    let mut bound = result.expect("at least one segment");
    let path = if parts.len() == 1 {
        col(&parts[0])
    } else {
        record(vec![
            concat_list(&nodes)?.alias("nodes"),
            concat_list(&edges)?.alias("relationships"),
        ])
    };
    columns.push(path.alias(path_slot));
    bound.frame = bound
        .frame
        .with_columns_exprs(columns)
        .drop(&parts.iter().map(String::as_str).collect::<Vec<_>>(), true);
    bound.variables = variables;
    bound.path_values = path_values;
    if !filtered {
        if let Some(HopRange::Shortest { min: 2.., all, .. }) = segments[0].hops {
            select_shortest(&mut bound, initial, all, None)?;
        }
    }
    Ok(bound)
}

// Endpoint-only predicates cannot distinguish two routes for the same
// pair, so they can use the normal breadth-first search.
pub(super) fn deferred_shortest(
    alias: &str,
    segments: &[PathSegment],
    predicate: Option<&super::GDSExpr>,
) -> Option<bool> {
    let segment = segments.first()?;
    let Some(HopRange::Shortest { all, .. }) = segment.hops else {
        return None;
    };
    let mut depends_on_path = false;
    let _ = super::super::gql_expression::resolve_columns(predicate?.clone(), &mut |expr| {
        if let super::GDSExpr::Column(name) = &expr {
            if let Some(var) = name.strip_prefix("$with.") {
                depends_on_path |= var == alias || Some(var) == segment.link.variable.as_deref();
            }
        }
        expr
    });
    depends_on_path.then_some(all)
}

// Only used when a predicate or minimum length can rule out a shorter
// route. Keep whole rows so their visits and Link witnesses stay aligned.
pub(super) fn select_shortest(
    bound: &mut BoundFrame,
    slots: MatchSlots,
    all: bool,
    optional_row: Option<&str>,
) -> Result<(), MatchError> {
    let schema = bound.frame.collect_schema()?;
    let mut group = Vec::new();
    for i in slots.nodes..=slots.nodes + 1 {
        let prefix = format!("n{i}_");
        group.push(col(&format!("{prefix}id")));
        if let Some(graph) = super::super::source_access::namespace_expr(&schema, &prefix, None) {
            group.push(graph);
        }
    }
    if let Some(row) = optional_row {
        group.push(col(row));
    } else {
        for name in schema.iter_names() {
            if name == super::PARENT_ROW
                || (name.starts_with("__fq_scope_") && name.ends_with("_id"))
            {
                group.push(col(name));
            }
        }
    }
    let len = col(&format!("trail{}_records", slots.links)).list().len();
    let best = len.clone().min().over(group.clone())?;
    bound.frame = bound.frame.clone().filter(len.clone().eq(best));
    if !all {
        let position = len.cum_count(false).over(group)?;
        bound.frame = bound.frame.clone().filter(position.eq(lit(1u32)));
    }
    Ok(())
}

fn bounded(
    graph: &GraphSources,
    start: &NodePattern,
    link: &LinkPattern,
    hops: RangeInclusive<u8>,
    slots: MatchSlots,
    key: &str,
) -> Result<BoundFrame, MatchError> {
    let target = &link.target;
    let max = usize::from(*hops.end());
    let multiple = hops.start() != hops.end();
    let mut frames = Vec::new();
    let nodes = graph.nodes.scan().collect_schema()?;
    let links = graph.links.scan().collect_schema()?;
    let source = format!("n{}", slots.nodes);
    let end = format!("n{}", slots.nodes + 1);
    for depth in hops.map(usize::from) {
        let mut chain = Vec::with_capacity(depth);
        for i in 1..=depth {
            let node = if i == depth {
                target.clone()
            } else {
                let mut name = format!("__fq_step_{i}");
                while name == start.variable || name == target.variable {
                    name.push('_');
                }
                NodePattern::new(name, None)
            };
            chain.push(LinkPattern {
                variable: None,
                label: link.label.clone(),
                direction: link.direction,
                target: node,
            });
        }
        let mut walk = lower_pattern(graph, start, &chain, &[], slots, multiple)?;
        if depth == 0 {
            constrain_junction(&mut walk, graph, &source, target)?;
        }
        // Build the returned Path before padding the evidence columns.
        let mut columns = vec![walk.path_value(graph, depth)?.alias(key)];
        let mut project = |schema: &SchemaRef, src: Option<String>, dst: &str| {
            for (name, dtype) in schema.iter() {
                let value = match &src {
                    Some(slot) => col(&field(slot, name)),
                    None => lit(NULL).cast(dtype.clone()),
                };
                columns.push(value.alias(field(dst, name)));
            }
        };
        project(&nodes, Some(source.clone()), &source);
        project(&nodes, Some(format!("n{}", slots.nodes + depth)), &end);
        for i in 1..max {
            project(
                &nodes,
                (i < depth).then(|| format!("n{}", slots.nodes + i)),
                &format!("step{}", slots.links + i),
            );
        }
        for i in 0..max {
            let slot = format!("l{}", slots.links + i);
            project(&links, (i < depth).then(|| slot.clone()), &slot);
        }
        if link.direction.is_none() {
            for i in 0..max {
                let key = super::reverse_key(&format!("l{}", slots.links + i));
                columns.push(if i < depth {
                    col(&key)
                } else {
                    lit(NULL).cast(DataType::Boolean).alias(key)
                });
            }
        }
        if multiple {
            for i in 0..=max {
                columns.push(if i <= depth {
                    col(&order_key(i))
                } else {
                    lit(NULL).cast(DataType::IDX_DTYPE).alias(order_key(i))
                });
            }
        }
        frames.push(walk.frame.select_exprs(columns));
    }
    let frame = if multiple {
        let keys: Vec<_> = (0..=max).map(order_key).collect();
        GDSLazyFrame::concat_vertical(frames)?
            .sort(
                keys.clone(),
                SortMultipleOptions::default().with_maintain_order(true),
            )
            .drop(&keys.iter().map(String::as_str).collect::<Vec<_>>(), true)
    } else {
        frames.pop().expect("a nonempty exact hop range")
    };
    let mut bindings = HashMap::from([(start.variable.clone(), (source, BindingKind::Node))]);
    bindings
        .entry(target.variable.clone())
        .or_insert((end, BindingKind::Node));
    Ok(BoundFrame {
        hidden_bindings: Default::default(),
        path_values: Default::default(),
        link_ends: Default::default(),
        frame,
        bindings,
        variables: HashMap::new(),
        slots: MatchSlots {
            nodes: slots.nodes + 2,
            links: slots.links + max,
            ..slots
        },
    })
}

/// At zero hops the start and destination share a visit. Apply both
/// endpoint predicates to that Node, including its graph namespace.
fn constrain_junction(
    walk: &mut BoundFrame,
    graph: &GraphSources,
    junction: &str,
    target: &NodePattern,
) -> Result<(), MatchError> {
    use super::super::source_access::namespace_expr;
    if !constrained(target) {
        return Ok(());
    }
    let left = walk.frame.collect_schema()?;
    let keys = |schema: &SchemaRef, prefix: &str| {
        let mut keys = vec![col(&field(prefix, "id"))];
        if let Some(namespace) = namespace_expr(schema, &format!("{prefix}_"), None) {
            keys.push(namespace);
        }
        keys
    };
    let mut eligible = node_frame(graph, target, "zero")?;
    let right = eligible.collect_schema()?;
    let mut args = JoinArgs::new(JoinType::Inner);
    args.maintain_order = crate::collections::dataframe::pl::MaintainOrderJoin::Left;
    args.coalesce = crate::collections::dataframe::pl::JoinCoalesce::KeepColumns;
    walk.frame =
        walk.frame
            .clone()
            .join(eligible, keys(&left, junction), keys(&right, "zero"), args);
    Ok(())
}
