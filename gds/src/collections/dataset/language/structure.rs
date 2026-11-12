//! `Structure`: a typed feature structure, and the machinery that builds one.
//!
//! A feature structure is a graph: each node has a sort, and feature edges to other
//! nodes. Two paths can reach the same node (*structure sharing*, NLTK's
//! reentrancy), and the paths can even lead back to where they began. "Typed" means
//! every node's sort comes from a [`Taxonomy`] and its features must be appropriate
//! for that sort, with values of the sorts the [`Signature`] allows
//! (`doc/ALE-MAPPING.md`, Carpenter's *totally well-typed* structures).
//!
//! A [`Workspace`] is where structures are made. It unifies nodes with the
//! Martelli-Montanari merge (nodes are forwarded, not copied), and after every change
//! it infers what the Signature forces: when a node's sort is narrowed, the features
//! that are now appropriate appear, each with a value node of the restricted sort
//! (so the structure stays total), and the values already there are narrowed to the
//! restriction. When a feature is added to a node whose sort does not carry it, the
//! sort is narrowed to the sort the feature is introduced at, ALE's type inference.
//! Acyclic appropriateness (a [`Signature`] check) is what makes this finish.
//!
//! A finished [`Structure`] is numbered canonically, root first, features in order,
//! so two structures that are the same graph are `==`, and it prints as ALE does.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::collections::dataset::feature::featstruct::{
    FeatDict, FeatReentranceId, FeatStruct, FeatValue,
};
use crate::collections::dataset::language::signature::Signature;
use crate::collections::dataset::language::taxonomy::Taxonomy;

/// The feature that carries a node's sort in [`Structure::to_featstruct`].
pub const SORT_KEY: &str = "*sort*";

/// Why a structure could not be built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StructureError {
    /// Two sorts have no common subsort: the information is inconsistent.
    SortClash { left: String, right: String },
    /// A feature was put on a node whose sort cannot carry it, even narrowed to the
    /// sort the feature is introduced at.
    Inappropriate { sort: String, feature: String },
    /// A sort that is not in the Taxonomy.
    UnknownSort(String),
    /// A feature no sort in the Signature introduces.
    UnknownFeature(String),
    /// Type constraints keep making new nodes without end: they have no finite
    /// resolution. The sort is where it was noticed.
    Diverges { sort: String },
}

impl StructureError {
    /// A clash means these constraints have no satisfier; the others mean the
    /// description is about something the Signature does not have.
    pub fn is_clash(&self) -> bool {
        matches!(self, Self::SortClash { .. } | Self::Inappropriate { .. })
    }
}

impl fmt::Display for StructureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SortClash { left, right } => {
                write!(f, "sorts `{left}` and `{right}` have no common subsort")
            }
            Self::Inappropriate { sort, feature } => {
                write!(
                    f,
                    "feature `{feature}` is not appropriate for sort `{sort}`"
                )
            }
            Self::UnknownSort(sort) => write!(f, "no sort `{sort}` in the taxonomy"),
            Self::UnknownFeature(feature) => write!(f, "no feature `{feature}` in the signature"),
            Self::Diverges { sort } => write!(
                f,
                "type constraints do not terminate (noticed at sort `{sort}`)"
            ),
        }
    }
}

impl std::error::Error for StructureError {}

type Result<T> = std::result::Result<T, StructureError>;

#[derive(Debug, Clone)]
struct Work {
    sort: String,
    features: BTreeMap<String, usize>,
    forward: Option<usize>,
    /// The sorts whose type constraints this node has been made to satisfy.
    applied: BTreeSet<String>,
}

/// Type constraints can make nodes that make nodes. A Workspace that goes this deep, or
/// this wide, is refused as diverging: the constraints have no finite resolution (ALE's
/// guide: "infinite resolution paths will cause the system to hang").
const MAX_DEPTH: usize = 256;
const MAX_NODES: usize = 20_000;

/// Where structures are built: nodes, unification, and type inference.
#[derive(Debug, Clone)]
pub(super) struct Workspace<'a> {
    signature: &'a Signature,
    nodes: Vec<Work>,
    depth: usize,
}

impl<'a> Workspace<'a> {
    pub(super) fn new(signature: &'a Signature) -> Self {
        Self {
            signature,
            nodes: Vec::new(),
            depth: 0,
        }
    }

