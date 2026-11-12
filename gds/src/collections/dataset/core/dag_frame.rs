//! A DAG as a table: closure, layers and roll-up, with joins instead of loops.
//!
//! A hierarchy or a dependency order is `(node, above)` rows (see
//! [`Dag::to_frame`](super::dag::Dag::to_frame)). Polars has no recursive query, so
//! what SQL writes as a recursive CTE is a loop here, and each turn of the loop is
//! a join:
//!
//! - [`closure`] is the **closure table** `(node, ancestor, depth)`: every sort
//!   with every sort above it, and the length of the shortest way up. It is
//!   computed *semi-naively*: each turn joins only the pairs found on the last
//!   turn (the delta) with the edges, then an anti join throws away what is already
//!   known. It stops when a turn finds nothing, after as many turns as the longest
//!   shortest path. A cycle needs no separate test: the loop still stops, and a
//!   node that is its own ancestor is the cycle.
//! - [`closure_by_squaring`] gets there in `log2` turns by joining the closure
//!   with itself. It was meant for long chains and it **loses** everywhere it was
//!   measured (`examples/dag_in_polars.rs`, release build): each pair is derived
//!   once per node it passes through, so the joins carry many times more rows than
//!   the closure has, and a chain of 300 is slower than semi-naive despite 10 turns
//!   against 299. Kept as the experiment that lost, and as a second oracle.
//! - [`layers`] is Kahn's algorithm as joins: each turn, the nodes with no edge
//!   left above them are a layer, and the edges that pointed at them go away.
//! - [`roll_up`] is the use of a closure table: join facts about nodes to the
//!   closure and `group_by` the ancestor, and every level of the hierarchy has its
//!   total at once. A node below an ancestor by two routes still counts once,
//!   because the closure is a set of pairs, not a set of paths.
//!
//! The in-memory [`Dag`](super::dag::Dag) is the oracle these are tested against.

use crate::collections::dataframe::pl::{DataType, Expr};
use crate::collections::dataframe::{col, lit, GDSDataFrame, JoinType, UniqueKeepStrategy};
use crate::collections::dataset::core::dag::{DagFrameError, DAG_ABOVE_COLUMN, DAG_NODE_COLUMN};

/// The ancestor of a closure row: a node somewhere above `node`.
pub const DAG_ANCESTOR_COLUMN: &str = "ancestor";
/// The length of the shortest way up from `node` to `ancestor`.
pub const DAG_DEPTH_COLUMN: &str = "depth";
/// The layer of a [`layers`] row.
pub const DAG_LAYER_COLUMN: &str = "layer";

const NEXT: &str = "next";

/// A `u32` column of one value. Polars reads a bare integer literal as a *dynamic*
/// integer and gives the column the narrowest default it likes (`i32` here), so the
/// type is asked for.
fn count(value: u32) -> Expr {
    lit(value).cast(DataType::UInt32)
}

type Result<T> = std::result::Result<T, DagFrameError>;

/// The `(node, above)` rows that are edges: roots (null `above`) are dropped.
fn direct_edges(edges: &GDSDataFrame) -> Result<GDSDataFrame> {
    Ok(edges
        .filter(col(DAG_ABOVE_COLUMN).is_not_null())?
        .select_columns(&[DAG_NODE_COLUMN, DAG_ABOVE_COLUMN])?)
}

/// The closure table of an edge table, semi-naively: `(node, ancestor, depth)`.
///
/// A cycle is [`DagFrameError::Cyclic`], found as a node that is its own ancestor.
pub fn closure(edges: &GDSDataFrame) -> Result<GDSDataFrame> {
    let direct = direct_edges(edges)?;
    // (node, ancestor): one hop up. And the same edges as a step from an ancestor
    // to the node above it: (ancestor, next).
    let hop_up = direct.rename_columns(&[(DAG_ABOVE_COLUMN, DAG_ANCESTOR_COLUMN)])?;
    let step = direct.rename_columns(&[
        (DAG_NODE_COLUMN, DAG_ANCESTOR_COLUMN),
        (DAG_ABOVE_COLUMN, NEXT),
    ])?;

    let mut known = hop_up.with_columns(&[count(1_u32).alias(DAG_DEPTH_COLUMN)])?;
    let mut delta = hop_up;
    let mut depth = 1_u32;
    loop {
        depth += 1;
        // The pairs found last turn, one hop further up. `unique` because two
        // parents can reach the same ancestor on the same turn.
        let reached = delta
            .join_on(&step, &[DAG_ANCESTOR_COLUMN], JoinType::Inner, None)?
            .select(&[col(DAG_NODE_COLUMN), col(NEXT).alias(DAG_ANCESTOR_COLUMN)])?
            .unique(None, UniqueKeepStrategy::Any)?;
        // Keep what is new. Anything already known was found on an earlier turn, so
        // by a shorter way: depth is the shortest path.
        let fresh = reached.join_on(
            &known.select_columns(&[DAG_NODE_COLUMN, DAG_ANCESTOR_COLUMN])?,
            &[DAG_NODE_COLUMN, DAG_ANCESTOR_COLUMN],
            JoinType::Anti,
            None,
        )?;
        if fresh.is_empty() {
            break;
        }
        known.vstack_in_place(&fresh.with_columns(&[count(depth).alias(DAG_DEPTH_COLUMN)])?)?;
        delta = fresh;
    }
    refuse_cycles(known)
}

