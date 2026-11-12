//! A validated directed acyclic graph: the shape of hierarchies and dependencies.
//!
//! Two things in the Dataset are DAGs. A **type hierarchy** (a Taxonomy: each
//! sort sits below the sorts that are more general than it) is the Model's Form,
//! the being. A **dependency order** (a Feature sits below the Features whose
//! columns it reads) is the doing. One structure serves both: an edge
//! `node -> above` says *`node` is below `above`*, whether that means "is a kind
//! of" or "needs first". Roots, the nodes with nothing above them, come first in
//! every order.
//!
//! [`graph`](super::graph) is NLTK's `util.py`: traversals that prune cycles. A
//! `Dag` refuses them instead: a cycle is a [`DagError`] at the edge that closes
//! it, never a silent truncation. Its adjacency is the same
//! `BTreeMap<N, BTreeSet<N>>` that module speaks, so [`transitive_closure`] and
//! [`invert_graph`] apply directly through [`Dag::as_graph`].
//!
//! A `Dag<String>` is also a DataFrame: [`Dag::to_frame`] writes one row per edge
//! (`node`, `above`), and a root as a row whose `above` is null, so a hierarchy
//! persists and round-trips as an ordinary table.
//!
//! [`transitive_closure`]: super::graph::transitive_closure
//! [`invert_graph`]: super::graph::invert_graph

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::collections::dataframe::pl::{DataFrame, NamedFrom, PolarsError, Series};
use crate::collections::dataframe::GDSDataFrame;

/// The `node` column of a [`Dag`] frame.
pub const DAG_NODE_COLUMN: &str = "node";
/// The `above` column of a [`Dag`] frame; null for a root.
pub const DAG_ABOVE_COLUMN: &str = "above";

/// An edge that cannot be in a DAG.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DagError<N> {
    /// `node` was put below itself.
    SelfLoop(N),
    /// Edges that lead back to where they started, in order, first node repeated
    /// at the end: `[a, b, c, a]`.
    Cycle(Vec<N>),
}

impl<N: fmt::Debug> fmt::Display for DagError<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SelfLoop(node) => write!(f, "{node:?} cannot be below itself"),
            Self::Cycle(path) => write!(f, "not acyclic: {path:?}"),
        }
    }
}

impl<N: fmt::Debug> std::error::Error for DagError<N> {}

/// A [`Dag`] could not be read from, or written to, a frame.
#[derive(Debug)]
pub enum DagFrameError {
    Frame(PolarsError),
    Dag(DagError<String>),
    /// A node name was null.
    NullNode {
        row: usize,
    },
    /// The edges lead back to themselves; these nodes are on a cycle.
    Cyclic {
        nodes: Vec<String>,
    },
    /// Keys that are not nodes of the DAG.
    UnknownKeys {
        keys: Vec<String>,
    },
}

impl fmt::Display for DagFrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Frame(e) => write!(f, "dag frame: {e}"),
            Self::Dag(e) => write!(f, "dag frame: {e}"),
            Self::NullNode { row } => write!(f, "dag frame: row {row} has a null `node`"),
            Self::Cyclic { nodes } => write!(f, "dag frame: not acyclic, through {nodes:?}"),
            Self::UnknownKeys { keys } => write!(f, "dag frame: not nodes of the DAG: {keys:?}"),
        }
    }
}

impl std::error::Error for DagFrameError {}

impl From<PolarsError> for DagFrameError {
    fn from(e: PolarsError) -> Self {
        Self::Frame(e)
    }
}

impl From<DagError<String>> for DagFrameError {
    fn from(e: DagError<String>) -> Self {
        Self::Dag(e)
    }
}

/// A directed acyclic graph, acyclic by construction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dag<N> {
    /// Every node, with the nodes directly above it.
    above: BTreeMap<N, BTreeSet<N>>,
    /// Every node, with the nodes directly below it.
    below: BTreeMap<N, BTreeSet<N>>,
}

impl<N> Default for Dag<N> {
    fn default() -> Self {
        Self {
            above: BTreeMap::new(),
            below: BTreeMap::new(),
        }
    }
}

impl<N: Ord + Clone> Dag<N> {
    pub fn new() -> Self {
        Self::default()
    }

    /// A DAG from `node -> above` edges; the nodes are the edges' ends.
    pub fn from_edges(edges: impl IntoIterator<Item = (N, N)>) -> Result<Self, DagError<N>> {
        let mut dag = Self::new();
        for (node, above) in edges {
            dag.add_edge(node, above)?;
        }
        Ok(dag)
    }