    /// A new node of `sort`, with every appropriate feature below it inferred.
    pub(super) fn node(&mut self, sort: &str) -> Result<usize> {
        let id = self.raw(sort)?;
        let mut queue = Vec::new();
        self.enforce(id, &mut queue)?;
        self.run(queue)?;
        Ok(self.deref(id))
    }

    fn raw(&mut self, sort: &str) -> Result<usize> {
        if !self.signature.taxonomy().contains(sort) {
            return Err(StructureError::UnknownSort(sort.to_string()));
        }
        if self.nodes.len() >= MAX_NODES {
            return Err(StructureError::Diverges {
                sort: sort.to_string(),
            });
        }
        self.nodes.push(Work {
            sort: sort.to_string(),
            features: BTreeMap::new(),
            forward: None,
            applied: BTreeSet::new(),
        });
        Ok(self.nodes.len() - 1)
    }

    pub(super) fn deref(&self, mut id: usize) -> usize {
        while let Some(next) = self.nodes[id].forward {
            id = next;
        }
        id
    }

    /// Make `a` and `b` one node: their sorts unify, their features are merged and
    /// the values of shared features unify in turn.
    pub(super) fn unify(&mut self, a: usize, b: usize) -> Result<()> {
        self.run(vec![(a, b)])
    }

    /// Narrow the sort of `node` to what is both its sort and `sort`.
    pub(super) fn refine(&mut self, node: usize, sort: &str) -> Result<()> {
        if !self.signature.taxonomy().contains(sort) {
            return Err(StructureError::UnknownSort(sort.to_string()));
        }
        let node = self.deref(node);
        let current = self.nodes[node].sort.clone();
        let narrowed = self.unify_sorts(&current, sort)?;
        if narrowed != current {
            self.nodes[node].sort = narrowed;
            let mut queue = Vec::new();
            self.enforce(node, &mut queue)?;
            self.run(queue)?;
        }
        Ok(())
    }

    /// The value of `feature` at `node`, adding it if it is not there. A feature that
    /// `node`'s sort cannot carry narrows the sort to the one the feature is introduced
    /// at; if that clashes, the feature is inappropriate.
    pub(super) fn feature(&mut self, node: usize, feature: &str) -> Result<usize> {
        let node = self.deref(node);
        if let Some(&value) = self.nodes[node].features.get(feature) {
            return Ok(self.deref(value));
        }
        let introducer = self
            .signature
            .introducer(feature)
            .ok_or_else(|| StructureError::UnknownFeature(feature.to_string()))?;
        let sort = self.nodes[node].sort.clone();
        let taxonomy = self.signature.taxonomy();
        match taxonomy.unify(&sort, introducer) {
            Ok(Some(_)) => {}
            _ => {
                return Err(StructureError::Inappropriate {
                    sort,
                    feature: feature.to_string(),
                })
            }
        }
        self.refine(node, introducer)?;
        let node = self.deref(node);
        // After refining, the feature is appropriate and inference has put it there.
        let value = self.nodes[node]
            .features
            .get(feature)
            .copied()
            .ok_or_else(|| StructureError::Inappropriate {
                sort: self.nodes[node].sort.clone(),
                feature: feature.to_string(),
            })?;
        Ok(self.deref(value))
    }

    fn unify_sorts(&self, a: &str, b: &str) -> Result<String> {
        match self.signature.taxonomy().unify(a, b) {
            Ok(Some(sort)) => Ok(sort),
            _ => Err(StructureError::SortClash {
                left: a.to_string(),
                right: b.to_string(),
            }),
        }
    }

    /// The unification loop: forward one node to the other, merge sorts and features,
    /// and queue the values that must unify.
    fn run(&mut self, mut queue: Vec<(usize, usize)>) -> Result<()> {
        while let Some((a, b)) = queue.pop() {
            let (a, b) = (self.deref(a), self.deref(b));
            if a == b {
                continue;
            }
            let sort = self.unify_sorts(&self.nodes[a].sort, &self.nodes[b].sort)?;
            let moved = std::mem::take(&mut self.nodes[b].features);
            let applied = std::mem::take(&mut self.nodes[b].applied);
            self.nodes[b].forward = Some(a);
            self.nodes[a].sort = sort;
            self.nodes[a].applied.extend(applied);
            for (feature, value) in moved {
                match self.nodes[a].features.get(&feature) {
                    Some(&existing) => queue.push((existing, value)),
                    None => {
                        self.nodes[a].features.insert(feature, value);
                    }
                }
            }
            self.enforce(a, &mut queue)?;
        }
        Ok(())
    }