/// The same closure table as [`closure`], by joining it with itself: the longest
/// way up doubles each turn, so a chain of `n` takes `log2(n)` turns. Fewer turns,
/// not less work: see the module docs, and prefer [`closure`].
pub fn closure_by_squaring(edges: &GDSDataFrame) -> Result<GDSDataFrame> {
    let direct = direct_edges(edges)?;
    let mut known = direct
        .rename_columns(&[(DAG_ABOVE_COLUMN, DAG_ANCESTOR_COLUMN)])?
        .with_columns(&[count(1_u32).alias(DAG_DEPTH_COLUMN)])?;
    loop {
        // (node -> middle) with (middle -> ancestor): a way up of the summed length.
        // Renamed in this order: `ancestor` must be free before `node` takes it.
        let upper = known.rename_columns(&[
            (DAG_ANCESTOR_COLUMN, NEXT),
            (DAG_NODE_COLUMN, DAG_ANCESTOR_COLUMN),
            (DAG_DEPTH_COLUMN, "upper_depth"),
        ])?;
        let composed = known
            .join_on(&upper, &[DAG_ANCESTOR_COLUMN], JoinType::Inner, None)?
            .select(&[
                col(DAG_NODE_COLUMN),
                col(NEXT).alias(DAG_ANCESTOR_COLUMN),
                (col(DAG_DEPTH_COLUMN) + col("upper_depth")).alias(DAG_DEPTH_COLUMN),
            ])?
            // Several middles reach the same ancestor; the shortest wins.
            .group_by(
                &[DAG_NODE_COLUMN, DAG_ANCESTOR_COLUMN],
                &[col(DAG_DEPTH_COLUMN).min()],
            )?;
        let fresh = composed.join_on(
            &known.select_columns(&[DAG_NODE_COLUMN, DAG_ANCESTOR_COLUMN])?,
            &[DAG_NODE_COLUMN, DAG_ANCESTOR_COLUMN],
            JoinType::Anti,
            None,
        )?;
        if fresh.is_empty() {
            break;
        }
        known.vstack_in_place(&fresh)?;
    }
    refuse_cycles(known)
}

fn refuse_cycles(known: GDSDataFrame) -> Result<GDSDataFrame> {
    let looped = known.filter(col(DAG_NODE_COLUMN).eq(col(DAG_ANCESTOR_COLUMN)))?;
    if looped.is_empty() {
        return Ok(known);
    }
    let mut nodes: Vec<String> = looped
        .get_column(DAG_NODE_COLUMN)?
        .str()?
        .iter()
        .flatten()
        .map(str::to_string)
        .collect();
    nodes.sort();
    Err(DagFrameError::Cyclic { nodes })
}