    /// A DAG from the adjacency [`graph`](super::graph) uses (`node -> nodes above`).
    pub fn from_graph(graph: &BTreeMap<N, BTreeSet<N>>) -> Result<Self, DagError<N>> {
        let mut dag = Self::new();
        for (node, aboves) in graph {
            dag.add_node(node.clone());
            for above in aboves {
                dag.add_edge(node.clone(), above.clone())?;
            }
        }
        Ok(dag)
    }

    pub fn add_node(&mut self, node: N) {
        self.above.entry(node.clone()).or_default();
        self.below.entry(node).or_default();
    }

    /// Put `node` below `above`, adding either if new. The edge that would close
    /// a cycle is refused and the DAG is left as it was.
    pub fn add_edge(&mut self, node: N, above: N) -> Result<(), DagError<N>> {
        if node == above {
            return Err(DagError::SelfLoop(node));
        }
        // `node -> above` closes a cycle exactly when `above` already reaches `node`.
        if let Some(mut path) = self.path(&above, &node) {
            // `path` runs above, ..., node: with the new edge in front it is the cycle.
            path.insert(0, node);
            return Err(DagError::Cycle(path));
        }
        self.add_node(node.clone());
        self.add_node(above.clone());
        self.above
            .get_mut(&node)
            .expect("added")
            .insert(above.clone());
        self.below.get_mut(&above).expect("added").insert(node);
        Ok(())
    }

    pub fn contains(&self, node: &N) -> bool {
        self.above.contains_key(node)
    }

    pub fn len(&self) -> usize {
        self.above.len()
    }

    pub fn is_empty(&self) -> bool {
        self.above.is_empty()
    }

    /// Every node, in order.
    pub fn nodes(&self) -> impl Iterator<Item = &N> {
        self.above.keys()
    }

    /// Every `(node, above)` edge, in order.
    pub fn edges(&self) -> Vec<(N, N)> {
        self.above
            .iter()
            .flat_map(|(node, aboves)| aboves.iter().map(|above| (node.clone(), above.clone())))
            .collect()
    }

    /// The adjacency in [`graph`](super::graph)'s form: `node -> nodes directly above`.
    pub fn as_graph(&self) -> &BTreeMap<N, BTreeSet<N>> {
        &self.above
    }

    /// The nodes directly above `node`.
    pub fn above(&self, node: &N) -> impl Iterator<Item = &N> {
        self.above.get(node).into_iter().flatten()
    }

    /// The nodes directly below `node`.
    pub fn below(&self, node: &N) -> impl Iterator<Item = &N> {
        self.below.get(node).into_iter().flatten()
    }

    /// Nodes with nothing above them.
    pub fn roots(&self) -> Vec<N> {
        self.above
            .iter()
            .filter(|(_, aboves)| aboves.is_empty())
            .map(|(node, _)| node.clone())
            .collect()
    }

    /// Nodes with nothing below them.
    pub fn leaves(&self) -> Vec<N> {
        self.below
            .iter()
            .filter(|(_, belows)| belows.is_empty())
            .map(|(node, _)| node.clone())
            .collect()
    }

    /// Everything above `node`, transitively; not `node` itself.
    pub fn ancestors(&self, node: &N) -> BTreeSet<N> {
        Self::reachable(&self.above, node)
    }

    /// Everything below `node`, transitively; not `node` itself.
    pub fn descendants(&self, node: &N) -> BTreeSet<N> {
        Self::reachable(&self.below, node)
    }

    /// Whether `from` is `to` or below it: following edges upward from `from` gets
    /// to `to`. For a hierarchy, "`from` is a kind of `to`". False for unknown nodes.
    pub fn reaches(&self, from: &N, to: &N) -> bool {
        self.contains(from)
            && self.contains(to)
            && (from == to || self.ancestors(from).contains(to))
    }

    /// The lowest nodes above both `a` and `b` (each counting as above itself):
    /// NLTK's `lowest_common_hypernyms`. One node when the hierarchy is tree-like;
    /// several when it is not; none when they share nothing.
    pub fn lowest_common_above(&self, a: &N, b: &N) -> BTreeSet<N> {
        let common = self.common(a, b, &self.above);
        common
            .iter()
            .filter(|node| self.descendants(node).is_disjoint(&common))
            .cloned()
            .collect()
    }

    /// The highest nodes below both `a` and `b` (each counting as below itself):
    /// the most general thing that is both. In a type hierarchy this is what
    /// unifying two sorts yields: one sort is the unifier, none is a clash, and
    /// more than one means the hierarchy is not bounded complete.
    pub fn greatest_common_below(&self, a: &N, b: &N) -> BTreeSet<N> {
        let common = self.common(a, b, &self.below);
        common
            .iter()
            .filter(|node| self.ancestors(node).is_disjoint(&common))
            .cloned()
            .collect()
    }