    /// Make `node` total for its sort: add each appropriate feature it lacks (with a
    /// fresh value node, itself enforced), and queue narrowing the values it has to the
    /// restriction. Idempotent, so it is safe to call on any change.
    fn enforce(&mut self, node: usize, queue: &mut Vec<(usize, usize)>) -> Result<()> {
        self.depth += 1;
        let sort = self.nodes[self.deref(node)].sort.clone();
        let result = if self.depth > MAX_DEPTH {
            Err(StructureError::Diverges { sort })
        } else {
            self.enforce_node(node, queue)
        };
        self.depth -= 1;
        result
    }

    /// Totalize the node, then make it satisfy the type constraints of its sort (those of
    /// the sorts above it too: a structure of a subsort is one of its supersorts). A
    /// constraint can narrow the node or add to it, so go round until none is left due.
    fn enforce_node(&mut self, node: usize, queue: &mut Vec<(usize, usize)>) -> Result<()> {
        loop {
            self.totalize(node, queue)?;
            if !self.constrain(node, queue)? {
                return Ok(());
            }
        }
    }

    /// Apply the type constraints due for the node's sort that it has not yet been made
    /// to satisfy; whether there were any.
    fn constrain(&mut self, node: usize, queue: &mut Vec<(usize, usize)>) -> Result<bool> {
        let node = self.deref(node);
        let signature = self.signature;
        let sort = self.nodes[node].sort.clone();
        let due: Vec<&str> = signature
            .constrained_at_or_above(&sort)
            .iter()
            .map(String::as_str)
            .filter(|constrained| !self.nodes[node].applied.contains(*constrained))
            .collect();
        if due.is_empty() {
            return Ok(false);
        }
        // Settle what is waiting first, so a constraint reads a unified structure.
        let waiting = std::mem::take(queue);
        self.run(waiting)?;
        for constrained in due {
            let node = self.deref(node);
            if !self.nodes[node].applied.insert(constrained.to_string()) {
                continue;
            }
            if let Some(constraint) = signature.constraint(constrained) {
                super::description::satisfy_constraint(self, node, constraint)?;
            }
        }
        Ok(true)
    }

    fn totalize(&mut self, node: usize, queue: &mut Vec<(usize, usize)>) -> Result<()> {
        let node = self.deref(node);
        let signature = self.signature;
        let sort = self.nodes[node].sort.clone();
        for (feature, restriction) in signature.features(&sort) {
            match self.nodes[node].features.get(feature).copied() {
                None => {
                    let value = self.raw(restriction)?;
                    self.nodes[node].features.insert(feature.to_string(), value);
                    self.enforce(value, queue)?;
                }
                Some(value) => {
                    let value = self.deref(value);
                    let current = &self.nodes[value].sort;
                    if !signature
                        .taxonomy()
                        .subsumes(restriction, current)
                        .unwrap_or(false)
                    {
                        let narrowing = self.raw(restriction)?;
                        self.enforce(narrowing, queue)?;
                        queue.push((value, narrowing));
                    }
                }
            }
        }
        Ok(())
    }

    /// The structure rooted at `root`, numbered canonically.
    pub(super) fn structure(&self, root: usize) -> Structure {
        let mut ids: BTreeMap<usize, usize> = BTreeMap::new();
        let mut order: Vec<usize> = Vec::new();
        let mut stack = vec![self.deref(root)];
        // Depth-first, a node's features in order: the numbering depends only on the graph.
        fn visit(
            ws: &Workspace<'_>,
            at: usize,
            ids: &mut BTreeMap<usize, usize>,
            order: &mut Vec<usize>,
        ) {
            if ids.contains_key(&at) {
                return;
            }
            ids.insert(at, order.len());
            order.push(at);
            for &value in ws.nodes[at].features.values() {
                visit(ws, ws.deref(value), ids, order);
            }
        }
        while let Some(at) = stack.pop() {
            visit(self, at, &mut ids, &mut order);
        }
        let nodes = order
            .iter()
            .map(|&at| StructureNode {
                sort: self.nodes[at].sort.clone(),
                features: self.nodes[at]
                    .features
                    .iter()
                    .map(|(feature, &value)| (feature.clone(), ids[&self.deref(value)]))
                    .collect(),
            })
            .collect();
        Structure { nodes }
    }
}

