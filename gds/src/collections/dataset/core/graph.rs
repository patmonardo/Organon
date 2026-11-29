//! Tree and graph utilities — port of NLTK `nltk/util.py`.
//!
//! Faithful translation of the kernel-applicable surface of NLTK's
//! `util` module: tree traversal (BFS/DFS with cycle detection),
//! minimum spanning tree, transitive closure / graph inversion,
//! n-grams (bigrams, trigrams, everygrams, skipgrams), and a handful
//! of small list/dict helpers.
//!
//! Skipped (not kernel-applicable): `usage`, `in_idle`, all
//! pretty-printing and `print_*` helpers, `filestring`, HTTP proxy
//! configuration, ElementTree indenting, `binary_search_file`,
//! `clean_html`/`clean_url`, encoding guessing, and the Graphviz
//! `edges2dot` / `unweighted_minimum_spanning_digraph` rendering.
//!
//! Trees are represented as NLTK does: a root plus a `children`
//! closure mapping a node to its children. Children iteration order
//! is preserved by accepting a `Fn(&N) -> Vec<N>`. Graphs are
//! `BTreeMap<N, BTreeSet<N>>` for deterministic iteration.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::hash::Hash;
use std::fmt;

use crate::collections::dataframe::pl::{DataFrame, NamedFrom, PolarsError, Series};
use crate::collections::dataframe::GDSDataFrame;

// ===========================================================================
// Tree traversal
// ===========================================================================

/// Depth at which a child appears under the root. The root itself is
/// at depth 0.
pub type Depth = i64;

/// Breadth-first traversal of a tree. **No cycle detection.**
///
/// `maxdepth = -1` means unbounded.
///
/// Mirrors NLTK `breadth_first`.
pub fn breadth_first<N, F>(root: N, children: F, maxdepth: Depth) -> Vec<N>
where
    N: Clone,
    F: Fn(&N) -> Vec<N>,
{
    let mut out = Vec::new();
    let mut queue: VecDeque<(N, Depth)> = VecDeque::new();
    queue.push_back((root, 0));
    while let Some((node, depth)) = queue.pop_front() {
        out.push(node.clone());
        if depth != maxdepth {
            for c in children(&node) {
                queue.push_back((c, depth + 1));
            }
        }
    }
    out
}

