//! Speculative translation of OpenTheory's src/Theory.sig and src/Theory.sml.

// Original Theory source copyright (c) 2009 Joe Leslie-Hurd.
// Copyright (c) 2012 Joe Leslie-Hurd
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
// THE SOFTWARE.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write};
use std::sync::atomic::{AtomicU64, Ordering as AtomicOrdering};
use std::sync::Arc;

use super::article::{Article, ArticleCore};

/// Dependencies used by Theory and its companion TheorySet.
pub trait TheoryBackend: ArticleCore {
    type PackageNameVersion;
    type PackageTheoryName: Eq + fmt::Display;
    type Checksum;

    /// PackageTheory.mainName, the package theory block named "main".
    fn main_name() -> Self::PackageTheoryName;
    fn union_inference(&self, left: &Self::Inference, right: &Self::Inference) -> Self::Inference;
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct TheoryId(u64);

impl fmt::Display for TheoryId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<{}>", self.0)
    }
}

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

/// An immutable theory handle. Clones share the same theory and ID.
pub struct Theory<B: TheoryBackend>(Arc<TheoryData<B>>);

struct TheoryData<B: TheoryBackend> {
    id: TheoryId,
    parts: TheoryParts<B>,
}

/// The public constructor and destructor record called Theory' in SML.
pub struct TheoryParts<B: TheoryBackend> {
    pub imports: Vec<Theory<B>>,
    pub interpretation: B::Interpretation,
    pub node: Node<B>,
    pub article: Article<B>,
}

pub enum Node<B: TheoryBackend> {
    Article {
        filename: String,
    },
    Package {
        package: B::PackageNameVersion,
        checksum: Option<B::Checksum>,
        nested: Nested<B>,
    },
    Union,
}

/// Keep the name list so duplicate entries can be reported during lookup.
pub struct Nested<B: TheoryBackend>(pub Vec<(B::PackageTheoryName, Theory<B>)>);

impl<B: TheoryBackend> Theory<B> {
    pub fn mk(parts: TheoryParts<B>) -> Self {
        let id = NEXT_ID
            .try_update(AtomicOrdering::Relaxed, AtomicOrdering::Relaxed, |id| {
                id.checked_add(1)
            })
            .expect("Theory ID space exhausted");
        Self(Arc::new(TheoryData {
            id: TheoryId(id),
            parts,
        }))
    }

    pub fn dest(&self) -> &TheoryParts<B> {
        &self.0.parts
    }

    pub fn imports(&self) -> &[Self] {
        &self.dest().imports
    }

    pub fn interpretation(&self) -> &B::Interpretation {
        &self.dest().interpretation
    }

    pub fn node(&self) -> &Node<B> {
        &self.dest().node
    }

    pub fn article(&self) -> &Article<B> {
        &self.dest().article
    }

    pub fn is_article(&self) -> bool {
        self.node().is_article()
    }

    pub fn dest_package(&self) -> Option<&B::PackageNameVersion> {
        self.node().dest_package()
    }

    pub fn is_package(&self) -> bool {
        self.dest_package().is_some()
    }

    pub fn is_union(&self) -> bool {
        self.node().is_union()
    }

    pub fn is_primitive(&self) -> bool {
        self.node().is_primitive()
    }

    pub fn summary(&self, backend: &B) -> B::Summary {
        self.article().summary(backend)
    }

    pub fn id(&self) -> TheoryId {
        self.0.id
    }

    pub fn equal_id(&self, id: TheoryId) -> bool {
        self.id() == id
    }
}

impl<B: TheoryBackend> Clone for Theory<B> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<B: TheoryBackend> PartialEq for Theory<B> {
    fn eq(&self, other: &Self) -> bool {
        self.equal_id(other.id())
    }
}

impl<B: TheoryBackend> Eq for Theory<B> {}

impl<B: TheoryBackend> PartialOrd for Theory<B> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<B: TheoryBackend> Ord for Theory<B> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.id().cmp(&other.id())
    }
}

impl<B: TheoryBackend> fmt::Display for Theory<B> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Theory{}", self.id())
    }
}

impl<B: TheoryBackend> Node<B> {
    pub fn is_article(&self) -> bool {
        matches!(self, Self::Article { .. })
    }

    pub fn dest_package(&self) -> Option<&B::PackageNameVersion> {
        match self {
            Self::Package { package, .. } => Some(package),
            _ => None,
        }
    }

    pub fn is_union(&self) -> bool {
        matches!(self, Self::Union)
    }

    pub fn is_primitive(&self) -> bool {
        match self {
            Self::Article { .. } => true,
            Self::Package { nested, .. } => nested.exists_article(),
            Self::Union => false,
        }
    }
}

impl<B: TheoryBackend> Nested<B> {
    pub fn exists_article(&self) -> bool {
        self.0.iter().any(|(_, theory)| theory.is_article())
    }

    pub fn peek(&self, name: &B::PackageTheoryName) -> Result<Option<&Theory<B>>, NestedError> {
        let mut matches = self.0.iter().filter(|(candidate, _)| candidate == name);
        let first = matches.next().map(|(_, theory)| theory);
        if matches.next().is_some() {
            return Err(NestedError::MultipleNamed(name.to_string()));
        }
        Ok(first)
    }

    pub fn main(&self) -> Result<&Theory<B>, NestedError> {
        self.peek(&B::main_name())
            .map_err(|_| NestedError::MultipleMain)?
            .ok_or(NestedError::MissingMain)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum NestedError {
    MultipleNamed(String),
    MissingMain,
    MultipleMain,
}

impl fmt::Display for NestedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MultipleNamed(name) => write!(f, "Theory.peekNested: multiple {name} theories"),
            Self::MissingMain => f.write_str("Theory.mainNested: no main nested theory"),
            Self::MultipleMain => f.write_str("Theory.mainNested: multiple main nested theories"),
        }
    }
}

impl std::error::Error for NestedError {}

pub type TheoryMap<B, V> = BTreeMap<Theory<B>, V>;
pub type TheorySet<B> = BTreeSet<Theory<B>>;

/// The one-line form of TheoryMap.pp.
pub fn format_theory_map<B: TheoryBackend, V>(
    map: &TheoryMap<B, V>,
    format_value: impl Fn(&V) -> String,
) -> String {
    let mut rendered = String::from("TheoryMap[");
    for (index, (theory, value)) in map.iter().enumerate() {
        if index != 0 {
            rendered.push_str(", ");
        }
        write!(rendered, "{theory} => {}", format_value(value)).expect("writing to a String");
    }
    rendered.push(']');
    rendered
}

pub mod theory_set {
    use super::{Article, TheoryBackend, TheorySet};

    pub fn inference<B: TheoryBackend>(backend: &B, theories: &TheorySet<B>) -> B::Inference {
        theories.iter().fold(backend.empty_inference(), |acc, thy| {
            backend.union_inference(&acc, thy.article().inference())
        })
    }

    pub fn article<B: TheoryBackend>(backend: &B, theories: &TheorySet<B>) -> Article<B> {
        Article::union_list(backend, theories.iter().map(|theory| theory.article()))
    }

    pub fn summary<B: TheoryBackend>(backend: &B, theories: &TheorySet<B>) -> B::Summary {
        article(backend, theories).summary(backend)
    }
}
