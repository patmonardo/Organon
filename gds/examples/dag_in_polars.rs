//! A DAG as a table: closure, layers and roll-up with joins, and what they cost.
//!
//! Polars has no recursive query, so a hierarchy's closure is a loop of joins. This
//! runs that loop on a small hierarchy to show what each step produces, then times
//! it against the in-memory `Dag` on three shapes of DAG:
//!
//! - a **tree** (one parent each): shallow and wide, the usual taxonomy;
//! - a **lattice** (two parents each, layer after layer): many routes to the same
//!   ancestor, which the anti join collapses;
//! - a **chain**: as deep as it gets, where semi-naive needs a turn per link and
//!   squaring needs log2 of that.
//!
//! What it shows (release): semi-naive ties or trails the in-memory `Dag` by a small
//! factor on shallow hierarchies and falls behind only on the chain, where it pays a
//! fixed cost per turn; squaring, despite far fewer turns, is slower everywhere.
//!
//! The numbers are only honest from a release build:
//!   cargo run --release -p gds --example dag_in_polars

use std::time::Instant;

use gds::collections::dataframe::pl::JoinArgs;
use gds::collections::dataframe::{col, GDSDataFrame, JoinType};
use gds::collections::dataset::core::dag::Dag;
use gds::collections::dataset::core::dag_frame::{
    closure, closure_by_squaring, layers, roll_up, DAG_ANCESTOR_COLUMN, DAG_DEPTH_COLUMN,
};
use gds::tbl_def;

fn s(text: &str) -> String {
    text.to_string()
}

/// A deterministic pseudo-random sequence: no dependency, same DAG every run.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) as usize
    }
}

fn name(i: usize) -> String {
    format!("n{i:06}")
}

fn tree(nodes: usize) -> Dag<String> {
    let mut rng = Lcg(7);
    let mut dag = Dag::new();
    dag.add_node(name(0));
    for i in 1..nodes {
        // A uniformly random earlier parent: a random recursive tree, about ln(n) deep.
        dag.add_edge(name(i), name(rng.next() % i)).unwrap();
    }
    dag
}

fn lattice(layers: usize, width: usize) -> Dag<String> {
    let mut rng = Lcg(11);
    let mut dag = Dag::new();
    for layer in 1..layers {
        for at in 0..width {
            let node = name(layer * width + at);
            for _ in 0..2 {
                let above = name((layer - 1) * width + rng.next() % width);
                dag.add_edge(node.clone(), above).unwrap();
            }
        }
    }
    dag
}

fn chain(nodes: usize) -> Dag<String> {
    Dag::from_edges((1..nodes).map(|i| (name(i), name(i - 1)))).unwrap()
}

fn max_depth(table: &GDSDataFrame) -> u32 {
    table
        .get_column(DAG_DEPTH_COLUMN)
        .unwrap()
        .u32()
        .unwrap()
        .into_iter()
        .flatten()
        .max()
        .unwrap_or(0)
}

fn time<T>(f: impl FnOnce() -> T) -> (T, f64) {
    let start = Instant::now();
    let out = f();
    (out, start.elapsed().as_secs_f64() * 1000.0)
}

fn race(label: &str, dag: &Dag<String>) {
    println!("{label}: {} nodes ...", dag.len());
    let edges = dag.to_frame().unwrap();
    // The in-memory answer: every node's ancestors, as a set of pairs.
    let (pairs, memory) = time(|| {
        dag.nodes()
            .map(|node| dag.ancestors(node).len())
            .sum::<usize>()
    });
    let (semi, semi_ms) = time(|| closure(&edges).unwrap());
    let (squared, squared_ms) = time(|| closure_by_squaring(&edges).unwrap());
    let (_, layers_ms) = time(|| layers(&edges).unwrap());
    assert_eq!(semi.height(), pairs);
    assert_eq!(squared.height(), pairs);
    let depth = max_depth(&semi);
    println!(
        "{label:<8} {:>6} nodes {:>8} pairs, depth {depth:>4} | memory {memory:>8.1} ms | semi-naive {semi_ms:>8.1} ms ({depth} turns) | squaring {squared_ms:>8.1} ms ({} turns) | layers {layers_ms:>8.1} ms",
        dag.len(),
        pairs,
        (depth as f64).log2().ceil() as u32 + 1,
    );
}

fn main() {
    // ---- A small hierarchy, step by step -------------------------------------
    let tags = Dag::from_edges([
        (s("NN"), s("N")),
        (s("NNS"), s("N")),
        (s("NNP"), s("N")),
        (s("NNPS"), s("NNP")),
        (s("NNPS"), s("NNS")),
        (s("VB"), s("V")),
        (s("N"), s("word")),
        (s("V"), s("word")),
    ])
    .unwrap();
    let edges = tags.to_frame().unwrap();
    println!(
        "the DAG as a table (a root is a row whose `above` is null):\n{}\n",
        edges.dataframe()
    );

    let table = closure(&edges).unwrap();
    println!(
        "its closure table, (node, ancestor, depth): {} rows\n{}\n",
        table.height(),
        table
            .sort(
                &["node", "ancestor"],
                gds::collections::dataframe::PolarsSortMultipleOptions::default()
            )
            .unwrap()
            .dataframe()
    );

    println!(
        "layers (Kahn's algorithm as joins):\n{}\n",
        layers(&edges).unwrap().dataframe()
    );

    let facts =
        tbl_def!((term: ["NN", "NN", "NNS", "NNPS", "VB"]), (n: i64 => [10, 5, 7, 2, 4])).unwrap();
    println!(
        "roll-up of counts along the hierarchy (NNPS counts under both NNP and NNS, and once under N):\n{}\n",
        roll_up(&table, &facts, "term", "n").unwrap().dataframe()
    );

    // ---- What one turn of the loop is, to Polars -----------------------------
    // The anti join that keeps only the pairs not already known. Lazily, so the plan
    // can be shown: Polars plans a join, not a loop.
    let known = table
        .select_columns(&["node", DAG_ANCESTOR_COLUMN])
        .unwrap();
    let plan = known
        .lazy()
        .join(
            known.lazy(),
            vec![col("node"), col(DAG_ANCESTOR_COLUMN)],
            vec![col("node"), col(DAG_ANCESTOR_COLUMN)],
            JoinArgs::new(JoinType::Anti),
        )
        .explain(true)
        .unwrap();
    println!("the anti join, as Polars plans it:\n{plan}\n");

    // ---- The race --------------------------------------------------------------
    println!("closure time, Dag in memory vs joins in Polars:");
    race("tree", &tree(20_000));
    race("lattice", &lattice(20, 50));
    race("chain", &chain(300));
}