/// A node of a finished [`Structure`]: a cursor, equal when it is the same node, so
/// two paths that reach the same node (structure sharing) give equal cursors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct NodeRef(usize);

impl NodeRef {
    /// The node's number in the structure's canonical numbering (the root is 0).
    pub fn index(self) -> usize {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct StructureNode {
    sort: String,
    features: BTreeMap<String, usize>,
}

/// A typed feature structure, numbered canonically from its root (node 0).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Structure {
    nodes: Vec<StructureNode>,
}

impl Structure {
    /// The sort of the root.
    pub fn sort(&self) -> &str {
        &self.nodes[0].sort
    }

    /// The node a path leads to from the root, if every feature on it is present.
    fn follow(&self, path: &[&str]) -> Option<usize> {
        path.iter().try_fold(0, |at, feature| {
            self.nodes[at].features.get(*feature).copied()
        })
    }

    /// The sort at the end of `path`, if the path is defined.
    pub fn sort_at(&self, path: &[&str]) -> Option<&str> {
        self.follow(path).map(|at| self.nodes[at].sort.as_str())
    }

    /// The features at the end of `path`, if the path is defined.
    pub fn features_at(&self, path: &[&str]) -> Option<Vec<&str>> {
        self.follow(path)
            .map(|at| self.nodes[at].features.keys().map(String::as_str).collect())
    }

    /// Whether both paths are defined and lead to the same node: structure sharing
    /// (token identity), not merely equal information.
    pub fn shares(&self, left: &[&str], right: &[&str]) -> bool {
        matches!((self.follow(left), self.follow(right)), (Some(a), Some(b)) if a == b)
    }

    /// Whether the structure is *totally well-typed* under the Signature: every feature
    /// on a node is appropriate for its sort with a value of the restricted sort, and
    /// every feature appropriate for the sort is there. What a [`Workspace`] builds
    /// always is; this is the definition, to check it by.
    pub fn is_total(&self, signature: &Signature) -> bool {
        let taxonomy = signature.taxonomy();
        self.nodes.iter().all(|node| {
            let appropriate = signature.features(&node.sort);
            appropriate.len() == node.features.len()
                && appropriate.iter().all(|(feature, restriction)| {
                    node.features.get(*feature).is_some_and(|&value| {
                        taxonomy
                            .subsumes(restriction, &self.nodes[value].sort)
                            .unwrap_or(false)
                    })
                })
        })
    }

    /// The root, as a cursor for walking the structure.
    pub fn root(&self) -> NodeRef {
        NodeRef(0)
    }

    /// The sort of the node `at`.
    pub fn sort_of(&self, at: NodeRef) -> &str {
        &self.nodes[at.0].sort
    }

    /// The node `feature` leads to from `at`, if `at` has the feature.
    pub fn feature_of(&self, at: NodeRef, feature: &str) -> Option<NodeRef> {
        self.nodes[at.0].features.get(feature).copied().map(NodeRef)
    }

    /// The number of nodes.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Whether this structure subsumes `other`: it carries no more information. Its
    /// root sort is at least as general, every feature it has `other` has with a value
    /// it subsumes, and what it shares `other` shares.
    pub fn subsumes(&self, other: &Structure, taxonomy: &Taxonomy) -> bool {
        // A map from our nodes to theirs; it must be a function. That is the sharing
        // condition: a node reached twice here must be one node there.
        let mut image: BTreeMap<usize, usize> = BTreeMap::new();
        let mut stack = vec![(0_usize, 0_usize)];
        while let Some((ours, theirs)) = stack.pop() {
            match image.get(&ours) {
                Some(&seen) if seen == theirs => continue,
                Some(_) => return false,
                None => {
                    image.insert(ours, theirs);
                }
            }
            let (a, b) = (&self.nodes[ours], &other.nodes[theirs]);
            if !taxonomy.subsumes(&a.sort, &b.sort).unwrap_or(false) {
                return false;
            }
            for (feature, &value) in &a.features {
                match b.features.get(feature) {
                    Some(&other_value) => stack.push((value, other_value)),
                    None => return false,
                }
            }
        }
        true
    }