/// The layers of an edge table, `(node, layer)`: layer 0 is the nodes with nothing
/// above them, and a node is one layer past the deepest node above it. Each turn
/// takes the nodes with no edge left above them and drops the edges that pointed at
/// them, so the edge table shrinks as it goes.
pub fn layers(edges: &GDSDataFrame) -> Result<GDSDataFrame> {
    let mut remaining = direct_edges(edges)?;
    // Every node, roots and isolated ones included.
    let mut pending = edges
        .select(&[col(DAG_NODE_COLUMN)])?
        .vstack(&remaining.select(&[col(DAG_ABOVE_COLUMN).alias(DAG_NODE_COLUMN)])?)?
        .unique(None, UniqueKeepStrategy::Any)?;
    let mut done: Option<GDSDataFrame> = None;
    let mut layer = 0_u32;
    while !pending.is_empty() {
        // Blocked: a node that still has an edge above it.
        let blocked = remaining
            .select(&[col(DAG_NODE_COLUMN)])?
            .unique(None, UniqueKeepStrategy::Any)?;
        let ready = pending.join_on(&blocked, &[DAG_NODE_COLUMN], JoinType::Anti, None)?;
        if ready.is_empty() {
            let mut nodes: Vec<String> = pending
                .get_column(DAG_NODE_COLUMN)?
                .str()?
                .iter()
                .flatten()
                .map(str::to_string)
                .collect();
            nodes.sort();
            return Err(DagFrameError::Cyclic { nodes });
        }
        // The edges that pointed at a ready node no longer hold anything up.
        remaining = remaining.join(
            &ready,
            &[DAG_ABOVE_COLUMN],
            &[DAG_NODE_COLUMN],
            crate::collections::dataframe::pl::JoinArgs::new(JoinType::Anti),
            None,
        )?;
        pending = pending.join_on(&ready, &[DAG_NODE_COLUMN], JoinType::Anti, None)?;
        let labelled = ready.with_columns(&[count(layer).alias(DAG_LAYER_COLUMN)])?;
        match &mut done {
            Some(done) => done.vstack_in_place(&labelled)?,
            None => done = Some(labelled),
        }
        layer += 1;
    }
    match done {
        Some(done) => Ok(done),
        None => Ok(edges
            .select(&[col(DAG_NODE_COLUMN)])?
            .with_columns(&[count(0_u32).alias(DAG_LAYER_COLUMN)])?),
    }
}

/// The closure table with every node also at or below itself: `(node, ancestor)` with
/// a `(n, n)` row per node of `edges`, isolated nodes included. This is "at or
/// below": the table to join when a node counts as part of its own subtree.
pub fn reflexive_closure(edges: &GDSDataFrame, closure: &GDSDataFrame) -> Result<GDSDataFrame> {
    let nodes = edges
        .select(&[col(DAG_NODE_COLUMN)])?
        .vstack(&direct_edges(edges)?.select(&[col(DAG_ABOVE_COLUMN).alias(DAG_NODE_COLUMN)])?)?
        .unique(None, UniqueKeepStrategy::Any)?;
    Ok(closure
        .select(&[col(DAG_NODE_COLUMN), col(DAG_ANCESTOR_COLUMN)])?
        .vstack(&nodes.select(&[
            col(DAG_NODE_COLUMN),
            col(DAG_NODE_COLUMN).alias(DAG_ANCESTOR_COLUMN),
        ])?)?)
}