    /// Every node once, with everything above a node before it: roots first, ties
    /// in node order.
    pub fn topological_order(&self) -> Vec<N> {
        self.layers().into_iter().flatten().collect()
    }

    /// Every node once, everything above a node before it, and among the nodes that are ready the
    /// one with the lowest `rank` first (a node without a rank goes last, in node order). With
    /// ranks that are the order things were written in, a node moves only as far as it must to
    /// follow what is above it.
    pub fn order_by(&self, rank: &BTreeMap<N, usize>) -> Vec<N> {
        use std::cmp::Reverse;
        use std::collections::BinaryHeap;
        let rank_of = |node: &N| rank.get(node).copied().unwrap_or(usize::MAX);
        let mut waiting: BTreeMap<&N, usize> = self
            .above
            .iter()
            .map(|(node, aboves)| (node, aboves.len()))
            .collect();
        let mut ready: BinaryHeap<Reverse<(usize, &N)>> = waiting
            .iter()
            .filter(|(_, count)| **count == 0)
            .map(|(node, _)| Reverse((rank_of(node), *node)))
            .collect();
        let mut order = Vec::with_capacity(self.above.len());
        while let Some(Reverse((_, node))) = ready.pop() {
            order.push(node.clone());
            for below in &self.below[node] {
                let count = waiting.get_mut(below).expect("known node");
                *count -= 1;
                if *count == 0 {
                    ready.push(Reverse((rank_of(below), below)));
                }
            }
        }
        order
    }

    /// The nodes in layers: layer 0 is the roots, and a node sits one layer past
    /// the deepest node above it. Nodes in one layer do not depend on each other,
    /// so they could run together.
    pub fn layers(&self) -> Vec<Vec<N>> {
        let mut waiting: BTreeMap<&N, usize> = self
            .above
            .iter()
            .map(|(node, aboves)| (node, aboves.len()))
            .collect();
        let mut layer: Vec<&N> = waiting
            .iter()
            .filter(|(_, count)| **count == 0)
            .map(|(node, _)| *node)
            .collect();
        let mut layers = Vec::new();
        while !layer.is_empty() {
            let mut next = BTreeSet::new();
            for node in &layer {
                for below in &self.below[*node] {
                    let count = waiting.get_mut(below).expect("known node");
                    *count -= 1;
                    if *count == 0 {
                        next.insert(below);
                    }
                }
            }
            layers.push(layer.iter().map(|node| (*node).clone()).collect());
            layer = next.into_iter().collect();
        }
        layers
    }

    fn reachable(adjacent: &BTreeMap<N, BTreeSet<N>>, from: &N) -> BTreeSet<N> {
        let mut seen = BTreeSet::new();
        let mut stack: Vec<&N> = adjacent.get(from).into_iter().flatten().collect();
        while let Some(node) = stack.pop() {
            if seen.insert(node.clone()) {
                stack.extend(adjacent.get(node).into_iter().flatten());
            }
        }
        seen
    }

    /// What both `a` and `b` reach along `adjacent`, each counting as reaching itself.
    fn common(&self, a: &N, b: &N, adjacent: &BTreeMap<N, BTreeSet<N>>) -> BTreeSet<N> {
        if !self.contains(a) || !self.contains(b) {
            return BTreeSet::new();
        }
        let mut from_a = Self::reachable(adjacent, a);
        from_a.insert(a.clone());
        let mut from_b = Self::reachable(adjacent, b);
        from_b.insert(b.clone());
        from_a.intersection(&from_b).cloned().collect()
    }

    /// The nodes from `from` up to `to`, inclusive, if `from` reaches `to`.
    fn path(&self, from: &N, to: &N) -> Option<Vec<N>> {
        if !self.contains(from) || !self.contains(to) {
            return None;
        }
        let mut came_from: BTreeMap<&N, &N> = BTreeMap::new();
        let mut stack: Vec<&N> = vec![from];
        let mut seen: BTreeSet<&N> = BTreeSet::from([from]);
        while let Some(node) = stack.pop() {
            if node == to {
                let mut path = vec![node.clone()];
                let mut at = node;
                while let Some(prev) = came_from.get(at) {
                    path.push((*prev).clone());
                    at = prev;
                }
                path.reverse();
                return Some(path);
            }
            for above in self.above(node) {
                if seen.insert(above) {
                    came_from.insert(above, node);
                    stack.push(above);
                }
            }
        }
        None
    }
}