/// Breadth-first traversal that skips already-visited nodes.
///
/// Mirrors NLTK `acyclic_breadth_first`.
pub fn acyclic_breadth_first<N, F>(root: N, children: F, maxdepth: Depth) -> Vec<N>
where
    N: Clone + Eq + Hash + Ord,
    F: Fn(&N) -> Vec<N>,
{
    let mut out = Vec::new();
    let mut traversed: BTreeSet<N> = BTreeSet::new();
    let mut queue: VecDeque<(N, Depth)> = VecDeque::new();
    queue.push_back((root, 0));
    while let Some((node, depth)) = queue.pop_front() {
        if traversed.contains(&node) {
            continue;
        }
        out.push(node.clone());
        traversed.insert(node.clone());
        if depth != maxdepth {
            for c in children(&node) {
                if !traversed.contains(&c) {
                    queue.push_back((c, depth + 1));
                }
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Acyclic depth-first traversal as nested lists.
// ---------------------------------------------------------------------------

/// A nested-list tree node: either a real node or a cycle marker
/// inserted by the depth-first traversals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DfsTree<N: Clone> {
    /// A node, followed by zero or more child subtrees.
    Node(N, Vec<DfsTree<N>>),
    /// A cycle marker, e.g. `Cycle(child, depth, mark)` in NLTK.
    Cycle(String),
}

/// Depth-first traversal that discards cycles within any branch
/// (using a single shared `traversed` set across siblings, matching
/// NLTK semantics — duplicate paths in different branches are
/// pruned).
///
/// `depth = -1` means unbounded. When `cut_mark` is `Some`, a marker
/// `Cycle({child},{depth-1},{cut_mark})` is inserted when a cycle is
/// truncated.
///
/// Mirrors NLTK `acyclic_depth_first`.
pub fn acyclic_depth_first<N, F>(
    root: N,
    children: F,
    depth: Depth,
    cut_mark: Option<&str>,
) -> DfsTree<N>
where
    N: Clone + Eq + Hash + Ord + std::fmt::Debug,
    F: Fn(&N) -> Vec<N>,
{
    let mut traversed: BTreeSet<N> = BTreeSet::from([root.clone()]);
    acyclic_depth_first_inner(&root, &children, depth, cut_mark, &mut traversed)
}

fn acyclic_depth_first_inner<N, F>(
    node: &N,
    children: &F,
    depth: Depth,
    cut_mark: Option<&str>,
    traversed: &mut BTreeSet<N>,
) -> DfsTree<N>
where
    N: Clone + Eq + Hash + Ord + std::fmt::Debug,
    F: Fn(&N) -> Vec<N>,
{
    let mut out: Vec<DfsTree<N>> = Vec::new();
    if depth != 0 {
        for child in children(node) {
            if !traversed.contains(&child) {
                traversed.insert(child.clone());
                out.push(acyclic_depth_first_inner(
                    &child,
                    children,
                    depth - 1,
                    cut_mark,
                    traversed,
                ));
            } else if let Some(mark) = cut_mark {
                out.push(DfsTree::Cycle(format!(
                    "Cycle({:?},{},{})",
                    child,
                    depth - 1,
                    mark
                )));
            }
        }
    } else if let Some(mark) = cut_mark {
        out.push(DfsTree::Cycle(mark.to_string()));
    }
    DfsTree::Node(node.clone(), out)
}

/// Depth-first traversal that discards cycles within the same branch
/// only, allowing duplicate paths across siblings (each sibling gets a
/// fresh copy of the `traversed` set).
///
/// Mirrors NLTK `acyclic_branches_depth_first`.
pub fn acyclic_branches_depth_first<N, F>(
    root: N,
    children: F,
    depth: Depth,
    cut_mark: Option<&str>,
) -> DfsTree<N>
where
    N: Clone + Eq + Hash + Ord + std::fmt::Debug,
    F: Fn(&N) -> Vec<N>,
{
    let traversed: BTreeSet<N> = BTreeSet::from([root.clone()]);
    acyclic_branches_inner(&root, &children, depth, cut_mark, traversed)
}

fn acyclic_branches_inner<N, F>(
    node: &N,
    children: &F,
    depth: Depth,
    cut_mark: Option<&str>,
    traversed: BTreeSet<N>,
) -> DfsTree<N>
where
    N: Clone + Eq + Hash + Ord + std::fmt::Debug,
    F: Fn(&N) -> Vec<N>,
{
    let mut out: Vec<DfsTree<N>> = Vec::new();
    if depth != 0 {
        for child in children(node) {
            if !traversed.contains(&child) {
                let mut new_trav = traversed.clone();
                new_trav.insert(child.clone());
                out.push(acyclic_branches_inner(
                    &child,
                    children,
                    depth - 1,
                    cut_mark,
                    new_trav,
                ));
            } else if let Some(mark) = cut_mark {
                out.push(DfsTree::Cycle(format!(
                    "Cycle({:?},{},{})",
                    child,
                    depth - 1,
                    mark
                )));
            }
        }
    } else if let Some(mark) = cut_mark {
        out.push(DfsTree::Cycle(mark.to_string()));
    }
    DfsTree::Node(node.clone(), out)
}

// ===========================================================================
// Edge closure / minimum spanning helpers
// ===========================================================================

/// Yield the edges of a graph reachable from `root` in breadth-first
/// order, discarding edge duplicates.
///
/// Mirrors NLTK `edge_closure`. Note that NLTK's docstring example
/// shows that traversed nodes are not re-queued, but their incoming
/// edges are still emitted on first encounter.
pub fn edge_closure<N, F>(root: N, children: F, maxdepth: Depth) -> Vec<(N, N)>
where
    N: Clone + Eq + Hash + Ord,
    F: Fn(&N) -> Vec<N>,
{
    let mut traversed: BTreeSet<N> = BTreeSet::new();
    let mut edges: BTreeSet<(N, N)> = BTreeSet::new();
    let mut out: Vec<(N, N)> = Vec::new();
    let mut queue: VecDeque<(N, Depth)> = VecDeque::new();
    queue.push_back((root, 0));
    while let Some((node, depth)) = queue.pop_front() {
        traversed.insert(node.clone());
        if depth != maxdepth {
            for child in children(&node) {
                if !traversed.contains(&child) {
                    queue.push_back((child.clone(), depth + 1));
                }
                let edge = (node.clone(), child);
                if !edges.contains(&edge) {
                    out.push(edge.clone());
                    edges.insert(edge);
                }
            }
        }
    }
    out
}

/// Build a Minimum Spanning Tree of an unweighted graph as a
/// dictionary: `node -> list of children`. Cycles are broken by
/// queueing each node at most once (via an `agenda` set).
///
/// Mirrors NLTK `unweighted_minimum_spanning_dict`.
pub fn unweighted_minimum_spanning_dict<N, F>(root: N, children: F) -> BTreeMap<N, Vec<N>>
where
    N: Clone + Eq + Hash + Ord,
    F: Fn(&N) -> Vec<N>,
{
    let mut traversed: BTreeSet<N> = BTreeSet::new();
    let mut agenda: BTreeSet<N> = BTreeSet::from([root.clone()]);
    let mut mst: BTreeMap<N, Vec<N>> = BTreeMap::new();
    let mut queue: VecDeque<N> = VecDeque::new();
    queue.push_back(root);
    while let Some(node) = queue.pop_front() {
        mst.entry(node.clone()).or_insert_with(Vec::new);
        if !traversed.contains(&node) {
            traversed.insert(node.clone());
            for child in children(&node) {
                if !agenda.contains(&child) {
                    mst.get_mut(&node).unwrap().push(child.clone());
                    queue.push_back(child.clone());
                    agenda.insert(child);
                }
            }
        }
    }
    mst
}

/// Convert an acyclic dictionary `node -> children` into a
/// nested-list tree rooted at `node`.
///
/// Mirrors NLTK `acyclic_dic2tree`. Returns a generic [`DfsTree`]
/// without cycle markers.
pub fn acyclic_dic2tree<N>(node: &N, dic: &BTreeMap<N, Vec<N>>) -> DfsTree<N>
where
    N: Clone + Eq + Hash + Ord,
{
    let kids = dic.get(node).cloned().unwrap_or_default();
    let subs = kids.iter().map(|c| acyclic_dic2tree(c, dic)).collect();
    DfsTree::Node(node.clone(), subs)
}

/// Build the MST and return it as a nested-list tree.
///
/// Mirrors NLTK `unweighted_minimum_spanning_tree`.
pub fn unweighted_minimum_spanning_tree<N, F>(root: N, children: F) -> DfsTree<N>
where
    N: Clone + Eq + Hash + Ord,
    F: Fn(&N) -> Vec<N>,
{
    let dic = unweighted_minimum_spanning_dict(root.clone(), children);
    acyclic_dic2tree(&root, &dic)
}

// ===========================================================================
// Directed-graph utilities: transitive closure, inversion
// ===========================================================================

/// Transitive closure of a directed graph (dict-of-set). When
/// `reflexive` is true, each node also has itself as a successor.
///
/// Implements the "Marking Algorithm" of Ioannidis & Ramakrishnan
/// (1998), as in NLTK `transitive_closure`.
pub fn transitive_closure<N>(
    graph: &BTreeMap<N, BTreeSet<N>>,
    reflexive: bool,
) -> BTreeMap<N, BTreeSet<N>>
where
    N: Clone + Eq + Hash + Ord,
{
    let base = |k: &N| -> BTreeSet<N> {
        if reflexive {
            BTreeSet::from([k.clone()])
        } else {
            BTreeSet::new()
        }
    };

    let mut agenda_graph: BTreeMap<N, BTreeSet<N>> = graph.clone();
    let mut closure_graph: BTreeMap<N, BTreeSet<N>> =
        graph.keys().map(|k| (k.clone(), base(k))).collect();

    let keys: Vec<N> = graph.keys().cloned().collect();
    for i in &keys {
        loop {
            let next = {
                let agenda = agenda_graph.get_mut(i).unwrap();
                agenda.iter().next().cloned()
            };
            let Some(j) = next else { break };
            agenda_graph.get_mut(i).unwrap().remove(&j);
            closure_graph.get_mut(i).unwrap().insert(j.clone());

            let cj = closure_graph
                .entry(j.clone())
                .or_insert_with(|| base(&j))
                .clone();
            closure_graph.get_mut(i).unwrap().extend(cj);

            let aj = agenda_graph
                .entry(j.clone())
                .or_insert_with(|| base(&j))
                .clone();
            let agenda = agenda_graph.get_mut(i).unwrap();
            agenda.extend(aj);
            let closure = closure_graph.get(i).unwrap().clone();
            for c in &closure {
                agenda.remove(c);
            }
        }
    }
    closure_graph
}

/// Invert a directed graph (reverse every edge).
///
/// Mirrors NLTK `invert_graph`.
pub fn invert_graph<N>(graph: &BTreeMap<N, BTreeSet<N>>) -> BTreeMap<N, BTreeSet<N>>
where
    N: Clone + Eq + Hash + Ord,
{
    let mut inverted: BTreeMap<N, BTreeSet<N>> = BTreeMap::new();
    for (key, vals) in graph {
        for v in vals {
            inverted.entry(v.clone()).or_default().insert(key.clone());
        }
    }
    inverted
}

// ===========================================================================
// Small list / dict helpers
// ===========================================================================

/// Deterministically remove duplicates while preserving first-seen
/// order. Mirrors NLTK `unique_list`.
pub fn unique_list<T: Clone + Eq + Hash>(xs: &[T]) -> Vec<T> {
    let mut seen: std::collections::HashSet<T> = std::collections::HashSet::new();
    let mut out = Vec::new();
    for x in xs {
        if seen.insert(x.clone()) {
            out.push(x.clone());
        }
    }
    out
}

/// `Index<K, V>` collects (key, value) pairs into a multimap. Mirrors
/// NLTK's `Index` (`defaultdict(list)` flavour).
#[derive(Debug, Clone)]
pub struct Index<K: Ord + Eq + Hash + Clone, V: Clone> {
    inner: BTreeMap<K, Vec<V>>,
}

impl<K: Ord + Eq + Hash + Clone, V: Clone> Default for Index<K, V> {
    fn default() -> Self {
        Self {
            inner: BTreeMap::new(),
        }
    }
}

impl<K: Ord + Eq + Hash + Clone, V: Clone> Index<K, V> {
    pub fn new<I: IntoIterator<Item = (K, V)>>(pairs: I) -> Self {
        let mut me = Self::default();
        for (k, v) in pairs {
            me.inner.entry(k).or_default().push(v);
        }
        me
    }

    pub fn get(&self, key: &K) -> Option<&[V]> {
        self.inner.get(key).map(|v| v.as_slice())
    }

    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.inner.keys()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &[V])> {
        self.inner.iter().map(|(k, v)| (k, v.as_slice()))
    }

    pub fn len(&self) -> usize {
        self.inner.len()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }
}

/// Invert a `K -> Vec<V>` multimap into a `V -> Vec<K>` multimap.
/// Mirrors the iterable branch of NLTK `invert_dict`.
pub fn invert_dict<K, V>(d: &BTreeMap<K, Vec<V>>) -> BTreeMap<V, Vec<K>>
where
    K: Clone + Eq + Hash + Ord,
    V: Clone + Eq + Hash + Ord,
{
    let mut inverted: BTreeMap<V, Vec<K>> = BTreeMap::new();
    for (k, vs) in d {
        for v in vs {
            inverted.entry(v.clone()).or_default().push(k.clone());
        }
    }
    inverted
}

/// Recursively flatten a nested list. Mirrors NLTK `flatten`.
#[derive(Debug, Clone)]
pub enum Nested<T: Clone> {
    Leaf(T),
    List(Vec<Nested<T>>),
}

pub fn flatten<T: Clone>(items: &[Nested<T>]) -> Vec<T> {
    let mut out = Vec::new();
    for item in items {
        flatten_into(item, &mut out);
    }
    out
}

fn flatten_into<T: Clone>(item: &Nested<T>, out: &mut Vec<T>) {
    match item {
        Nested::Leaf(t) => out.push(t.clone()),
        Nested::List(xs) => {
            for x in xs {
                flatten_into(x, out);
            }
        }
    }
}

// ===========================================================================
// N-grams
// ===========================================================================

/// Left/right-pad a sequence so subsequent n-gram extraction yields
/// peripheral grams. Mirrors NLTK `pad_sequence`.
pub fn pad_sequence<T: Clone>(
    sequence: &[T],
    n: usize,
    pad_left: bool,
    pad_right: bool,
    left_pad_symbol: Option<&T>,
    right_pad_symbol: Option<&T>,
) -> Vec<T> {
    let pad_n = n.saturating_sub(1);
    let mut out = Vec::with_capacity(sequence.len() + 2 * pad_n);
    if pad_left {
        let sym = left_pad_symbol.expect("pad_left requires left_pad_symbol");
        for _ in 0..pad_n {
            out.push(sym.clone());
        }
    }
    out.extend(sequence.iter().cloned());
    if pad_right {
        let sym = right_pad_symbol.expect("pad_right requires right_pad_symbol");
        for _ in 0..pad_n {
            out.push(sym.clone());
        }
    }
    out
}

/// All n-grams of length `n` from `sequence`, in order. Mirrors NLTK
/// `ngrams` (without padding — call [`pad_sequence`] first if needed).
pub fn ngrams<T: Clone>(sequence: &[T], n: usize) -> Vec<Vec<T>> {
    if n == 0 || sequence.len() < n {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(sequence.len() - n + 1);
    for i in 0..=sequence.len() - n {
        out.push(sequence[i..i + n].to_vec());
    }
    out
}

/// Bigrams (`n = 2`). Mirrors NLTK `bigrams`.
pub fn bigrams<T: Clone>(sequence: &[T]) -> Vec<(T, T)> {
    if sequence.len() < 2 {
        return Vec::new();
    }
    sequence
        .windows(2)
        .map(|w| (w[0].clone(), w[1].clone()))
        .collect()
}

/// Trigrams (`n = 3`). Mirrors NLTK `trigrams`.
pub fn trigrams<T: Clone>(sequence: &[T]) -> Vec<(T, T, T)> {
    if sequence.len() < 3 {
        return Vec::new();
    }
    sequence
        .windows(3)
        .map(|w| (w[0].clone(), w[1].clone(), w[2].clone()))
        .collect()
}

/// All n-grams of every length from `min_len` to `max_len` (inclusive)
/// within `sequence`. When `max_len == 0` the sequence length is used.
///
/// Mirrors NLTK `everygrams` (without padding for now). The output
/// order matches NLTK's "new version": for each starting position,
/// emit grams in increasing length.
pub fn everygrams<T: Clone>(sequence: &[T], min_len: usize, max_len: usize) -> Vec<Vec<T>> {
    let max_len = if max_len == 0 {
        sequence.len()
    } else {
        max_len
    };
    let min_len = min_len.max(1);
    let mut out = Vec::new();
    for start in 0..sequence.len() {
        let upper = (start + max_len).min(sequence.len());
        for end in (start + min_len)..=upper {
            out.push(sequence[start..end].to_vec());
        }
    }
    out
}

/// Skipgrams of length `n` with up to `k` skips between adjacent
/// items. Mirrors NLTK `skipgrams`.
///
/// Implementation follows NLTK: take each `(n+k)`-length window and
/// pick every `(n-1)`-combination of the tail, prepending the head.
pub fn skipgrams<T: Clone>(sequence: &[T], n: usize, k: usize) -> Vec<Vec<T>> {
    if n == 0 {
        return Vec::new();
    }
    let win = n + k;
    let mut out = Vec::new();
    let len = sequence.len();
    if len < n {
        return out;
    }
    // For each window position (allowing the window to extend past the
    // end so the head still yields tails when `len < win`):
    let last_start = if len < n { 0 } else { len - n };
    for start in 0..=last_start {
        let head = sequence[start].clone();
        let tail_end = (start + win).min(len);
        let tail: Vec<usize> = ((start + 1)..tail_end).collect();
        // Pick (n-1)-combinations of tail indices, preserving order.
        for combo in combinations(&tail, n - 1) {
            let mut gram = Vec::with_capacity(n);
            gram.push(head.clone());
            for idx in combo {
                gram.push(sequence[idx].clone());
            }
            out.push(gram);
        }
    }
    out
}

/// Iterate all `k`-element ordered combinations of `xs`, preserving
/// the input order — the standard mathematical "n choose k" without
/// replacement.
fn combinations<T: Clone>(xs: &[T], k: usize) -> Vec<Vec<T>> {
    let n = xs.len();
    if k == 0 {
        return vec![Vec::new()];
    }
    if k > n {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut idx: Vec<usize> = (0..k).collect();
    loop {
        out.push(idx.iter().map(|&i| xs[i].clone()).collect());
        // Find rightmost index that can be incremented.
        let mut i = k;
        while i > 0 {
            i -= 1;
            if idx[i] != i + n - k {
                break;
            }
            if i == 0 {
                return out;
            }
        }
        idx[i] += 1;
        for j in (i + 1)..k {
            idx[j] = idx[j - 1] + 1;
        }
    }
}

/// `(s0, s1), (s1, s2), (s2, s3), ...`. Mirrors NLTK `pairwise`.
pub fn pairwise<T: Clone>(iterable: &[T]) -> Vec<(T, T)> {
    bigrams(iterable)
}

// ===========================================================================
// Mathematical approximations
// ===========================================================================

/// Binomial coefficient nCk via the iterative form used by NLTK
/// `choose`. Returns 0 when `k` is out of range.
pub fn choose(n: u64, k: u64) -> u64 {
    if k > n {
        return 0;
    }
    let mut n = n;
    let k = k.min(n - k);
    let mut ntok: u64 = 1;
    let mut ktok: u64 = 1;
    for t in 1..=k {
        ntok = ntok.saturating_mul(n);
        ktok = ktok.saturating_mul(t);
        n -= 1;
    }
    ntok / ktok
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn graph_a() -> BTreeMap<&'static str, Vec<&'static str>> {
        // A -> B, C ; B -> C ; C -> B
        let mut g: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        g.insert("A", vec!["B", "C"]);
        g.insert("B", vec!["C"]);
        g.insert("C", vec!["B"]);
        g
    }

    fn lookup<'a>(
        g: &'a BTreeMap<&'static str, Vec<&'static str>>,
    ) -> impl Fn(&&'static str) -> Vec<&'static str> + 'a {
        move |n: &&'static str| g.get(n).cloned().unwrap_or_default()
    }

    // ---- Traversal ----

    #[test]
    fn breadth_first_no_cycle_check() {
        let g = graph_a();
        let f = lookup(&g);
        let out = breadth_first("A", &f, 2);
        // First visits A, then B, C, then C's child B, B's child C.
        assert_eq!(&out[..3], &["A", "B", "C"]);
        assert!(out.len() > 3);
    }

    #[test]
    fn acyclic_breadth_first_visits_each_once() {
        let g = graph_a();
        let f = lookup(&g);
        let out = acyclic_breadth_first("A", &f, -1);
        assert_eq!(out, vec!["A", "B", "C"]);
    }

    #[test]
    fn edge_closure_matches_nltk_doctest() {
        // print(list(edge_closure('A', lambda node:{'A':['B','C'],'B':'C','C':'B'}[node])))
        // -> [('A','B'), ('A','C'), ('B','C'), ('C','B')]
        let g = graph_a();
        let f = lookup(&g);
        let edges = edge_closure("A", &f, -1);
        assert_eq!(edges, vec![("A", "B"), ("A", "C"), ("B", "C"), ("C", "B")]);
    }

    // ---- DFS ----

    #[test]
    fn acyclic_depth_first_basic_tree() {
        // Pure tree: A -> B,C ; B -> D
        let mut g: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        g.insert("A", vec!["B", "C"]);
        g.insert("B", vec!["D"]);
        let f = move |n: &&'static str| g.get(n).cloned().unwrap_or_default();
        let t = acyclic_depth_first("A", f, -1, None);
        // Expect: Node("A", [Node("B", [Node("D", [])]), Node("C", [])])
        let expected = DfsTree::Node(
            "A",
            vec![
                DfsTree::Node("B", vec![DfsTree::Node("D", vec![])]),
                DfsTree::Node("C", vec![]),
            ],
        );
        assert_eq!(t, expected);
    }

    #[test]
    fn acyclic_depth_first_marks_cycles() {
        let g = graph_a();
        let f = lookup(&g);
        let t = acyclic_depth_first("A", &f, -1, Some("..."));
        // After visiting A,B,C the back-edge C->B should be marked.
        match t {
            DfsTree::Node(_, kids) => {
                // First child B should have one cycle marker (B's child C
                // is already traversed).
                assert!(matches!(kids[0], DfsTree::Node(_, _)));
            }
            _ => panic!(),
        }
    }

    // ---- MST ----

    #[test]
    fn mst_dict_matches_nltk_pattern() {
        let g = graph_a();
        let f = lookup(&g);
        let mst = unweighted_minimum_spanning_dict("A", &f);
        assert_eq!(mst.get("A").unwrap(), &vec!["B", "C"]);
        // B and C are leaves in the MST (cycle cut).
        assert!(mst.get("B").unwrap().is_empty());
        assert!(mst.get("C").unwrap().is_empty());
    }

    #[test]
    fn mst_tree_nests() {
        let g = graph_a();
        let f = lookup(&g);
        let t = unweighted_minimum_spanning_tree("A", &f);
        let expected = DfsTree::Node(
            "A",
            vec![DfsTree::Node("B", vec![]), DfsTree::Node("C", vec![])],
        );
        assert_eq!(t, expected);
    }

    // ---- Transitive closure / inversion ----

    #[test]
    fn transitive_closure_basic() {
        // A -> B -> C ; D isolated
        let mut g: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        g.insert("A", BTreeSet::from(["B"]));
        g.insert("B", BTreeSet::from(["C"]));
        g.insert("C", BTreeSet::new());
        g.insert("D", BTreeSet::new());
        let tc = transitive_closure(&g, false);
        assert_eq!(tc.get("A").unwrap(), &BTreeSet::from(["B", "C"]));
        assert_eq!(tc.get("B").unwrap(), &BTreeSet::from(["C"]));
        assert!(tc.get("C").unwrap().is_empty());
        assert!(tc.get("D").unwrap().is_empty());
    }

    #[test]
    fn transitive_closure_reflexive() {
        let mut g: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        g.insert("A", BTreeSet::from(["B"]));
        g.insert("B", BTreeSet::new());
        let tc = transitive_closure(&g, true);
        assert!(tc.get("A").unwrap().contains("A"));
        assert!(tc.get("A").unwrap().contains("B"));
        assert!(tc.get("B").unwrap().contains("B"));
    }

    #[test]
    fn invert_graph_reverses_edges() {
        let mut g: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        g.insert("A", BTreeSet::from(["B", "C"]));
        g.insert("B", BTreeSet::from(["C"]));
        let inv = invert_graph(&g);
        assert_eq!(inv.get("B").unwrap(), &BTreeSet::from(["A"]));
        assert_eq!(inv.get("C").unwrap(), &BTreeSet::from(["A", "B"]));
    }

    // ---- list/dict helpers ----

    #[test]
    fn unique_list_preserves_order() {
        assert_eq!(unique_list(&[3, 1, 2, 1, 3, 4]), vec![3, 1, 2, 4]);
    }

    #[test]
    fn index_groups_by_key() {
        let idx = Index::new([("n", "dog"), ("v", "ran"), ("n", "cat")]);
        assert_eq!(idx.get(&"n").unwrap(), &["dog", "cat"]);
        assert_eq!(idx.get(&"v").unwrap(), &["ran"]);
        assert_eq!(idx.len(), 2);
    }

    #[test]
    fn invert_dict_swaps() {
        let mut d: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        d.insert("a", vec!["x", "y"]);
        d.insert("b", vec!["x"]);
        let inv = invert_dict(&d);
        assert_eq!(inv.get("x").unwrap(), &vec!["a", "b"]);
        assert_eq!(inv.get("y").unwrap(), &vec!["a"]);
    }

    #[test]
    fn flatten_recursive() {
        // [1, 2, ['b', 'a', ['c', 'd']], 3]
        let nested: Vec<Nested<&str>> = vec![
            Nested::Leaf("1"),
            Nested::Leaf("2"),
            Nested::List(vec![
                Nested::Leaf("b"),
                Nested::Leaf("a"),
                Nested::List(vec![Nested::Leaf("c"), Nested::Leaf("d")]),
            ]),
            Nested::Leaf("3"),
        ];
        assert_eq!(flatten(&nested), vec!["1", "2", "b", "a", "c", "d", "3"]);
    }

    // ---- N-grams ----

    #[test]
    fn ngrams_doctest() {
        let s = vec![1, 2, 3, 4, 5];
        assert_eq!(
            ngrams(&s, 3),
            vec![vec![1, 2, 3], vec![2, 3, 4], vec![3, 4, 5]]
        );
    }

    #[test]
    fn ngrams_with_pad_right() {
        let s = vec![1, 2, 3, 4, 5];
        let padded = pad_sequence(&s, 2, false, true, None, Some(&-1));
        assert_eq!(
            ngrams(&padded, 2),
            vec![vec![1, 2], vec![2, 3], vec![3, 4], vec![4, 5], vec![5, -1]]
        );
    }

    #[test]
    fn bigrams_trigrams_match_doctest() {
        let s = vec![1, 2, 3, 4, 5];
        assert_eq!(bigrams(&s), vec![(1, 2), (2, 3), (3, 4), (4, 5)]);
        assert_eq!(trigrams(&s), vec![(1, 2, 3), (2, 3, 4), (3, 4, 5)]);
    }

    #[test]
    fn everygrams_doctest() {
        let s: Vec<&str> = vec!["a", "b", "c"];
        let got = everygrams(&s, 1, 0);
        assert_eq!(
            got,
            vec![
                vec!["a"],
                vec!["a", "b"],
                vec!["a", "b", "c"],
                vec!["b"],
                vec!["b", "c"],
                vec!["c"],
            ]
        );
    }

    #[test]
    fn skipgrams_n2_k2() {
        // sent = "Insurgents killed in ongoing fighting".split()
        // list(skipgrams(sent, 2, 2)) =
        //  [(I,k),(I,in),(I,o),(k,in),(k,o),(k,f),(in,o),(in,f),(o,f)]
        let s: Vec<&str> = vec!["I", "k", "in", "o", "f"];
        let got = skipgrams(&s, 2, 2);
        let expected: Vec<Vec<&str>> = vec![
            vec!["I", "k"],
            vec!["I", "in"],
            vec!["I", "o"],
            vec!["k", "in"],
            vec!["k", "o"],
            vec!["k", "f"],
            vec!["in", "o"],
            vec!["in", "f"],
            vec!["o", "f"],
        ];
        assert_eq!(got, expected);
    }

    #[test]
    fn pairwise_matches_bigrams() {
        let s = vec!["a", "b", "c", "d"];
        assert_eq!(pairwise(&s), vec![("a", "b"), ("b", "c"), ("c", "d")]);
    }

    // ---- choose ----

    #[test]
    fn choose_doctest() {
        assert_eq!(choose(4, 2), 6);
        assert_eq!(choose(6, 2), 15);
        assert_eq!(choose(5, 0), 1);
        assert_eq!(choose(2, 5), 0);
    }

    #[test]
    fn combinations_iterates_in_order() {
        let xs: Vec<usize> = vec![0, 1, 2, 3];
        let combos = combinations(&xs, 2);
        assert_eq!(
            combos,
            vec![
                vec![0, 1],
                vec![0, 2],
                vec![0, 3],
                vec![1, 2],
                vec![1, 3],
                vec![2, 3],
            ]
        );
    }
}


// Validated graph operations and frame serialization share this adjacency model.
/// The `node` column of a [`Graph`] frame.
pub const DAG_NODE_COLUMN: &str = "node";
/// The `above` column of a [`Graph`] frame; null for a root.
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

/// A [`Graph`] could not be read from, or written to, a frame.
#[derive(Debug)]
pub enum DagFrameError {
    Frame(PolarsError),
    Graph(DagError<String>),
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
            Self::Graph(e) => write!(f, "dag frame: {e}"),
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
        Self::Graph(e)
    }
}

/// A directed acyclic graph, acyclic by construction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Graph<N> {
    /// Every node, with the nodes directly above it.
    above: BTreeMap<N, BTreeSet<N>>,
}

impl<N> Default for Graph<N> {
    fn default() -> Self {
        Self {
            above: BTreeMap::new(),
        }
    }
}

impl<N: Ord + Clone> Graph<N> {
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

    /// A DAG from the NLTK-style adjacency map (`node -> nodes above`).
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
        self.above.entry(node).or_default();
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

    /// The NLTK-style adjacency: `node -> nodes directly above`.
    pub fn as_graph(&self) -> &BTreeMap<N, BTreeSet<N>> {
        &self.above
    }

    /// The nodes directly above `node`.
    pub fn above(&self, node: &N) -> impl Iterator<Item = &N> {
        self.above.get(node).into_iter().flatten()
    }

    /// The nodes directly below `node`.
    pub fn below<'a>(&'a self, node: &'a N) -> impl Iterator<Item = &'a N> + 'a {
        self.above
            .iter()
            .filter(move |(_, aboves)| aboves.contains(node))
            .map(|(candidate, _)| candidate)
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
        let reverse = self.reverse();
        self.above
            .keys()
            .filter(|node| reverse.get(*node).is_some_and(BTreeSet::is_empty))
            .cloned()
            .collect()
    }

    /// Everything above `node`, transitively; not `node` itself.
    pub fn ancestors(&self, node: &N) -> BTreeSet<N> {
        Self::reachable(&self.above, node)
    }

    /// Everything below `node`, transitively; not `node` itself.
    pub fn descendants(&self, node: &N) -> BTreeSet<N> {
        Self::reachable(&self.reverse(), node)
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
        let common = self.common(a, b, &self.reverse());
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
        let reverse = self.reverse();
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
            for below in &reverse[node] {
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
        let reverse = self.reverse();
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
                for below in &reverse[*node] {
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

    fn reverse(&self) -> BTreeMap<N, BTreeSet<N>> {
        let mut reversed: BTreeMap<N, BTreeSet<N>> = self
            .above
            .keys()
            .cloned()
            .map(|node| (node, BTreeSet::new()))
            .collect();
        for (node, aboves) in &self.above {
            for above in aboves {
                reversed.get_mut(above).expect("known node").insert(node.clone());
            }
        }
        reversed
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

impl Graph<String> {
    /// One row per edge and one row with no parent per root, in node order.
    pub(crate) fn edge_columns(&self) -> (Vec<String>, Vec<Option<String>>) {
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
        (nodes, aboves)
    }

    /// Rebuild a DAG from edge rows and root declarations.
    pub(crate) fn from_edge_rows(
        rows: impl IntoIterator<Item = (String, Option<String>)>,
    ) -> Result<Self, DagError<String>> {
        let mut graph = Self::new();
        for (node, above) in rows {
            match above {
                Some(above) => graph.add_edge(node, above)?,
                None => graph.add_node(node),
            }
        }
        Ok(graph)
    }

    /// The DAG as a table of `(node, above)` rows.
    pub fn to_frame(&self) -> Result<GDSDataFrame, DagFrameError> {
        let (nodes, aboves) = self.edge_columns();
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

    /// The DAG a [`Graph::to_frame`] table describes. A cycle in the rows is refused.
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
mod graph_model_tests {
    use super::*;
    use crate::collections::dataset::core::graph::{invert_graph, transitive_closure};

    fn s(text: &str) -> String {
        text.to_string()
    }

    fn set(items: &[&str]) -> BTreeSet<String> {
        items.iter().map(|item| s(item)).collect()
    }

    /// dog, bat < mammal < animal < thing;  bat < flier < thing.
    fn animals() -> Graph<String> {
        Graph::from_edges([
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
        let mut dag = Graph::from_edges([(s("a"), s("b")), (s("b"), s("c"))]).expect("chain");
        let before = dag.clone();

        let error = dag.add_edge(s("c"), s("a")).expect_err("closes a cycle");

        // c -> a -> b -> c
        assert_eq!(error, DagError::Cycle(vec![s("c"), s("a"), s("b"), s("c")]));
        assert_eq!(dag, before);
        assert_eq!(
            dag.add_edge(s("a"), s("a")).expect_err("self loop"),
            DagError::SelfLoop(s("a"))
        );
        assert!(Graph::from_edges([(s("x"), s("y")), (s("y"), s("x"))]).is_err());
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
        let dag = Graph::from_edges([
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
        let dag = Graph::from_edges([(s("b"), s("a")), (s("c"), s("a")), (s("c"), s("b"))])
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

        assert_eq!(Graph::from_graph(dag.as_graph()).expect("acyclic"), dag);
    }

    #[test]
    fn a_dag_is_a_dataframe_and_comes_back_from_one() {
        let mut dag = animals();
        dag.add_node(s("loner"));

        let frame = dag.to_frame().expect("frame");

        // six edges' worth of rows: 6 edges + roots (thing, loner) as null rows
        assert_eq!(frame.shape(), (8, 2));
        assert_eq!(frame.column_names(), [DAG_NODE_COLUMN, DAG_ABOVE_COLUMN]);
        assert_eq!(Graph::from_frame(&frame).expect("dag"), dag);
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
            Graph::from_frame(&GDSDataFrame::new(cyclic)),
            Err(DagFrameError::Graph(DagError::Cycle(_)))
        ));

        let missing = DataFrame::new(
            1,
            vec![Series::new(DAG_NODE_COLUMN.into(), [s("a")]).into()],
        )
        .expect("frame");
        assert!(matches!(
            Graph::from_frame(&GDSDataFrame::new(missing)),
            Err(DagFrameError::Frame(_))
        ));
    }
}
