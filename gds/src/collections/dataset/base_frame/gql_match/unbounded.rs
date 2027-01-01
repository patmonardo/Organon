//! Open and shortest ranges store Links in lists. Compile the eligible
//! starts, eligible ends and all permitted directed steps into one lazy
//! transition table. Eligibility of the end never restricts intermediates.
use super::{
    col, field, lit, lower_pattern, BindingKind, BoundFrame, GDSExpr, GraphSources, HashMap,
    LinkObject, LinkPattern, MatchError, MatchSlots, NodePattern,
};
use crate::collections::dataframe::{
    pl::{DataType, JoinArgs, SchemaRef},
    record, row_functions, struct_ns, JoinType,
};

fn node_key(schema: &SchemaRef, prefix: &str) -> GDSExpr {
    let graph = super::super::source_access::namespace_expr(schema, prefix, None)
        .unwrap_or_else(|| lit("virtual"));
    struct_ns(record(vec![
        graph.alias("graph"),
        col(&format!("{prefix}id")).alias("id"),
    ]))
    .json_encode()
}

// Encode the tuple without a delimiter assumption. Use the same nullable
// graph and effective type as LinkObject::distinct_links.
fn link_key(schema: &SchemaRef, slot: usize) -> GDSExpr {
    let [graph, kind, id] = LinkObject::identity_columns(schema, &format!("l{slot}_"));
    struct_ns(record(vec![
        graph.alias("graph"),
        kind.alias("type"),
        id.alias("id"),
    ]))
    .json_encode()
}

fn claims(i: usize) -> String {
    format!("__fq_trail_keys_{i}")
}

/// A padded bounded slot claims nothing. An open slot claims its entire list.
pub(super) fn disjoint(schema: &SchemaRef, a: usize, b: usize) -> GDSExpr {
    let (left, right) = (claims(a), claims(b));
    let id = |i| col(&format!("l{i}_id"));
    match (schema.contains(&left), schema.contains(&right)) {
        (true, true) => col(&left)
            .list()
            .set_intersection(col(&right))
            .list()
            .len()
            .eq(lit(0u32)),
        (true, false) => id(b)
            .is_null()
            .or(col(&left).list().contains(link_key(schema, b), true).not()),
        (false, true) => id(a)
            .is_null()
            .or(col(&right).list().contains(link_key(schema, a), true).not()),
        (false, false) => id(a)
            .is_null()
            .or(id(b).is_null())
            .or(LinkObject::distinct_links(
                schema,
                &format!("l{a}_"),
                &format!("l{b}_"),
            )),
    }
}

pub(super) enum Search {
    Trails(usize),
    Shortest {
        min: usize,
        max: Option<usize>,
        all: bool,
        filtered: bool,
    },
}

pub(super) fn lower(
    graph: &GraphSources,
    start: &NodePattern,
    link: &LinkPattern,
    search: Search,
    slots: MatchSlots,
    key: &str,
) -> Result<BoundFrame, MatchError> {
    let schema = graph.nodes.scan().collect_schema()?;
    let node = |prefix: &str| {
        record(
            schema
                .iter_names()
                .map(|name| col(&format!("{prefix}{name}")).alias(name.clone()))
                .collect(),
        )
    };
    let starts = graph
        .nodes
        .clone()
        .matching(start)?
        .scan()
        .select_exprs(vec![
            node_key(&schema, "").implode(true).alias("starts"),
            node("").implode(true).alias("initial"),
        ]);
    let ends = graph
        .nodes
        .clone()
        .matching(&link.target)?
        .scan()
        .select_exprs(vec![node_key(&schema, "").implode(true).alias("ends")]);
    // Reuse fixed MATCH for typed Links, incoming direction and graph keys.
    let edge = LinkPattern {
        variable: None,
        label: link.label.clone(),
        direction: link.direction,
        target: NodePattern::new("to", None),
    };
    let mut step = lower_pattern(
        graph,
        &NodePattern::new("from", None),
        &[edge],
        &[],
        MatchSlots::default(),
        false,
    )?;
    let columns = step.frame.collect_schema()?;
    let relationship = struct_ns(step.path_value(graph, 1)?)
        .field_exact("relationships")
        .list()
        .first();
    let steps = step.frame.select_exprs(vec![
        node_key(&columns, "n0_").implode(true).alias("from"),
        node_key(&columns, "n1_").implode(true).alias("to"),
        node("n1_").implode(true).alias("reached"),
        link_key(&columns, 0).implode(true).alias("keys"),
        relationship.implode(true).alias("steps"),
    ]);
    let one = |frame: crate::collections::dataframe::GDSLazyFrame| {
        frame.with_columns_exprs(vec![lit(1i32).alias("__one")])
    };
    let packed = one(starts)
        .join(
            one(ends),
            vec![col("__one")],
            vec![col("__one")],
            JoinArgs::new(JoinType::Inner),
        )
        .join(
            one(steps),
            vec![col("__one")],
            vec![col("__one")],
            JoinArgs::new(JoinType::Inner),
        );
    let min = match search {
        Search::Trails(min) | Search::Shortest { min, .. } => min,
    };
    let mut inputs = vec![
        col("starts"),
        col("initial"),
        col("ends"),
        col("from"),
        col("to"),
        col("reached"),
        col("keys"),
        col("steps"),
        lit(min as u64).cast(DataType::UInt64),
        lit(start.variable == link.target.variable),
    ];
    let trails = match search {
        Search::Trails(_) => row_functions::TRAILS.call(inputs),
        Search::Shortest {
            max, all, filtered, ..
        } => {
            // General predicates and a larger lower bound can invalidate
            // shorter prefixes. In those cases select after filtering.
            inputs.extend([
                lit(max.unwrap_or(usize::MAX) as u64).cast(DataType::UInt64),
                lit(!filtered && min <= 1),
                lit(all),
            ]);
            row_functions::TRAIL_SEARCH.call(inputs)
        }
    };
    let frame = packed
        .select_exprs(vec![trails.alias("walk")])
        .explode(&["walk"], true)
        .filter(col("walk").is_not_null());
    let part = |name| struct_ns(col("walk")).field_exact(name);
    let visits = part("states");
    let links = part("steps");
    let first = format!("n{}", slots.nodes);
    let end = format!("n{}", slots.nodes + 1);
    let mut projection = vec![
        record(vec![
            visits.clone().alias("nodes"),
            links.clone().alias("relationships"),
        ])
        .alias(key),
        part("keys").alias(claims(slots.links)),
        links.alias(format!("trail{}_records", slots.links)),
        visits
            .clone()
            .alias(format!("visits{}_records", slots.links)),
    ];
    for (prefix, endpoint) in [
        (&first, visits.clone().list().first()),
        (&end, visits.list().last()),
    ] {
        for name in schema.iter_names() {
            projection.push(
                struct_ns(endpoint.clone())
                    .field_exact(name)
                    .alias(field(prefix, name)),
            );
        }
    }
    let mut bindings = HashMap::from([(start.variable.clone(), (first, BindingKind::Node))]);
    bindings
        .entry(link.target.variable.clone())
        .or_insert((end, BindingKind::Node));
    Ok(BoundFrame {
        frame: frame.select_exprs(projection),
        bindings,
        variables: HashMap::new(),
        slots: MatchSlots {
            nodes: slots.nodes + 2,
            links: slots.links + 1,
            ..slots
        },
    })
}