impl Dag<String> {
    /// The DAG as a table: one `(node, above)` row per edge, and `(root, null)` for
    /// each root, in node order.
    pub fn to_frame(&self) -> Result<GDSDataFrame, DagFrameError> {
        let mut nodes = Vec::new();
        let mut aboves: Vec<Option<String>> = Vec::new();
        for (node, set) in &self.above {
            if set.is_empty() {
                nodes.push(node.clone());
                aboves.push(None);
            }
            for above in set {
                nodes.push(node.clone());
                aboves.push(Some(above.clone()));
            }
        }
        let height = nodes.len();
        let frame = DataFrame::new(
            height,
            vec![
                Series::new(DAG_NODE_COLUMN.into(), nodes).into(),
                Series::new(DAG_ABOVE_COLUMN.into(), aboves).into(),
            ],
        )?;
        Ok(GDSDataFrame::new(frame))
    }

    /// The DAG a [`Dag::to_frame`] table describes. A cycle in the rows is refused.
    pub fn from_frame(frame: &GDSDataFrame) -> Result<Self, DagFrameError> {
        let node_column = frame.get_column(DAG_NODE_COLUMN)?;
        let above_column = frame.get_column(DAG_ABOVE_COLUMN)?;
        let node_column = node_column.str()?;
        let above_column = above_column.str()?;
        let mut dag = Self::new();
        for (row, (node, above)) in node_column.iter().zip(above_column.iter()).enumerate() {
            let node = node.ok_or(DagFrameError::NullNode { row })?;
            match above {
                Some(above) => dag.add_edge(node.to_string(), above.to_string())?,
                None => dag.add_node(node.to_string()),
            }
        }
        Ok(dag)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataset::core::graph::{invert_graph, transitive_closure};

    fn s(text: &str) -> String {
        text.to_string()
    }

    fn set(items: &[&str]) -> BTreeSet<String> {
        items.iter().map(|item| s(item)).collect()
    }

    /// dog, bat < mammal < animal < thing;  bat < flier < thing.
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

    #[test]
    fn edges_make_the_nodes_and_a_node_may_have_several_aboves() {
        let dag = animals();

        assert_eq!(dag.len(), 6);
        assert_eq!(dag.roots(), [s("thing")]);
        assert_eq!(dag.leaves(), [s("bat"), s("dog")]);
        assert_eq!(
            dag.above(&s("bat")).cloned().collect::<Vec<_>>(),
            [s("flier"), s("mammal")]
        );
        assert_eq!(
            dag.below(&s("thing")).cloned().collect::<Vec<_>>(),
            [s("animal"), s("flier")]
        );
    }

    #[test]
    fn ancestors_descendants_and_reaches_follow_edges_transitively() {
        let dag = animals();

        assert_eq!(
            dag.ancestors(&s("dog")),
            set(&["mammal", "animal", "thing"])
        );
        assert_eq!(
            dag.descendants(&s("animal")),
            set(&["mammal", "dog", "bat"])
        );
        assert!(dag.reaches(&s("bat"), &s("thing")));
        assert!(dag.reaches(&s("bat"), &s("bat")));
        assert!(!dag.reaches(&s("dog"), &s("flier")));
        assert!(!dag.reaches(&s("thing"), &s("dog")));
        assert!(!dag.reaches(&s("unknown"), &s("unknown")));
    }

    #[test]
    fn a_cycle_is_refused_at_the_edge_that_closes_it_and_leaves_the_dag_unchanged() {
        let mut dag = Dag::from_edges([(s("a"), s("b")), (s("b"), s("c"))]).expect("chain");
        let before = dag.clone();

        let error = dag.add_edge(s("c"), s("a")).expect_err("closes a cycle");

        // c -> a -> b -> c
        assert_eq!(error, DagError::Cycle(vec![s("c"), s("a"), s("b"), s("c")]));
        assert_eq!(dag, before);
        assert_eq!(
            dag.add_edge(s("a"), s("a")).expect_err("self loop"),
            DagError::SelfLoop(s("a"))
        );
        assert!(Dag::from_edges([(s("x"), s("y")), (s("y"), s("x"))]).is_err());
    }

    #[test]
    fn lowest_common_above_is_the_nearest_shared_ancestor() {
        let dag = animals();

        assert_eq!(
            dag.lowest_common_above(&s("dog"), &s("bat")),
            set(&["mammal"])
        );
        // each counts as above itself
        assert_eq!(
            dag.lowest_common_above(&s("dog"), &s("mammal")),
            set(&["mammal"])
        );
        // dog and flier meet only at the top
        assert_eq!(
            dag.lowest_common_above(&s("dog"), &s("flier")),
            set(&["thing"])
        );
        assert!(dag.lowest_common_above(&s("dog"), &s("unknown")).is_empty());
    }

    #[test]
    fn greatest_common_below_is_what_unifying_two_sorts_yields() {
        let dag = animals();

        // mammal and flier are both true of bat, and only of bat
        assert_eq!(
            dag.greatest_common_below(&s("mammal"), &s("flier")),
            set(&["bat"])
        );
        // a sort and one below it unify to the lower
        assert_eq!(
            dag.greatest_common_below(&s("animal"), &s("dog")),
            set(&["dog"])
        );
        // dog and flier have nothing in common below: a clash
        assert!(dag.greatest_common_below(&s("dog"), &s("flier")).is_empty());
    }

    #[test]
    fn greatest_common_below_names_every_candidate_when_there_is_no_unique_one() {
        // x and y are each below both p and q: p and q have two maximal common
        // subsorts, so this hierarchy is not bounded complete.
        let dag = Dag::from_edges([
            (s("x"), s("p")),
            (s("x"), s("q")),
            (s("y"), s("p")),
            (s("y"), s("q")),
        ])
        .expect("acyclic");

        assert_eq!(
            dag.greatest_common_below(&s("p"), &s("q")),
            set(&["x", "y"])
        );
    }

    #[test]
    fn topological_order_puts_everything_after_what_is_above_it() {
        let dag = animals();
        let order = dag.topological_order();

        assert_eq!(order.len(), dag.len());
        for (node, above) in dag.edges() {
            let at = |name: &String| order.iter().position(|n| n == name).expect("listed");
            assert!(at(&above) < at(&node), "{above} before {node}");
        }
        assert_eq!(
            dag.layers(),
            [
                vec![s("thing")],
                vec![s("animal"), s("flier")],
                vec![s("mammal")],
                vec![s("bat"), s("dog")],
            ]
        );
    }

    #[test]
    fn a_node_sits_one_layer_past_the_deepest_node_above_it() {
        // c is below both a (layer 0) and b (layer 1): layer 2.
        let dag = Dag::from_edges([(s("b"), s("a")), (s("c"), s("a")), (s("c"), s("b"))])
            .expect("acyclic");

        assert_eq!(dag.layers(), [vec![s("a")], vec![s("b")], vec![s("c")]]);
    }

    #[test]
    fn the_adjacency_is_the_graph_module_s_and_its_functions_apply() {
        let dag = animals();

        let closure = transitive_closure(dag.as_graph(), false);
        for node in dag.nodes() {
            assert_eq!(closure[node], dag.ancestors(node), "closure of {node}");
        }

        let inverted = invert_graph(dag.as_graph());
        assert_eq!(inverted[&s("mammal")], set(&["dog", "bat"]));

        assert_eq!(Dag::from_graph(dag.as_graph()).expect("acyclic"), dag);
    }

    #[test]
    fn a_dag_is_a_dataframe_and_comes_back_from_one() {
        let mut dag = animals();
        dag.add_node(s("loner"));

        let frame = dag.to_frame().expect("frame");

        // six edges' worth of rows: 6 edges + roots (thing, loner) as null rows
        assert_eq!(frame.shape(), (8, 2));
        assert_eq!(frame.column_names(), [DAG_NODE_COLUMN, DAG_ABOVE_COLUMN]);
        assert_eq!(Dag::from_frame(&frame).expect("dag"), dag);
    }

    #[test]
    fn a_frame_with_a_cycle_or_a_missing_column_is_refused() {
        let cyclic = DataFrame::new(
            2,
            vec![
                Series::new(DAG_NODE_COLUMN.into(), [s("a"), s("b")]).into(),
                Series::new(DAG_ABOVE_COLUMN.into(), [Some(s("b")), Some(s("a"))]).into(),
            ],
        )
        .expect("frame");
        assert!(matches!(
            Dag::from_frame(&GDSDataFrame::new(cyclic)),
            Err(DagFrameError::Dag(DagError::Cycle(_)))
        ));

        let missing = DataFrame::new(
            1,
            vec![Series::new(DAG_NODE_COLUMN.into(), [s("a")]).into()],
        )
        .expect("frame");
        assert!(matches!(
            Dag::from_frame(&GDSDataFrame::new(missing)),
            Err(DagFrameError::Frame(_))
        ));
    }
}