/// Totals at every level of a hierarchy: `(ancestor, <value>)`, the sum of `value`
/// over the facts about the node itself and about everything below it.
///
/// `facts` has a `key` column of node names and a numeric `value` column; `closure`
/// is [`closure`]'s table. A key that is not a node of the hierarchy is
/// [`DagFrameError::UnknownKeys`]: counting it nowhere would be silent.
pub fn roll_up(
    closure: &GDSDataFrame,
    facts: &GDSDataFrame,
    key: &str,
    value: &str,
) -> Result<GDSDataFrame> {
    // Reflexive closure: a node is below itself, so its own facts count at its level.
    let nodes = closure
        .select(&[col(DAG_NODE_COLUMN)])?
        .vstack(&closure.select(&[col(DAG_ANCESTOR_COLUMN).alias(DAG_NODE_COLUMN)])?)?
        .unique(None, UniqueKeepStrategy::Any)?;
    let reflexive = closure
        .select(&[col(DAG_NODE_COLUMN), col(DAG_ANCESTOR_COLUMN)])?
        .vstack(&nodes.select(&[
            col(DAG_NODE_COLUMN),
            col(DAG_NODE_COLUMN).alias(DAG_ANCESTOR_COLUMN),
        ])?)?;

    let keyed = facts.select(&[col(key).alias(DAG_NODE_COLUMN), col(value)])?;
    let unknown = keyed.join_on(&nodes, &[DAG_NODE_COLUMN], JoinType::Anti, None)?;
    if !unknown.is_empty() {
        let mut keys: Vec<String> = unknown
            .get_column(DAG_NODE_COLUMN)?
            .str()?
            .iter()
            .flatten()
            .map(str::to_string)
            .collect();
        keys.sort();
        keys.dedup();
        return Err(DagFrameError::UnknownKeys { keys });
    }
    let rolled = keyed
        .join_on(&reflexive, &[DAG_NODE_COLUMN], JoinType::Inner, None)?
        .group_by(&[DAG_ANCESTOR_COLUMN], &[col(value).sum()])?;
    Ok(rolled.sort(
        &[DAG_ANCESTOR_COLUMN],
        crate::collections::dataframe::PolarsSortMultipleOptions::default(),
    )?)
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet, VecDeque};

    use super::*;
    use crate::collections::dataframe::pl::{DataFrame, NamedFrom, Series};
    use crate::collections::dataset::core::dag::Dag;

    fn s(text: &str) -> String {
        text.to_string()
    }

    fn animals() -> Dag<String> {
        Dag::from_edges([
            (s("dog"), s("mammal")),
            (s("bat"), s("mammal")),
            (s("bat"), s("flier")),
            (s("mammal"), s("animal")),
            (s("animal"), s("thing")),
            (s("flier"), s("thing")),
        ])
        .expect("acyclic")
    }

    /// `(node, ancestor) -> depth` from a closure table.
    fn rows(closure: &GDSDataFrame) -> BTreeMap<(String, String), u32> {
        let node = closure.get_column(DAG_NODE_COLUMN).unwrap();
        let ancestor = closure.get_column(DAG_ANCESTOR_COLUMN).unwrap();
        let depth = closure.get_column(DAG_DEPTH_COLUMN).unwrap();
        node.str()
            .unwrap()
            .iter()
            .zip(ancestor.str().unwrap().iter())
            .zip(depth.u32().unwrap().iter())
            .map(|((n, a), d)| ((n.unwrap().to_string(), a.unwrap().to_string()), d.unwrap()))
            .collect()
    }

    /// The same, from the in-memory DAG, by breadth-first search.
    fn oracle(dag: &Dag<String>) -> BTreeMap<(String, String), u32> {
        let mut out = BTreeMap::new();
        for node in dag.nodes() {
            let mut seen: BTreeSet<&String> = BTreeSet::new();
            let mut queue: VecDeque<(&String, u32)> = dag.above(node).map(|a| (a, 1)).collect();
            while let Some((at, depth)) = queue.pop_front() {
                if seen.insert(at) {
                    out.insert((node.clone(), at.clone()), depth);
                    queue.extend(dag.above(at).map(|a| (a, depth + 1)));
                }
            }
        }
        out
    }

    /// A deterministic random DAG: node `i` sits below up to `parents` earlier nodes.
    fn random_dag(nodes: usize, parents: usize, mut seed: u64) -> Dag<String> {
        let mut next = move || {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) as usize
        };
        let mut dag = Dag::new();
        for i in 0..nodes {
            dag.add_node(format!("n{i:03}"));
            if i > 0 {
                for _ in 0..=next() % parents {
                    let above = next() % i;
                    dag.add_edge(format!("n{i:03}"), format!("n{above:03}"))
                        .unwrap();
                }
            }
        }
        dag
    }

    #[test]
    fn the_closure_table_lists_every_sort_above_every_sort_with_its_shortest_depth() {
        let dag = animals();

        let table = closure(&dag.to_frame().unwrap()).unwrap();

        let rows = rows(&table);
        assert_eq!(rows[&(s("dog"), s("mammal"))], 1);
        assert_eq!(rows[&(s("dog"), s("thing"))], 3);
        // bat reaches thing by flier in 2 hops and by mammal in 3: the shortest.
        assert_eq!(rows[&(s("bat"), s("thing"))], 2);
        assert_eq!(rows, oracle(&dag));
    }

    #[test]
    fn closure_agrees_with_the_in_memory_dag_on_random_dags() {
        for seed in 0..20 {
            let dag = random_dag(60, 3, seed);
            let edges = dag.to_frame().unwrap();

            let semi_naive = rows(&closure(&edges).unwrap());
            let squared = rows(&closure_by_squaring(&edges).unwrap());

            assert_eq!(semi_naive, oracle(&dag), "semi-naive, seed {seed}");
            assert_eq!(squared, semi_naive, "squaring, seed {seed}");
        }
    }

    #[test]
    fn a_cycle_is_the_node_that_is_its_own_ancestor() {
        let frame = DataFrame::new(
            3,
            vec![
                Series::new(DAG_NODE_COLUMN.into(), ["a", "b", "c"]).into(),
                Series::new(DAG_ABOVE_COLUMN.into(), [Some("b"), Some("c"), Some("b")]).into(),
            ],
        )
        .unwrap();
        let edges = GDSDataFrame::new(frame);

        // a -> b -> c -> b: b and c are on the cycle; a is only below it.
        for result in [closure(&edges), closure_by_squaring(&edges), layers(&edges)] {
            match result {
                Err(DagFrameError::Cyclic { nodes }) => assert!(nodes.contains(&s("b"))),
                other => panic!("expected Cyclic, got {other:?}"),
            }
        }
    }

    #[test]
    fn layers_by_joins_match_the_in_memory_layers() {
        let dag = animals();
        let table = layers(&dag.to_frame().unwrap()).unwrap();

        let node = table.get_column(DAG_NODE_COLUMN).unwrap();
        let layer = table.get_column(DAG_LAYER_COLUMN).unwrap();
        let mut by_layer: BTreeMap<u32, BTreeSet<String>> = BTreeMap::new();
        for (n, l) in node.str().unwrap().iter().zip(layer.u32().unwrap().iter()) {
            by_layer
                .entry(l.unwrap())
                .or_default()
                .insert(n.unwrap().to_string());
        }

        let expected: Vec<BTreeSet<String>> = dag
            .layers()
            .into_iter()
            .map(|nodes| nodes.into_iter().collect())
            .collect();
        assert_eq!(by_layer.into_values().collect::<Vec<_>>(), expected);
    }

    #[test]
    fn layers_agree_with_the_in_memory_dag_on_random_dags() {
        for seed in 0..10 {
            let dag = random_dag(50, 3, seed);
            let table = layers(&dag.to_frame().unwrap()).unwrap();

            let node = table.get_column(DAG_NODE_COLUMN).unwrap();
            let layer = table.get_column(DAG_LAYER_COLUMN).unwrap();
            let got: BTreeMap<String, u32> = node
                .str()
                .unwrap()
                .iter()
                .zip(layer.u32().unwrap().iter())
                .map(|(n, l)| (n.unwrap().to_string(), l.unwrap()))
                .collect();
            let expected: BTreeMap<String, u32> = dag
                .layers()
                .into_iter()
                .enumerate()
                .flat_map(|(at, nodes)| nodes.into_iter().map(move |n| (n, at as u32)))
                .collect();
            assert_eq!(got, expected, "seed {seed}");
        }
    }

    fn counts(pairs: &[(&str, i64)]) -> GDSDataFrame {
        let terms: Vec<&str> = pairs.iter().map(|(t, _)| *t).collect();
        let n: Vec<i64> = pairs.iter().map(|(_, n)| *n).collect();
        GDSDataFrame::new(
            DataFrame::new(
                pairs.len(),
                vec![
                    Series::new("term".into(), terms).into(),
                    Series::new("n".into(), n).into(),
                ],
            )
            .unwrap(),
        )
    }

    fn totals(frame: &GDSDataFrame) -> BTreeMap<String, i64> {
        let ancestor = frame.get_column(DAG_ANCESTOR_COLUMN).unwrap();
        let n = frame.get_column("n").unwrap();
        ancestor
            .str()
            .unwrap()
            .iter()
            .zip(n.i64().unwrap().iter())
            .map(|(a, n)| (a.unwrap().to_string(), n.unwrap()))
            .collect()
    }

    #[test]
    fn roll_up_totals_every_level_and_counts_a_diamond_once() {
        let table = closure(&animals().to_frame().unwrap()).unwrap();
        // 5 dogs, 2 bats, and a repeated row for bat.
        let facts = counts(&[("dog", 5), ("bat", 2), ("bat", 1)]);

        let rolled = roll_up(&table, &facts, "term", "n").unwrap();

        let totals = totals(&rolled);
        assert_eq!(totals[&s("dog")], 5);
        assert_eq!(totals[&s("bat")], 3);
        assert_eq!(totals[&s("mammal")], 8);
        assert_eq!(totals[&s("flier")], 3);
        assert_eq!(totals[&s("animal")], 8);
        // bat is below thing by two routes (mammal-animal and flier) and counts once.
        assert_eq!(totals[&s("thing")], 8);
    }

    #[test]
    fn roll_up_refuses_a_key_the_hierarchy_does_not_have() {
        let table = closure(&animals().to_frame().unwrap()).unwrap();

        let result = roll_up(&table, &counts(&[("dog", 1), ("fish", 2)]), "term", "n");

        assert!(
            matches!(
                result,
                Err(DagFrameError::UnknownKeys { ref keys }) if *keys == [s("fish")]
            ),
            "{result:?}"
        );
    }
}