    /// The structure as NLTK feature structure: sorts under [`SORT_KEY`], a leaf that
    /// is not shared as its sort name (NLTK's atom), shared nodes as reentrances.
    /// `None` when the root is itself shared (a cycle back to the root), which a
    /// `FeatStruct` cannot express at its top.
    pub fn to_featstruct(&self) -> Option<FeatStruct> {
        let mut references: BTreeMap<usize, usize> = BTreeMap::new();
        for node in &self.nodes {
            for &value in node.features.values() {
                *references.entry(value).or_default() += 1;
            }
        }
        if references.get(&0).copied().unwrap_or(0) > 0 {
            return None;
        }
        let mut ids: BTreeMap<usize, FeatReentranceId> = BTreeMap::new();
        let FeatValue::Struct(root) = self.value(0, &references, &mut ids, true) else {
            return None;
        };
        Some(root)
    }

    fn value(
        &self,
        at: usize,
        references: &BTreeMap<usize, usize>,
        ids: &mut BTreeMap<usize, FeatReentranceId>,
        is_root: bool,
    ) -> FeatValue {
        let shared = references.get(&at).copied().unwrap_or(0) > 1;
        if let Some(id) = ids.get(&at) {
            return FeatValue::Reentrant(id.clone());
        }
        let node = &self.nodes[at];
        if node.features.is_empty() && !is_root {
            if shared {
                let id = FeatReentranceId(ids.len() as u64);
                ids.insert(at, id.clone());
                return FeatValue::ReentranceDef {
                    id,
                    value: Box::new(FeatValue::text(&node.sort)),
                };
            }
            return FeatValue::text(&node.sort);
        }
        let id = shared.then(|| {
            let id = FeatReentranceId(ids.len() as u64);
            ids.insert(at, id.clone());
            id
        });
        let mut dict = FeatDict::new();
        dict.insert(SORT_KEY.to_string(), FeatValue::text(&node.sort));
        for (feature, &value) in &node.features {
            dict.insert(feature.clone(), self.value(value, references, ids, false));
        }
        let value = FeatValue::Struct(FeatStruct::dict(dict));
        match id {
            Some(id) => FeatValue::ReentranceDef {
                id,
                value: Box::new(value),
            },
            None => value,
        }
    }
}

/// ALE's display: the sort, then each feature in capitals on its own line, a node
/// reached more than once tagged `[n]` the first time and shown as `[n]` after.
impl fmt::Display for Structure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut references: BTreeMap<usize, usize> = BTreeMap::new();
        for node in &self.nodes {
            for &value in node.features.values() {
                *references.entry(value).or_default() += 1;
            }
        }
        references.entry(0).or_default();
        let mut tags: BTreeMap<usize, usize> = BTreeMap::new();
        let mut shown: BTreeSet<usize> = BTreeSet::new();
        self.write(f, 0, 0, &references, &mut tags, &mut shown)
    }
}

impl Structure {
    fn write(
        &self,
        f: &mut fmt::Formatter<'_>,
        at: usize,
        indent: usize,
        references: &BTreeMap<usize, usize>,
        tags: &mut BTreeMap<usize, usize>,
        shown: &mut BTreeSet<usize>,
    ) -> fmt::Result {
        let shared = references.get(&at).copied().unwrap_or(0) > 1;
        let tag = if shared {
            let next = tags.len();
            Some(*tags.entry(at).or_insert(next))
        } else {
            None
        };
        if !shown.insert(at) {
            return write!(f, "[{}]", tag.unwrap_or_default());
        }
        if let Some(tag) = tag {
            write!(f, "[{tag}] ")?;
        }
        let width = tag.map_or(0, |tag| format!("[{tag}] ").len());
        let node = &self.nodes[at];
        write!(f, "{}", node.sort)?;
        for (feature, &value) in &node.features {
            let label = feature.to_uppercase();
            write!(f, "\n{}{} ", " ".repeat(indent + width), label)?;
            self.write(
                f,
                value,
                indent + width + label.len() + 1,
                references,
                tags,
                shown,
            )?;
        }
        Ok(())
    }
}
