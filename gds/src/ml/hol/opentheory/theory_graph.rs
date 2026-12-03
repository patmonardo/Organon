// Original TheoryGraph source copyright (c) 2009 Joe Leslie-Hurd.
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

//! Realize OpenTheory theory blocks using the Rust article reader.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::PathBuf;

use super::{
    article::{Article, ArticleCore},
    command::Command,
    interpretation::Interpretation,
    object_read::{read_file_with_context, ArticleReadError},
    object_thms::{MissingDefinition, ObjectThms},
    sequent::Sequent,
    theory::{Nested, Node, Theory, TheoryBackend, TheoryId, TheoryParts, TheorySet},
};

/// A package release identity. Version components retain their numeric order.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct PackageId {
    pub name: String,
    pub version: Vec<u64>,
}

impl fmt::Display for PackageId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-", self.name)?;
        for (position, component) in self.version.iter().enumerate() {
            if position > 0 {
                f.write_str(".")?;
            }
            write!(f, "{component}")?;
        }
        Ok(())
    }
}

/// Package data supplied by a finder, with blocks in dependency order.
#[derive(Clone, Debug)]
pub struct Package {
    pub id: PackageId,
    pub checksum: Option<String>,
    pub directory: PathBuf,
    pub blocks: Vec<TheoryBlock>,
}

#[derive(Clone, Debug)]
pub struct TheoryBlock {
    pub name: String,
    pub imports: Vec<String>,
    pub node: BlockNode,
}

#[derive(Clone, Debug)]
pub enum BlockNode {
    Article {
        filename: String,
        interpretation: Interpretation,
    },
    Include {
        package: PackageId,
        checksum: Option<String>,
        interpretation: Interpretation,
    },
    Union,
}

#[derive(Default)]
pub struct NativeTheoryBackend;

#[derive(Debug, PartialEq, Eq)]
pub struct ArticleSummary {
    pub requires: BTreeSet<Sequent>,
    pub provides: BTreeSet<Sequent>,
}

impl ArticleCore for NativeTheoryBackend {
    type ObjectThms = ObjectThms;
    type Thms = ObjectThms;
    type Inference = BTreeMap<Command, usize>;
    type Summary = ArticleSummary;
    type Interpretation = Interpretation;

    fn empty_object_thms(&self, _savable: bool) -> ObjectThms {
        ObjectThms::default()
    }

    fn thms<'a>(&self, objects: &'a ObjectThms) -> &'a ObjectThms {
        objects
    }

    fn union_object_thms(&self, left: &ObjectThms, right: &ObjectThms) -> ObjectThms {
        left.union(right)
    }

    fn empty_inference(&self) -> Self::Inference {
        BTreeMap::new()
    }

    fn summary_from_thms(&self, thms: &ObjectThms) -> ArticleSummary {
        let mut requires = BTreeSet::new();
        let mut provides = BTreeSet::new();
        for (sequent, proof) in thms.proofs() {
            provides.insert(sequent.clone());
            let theorem = proof
                .data()
                .theorem()
                .expect("the import index holds theorem proofs");
            requires.extend(theorem.axioms().iter().cloned());
        }
        ArticleSummary { requires, provides }
    }
}

impl TheoryBackend for NativeTheoryBackend {
    type PackageNameVersion = PackageId;
    type PackageTheoryName = String;
    type Checksum = String;

    fn main_name() -> String {
        "main".into()
    }

    fn union_inference(&self, left: &Self::Inference, right: &Self::Inference) -> Self::Inference {
        let mut profile = left.clone();
        for (command, count) in right {
            *profile.entry(command.clone()).or_default() += count;
        }
        profile
    }
}

pub type RealizedTheory = Theory<NativeTheoryBackend>;
type RealizedArticle = Article<NativeTheoryBackend>;
type RealizedSet = TheorySet<NativeTheoryBackend>;

#[derive(Clone)]
pub struct Specification {
    pub package: PackageId,
    pub checksum: Option<String>,
    pub imports: RealizedSet,
    pub interpretation: Interpretation,
}

#[derive(Clone, Default)]
pub struct TheoryGraph {
    theories: RealizedSet,
    packages: BTreeMap<PackageId, RealizedSet>,
}

impl TheoryGraph {
    pub fn theories(&self) -> &RealizedSet {
        &self.theories
    }

    pub fn lookup(&self, package: &PackageId) -> impl Iterator<Item = &RealizedTheory> {
        self.packages.get(package).into_iter().flatten()
    }

    pub fn matching<'a>(
        &'a self,
        spec: &'a Specification,
    ) -> impl Iterator<Item = &'a RealizedTheory> {
        self.lookup(&spec.package).filter(move |theory| {
            let Node::Package { checksum, .. } = theory.node() else {
                return false;
            };
            (spec.checksum.is_none() || checksum.is_none() || spec.checksum == *checksum)
                && theory.interpretation() == &spec.interpretation
                && theory.imports().iter().eq(spec.imports.iter())
        })
    }

    /// Resolve a package from a caller-supplied source. Commit the graph on success.
    pub fn import(
        &mut self,
        spec: &Specification,
        finder: impl Fn(&PackageId, Option<&str>) -> Option<Package>,
    ) -> Result<RealizedTheory, GraphError> {
        self.try_import(spec, |id, checksum| Ok(finder(id, checksum)))
    }

    /// Like import, with errors preserved from the package source.
    pub fn try_import(
        &mut self,
        spec: &Specification,
        finder: impl Fn(&PackageId, Option<&str>) -> Result<Option<Package>, GraphError>,
    ) -> Result<RealizedTheory, GraphError> {
        if let Some(theory) = spec
            .imports
            .iter()
            .find(|theory| !self.theories.contains(theory))
        {
            return Err(GraphError::ForeignImport(theory.id()));
        }
        if let Some(existing) = self.matching(spec).next() {
            return Ok(existing.clone());
        }
        let mut staged = self.clone();
        let theory = staged.resolve(spec, &finder, &mut BTreeSet::new())?;
        *self = staged;
        Ok(theory)
    }

    fn resolve(
        &mut self,
        spec: &Specification,
        finder: &impl Fn(&PackageId, Option<&str>) -> Result<Option<Package>, GraphError>,
        active: &mut BTreeSet<PackageId>,
    ) -> Result<RealizedTheory, GraphError> {
        if let Some(existing) = self.matching(spec).next() {
            return Ok(existing.clone());
        }
        if !active.insert(spec.package.clone()) {
            return Err(GraphError::PackageCycle(spec.package.clone()));
        }
        let result = (|| {
            let package = finder(&spec.package, spec.checksum.as_deref())?
                .ok_or_else(|| GraphError::MissingPackage(spec.package.clone()))?;
            if package.id != spec.package
                || spec
                    .checksum
                    .as_ref()
                    .is_some_and(|checksum| package.checksum.as_ref() != Some(checksum))
            {
                return Err(GraphError::PackageMismatch(spec.package.clone()));
            }
            self.realize_package(spec, package, finder, active)
        })();
        active.remove(&spec.package);
        result
    }

    fn realize_package(
        &mut self,
        spec: &Specification,
        package: Package,
        finder: &impl Fn(&PackageId, Option<&str>) -> Result<Option<Package>, GraphError>,
        active: &mut BTreeSet<PackageId>,
    ) -> Result<RealizedTheory, GraphError> {
        let mut named: BTreeMap<String, RealizedTheory> = BTreeMap::new();
        let mut nested = Vec::new();
        for block in package.blocks {
            if named.contains_key(&block.name) {
                return Err(GraphError::DuplicateBlock(block.name));
            }
            let local = block
                .imports
                .iter()
                .map(|name| {
                    named
                        .get(name)
                        .cloned()
                        .ok_or_else(|| GraphError::UnknownBlock(name.clone()))
                })
                .collect::<Result<RealizedSet, _>>()?;

            let theory = match block.node {
                BlockNode::Article {
                    filename,
                    interpretation,
                } => {
                    let imports: RealizedSet = spec.imports.union(&local).cloned().collect();
                    let interpretation = interpretation.compose(&spec.interpretation);
                    let imported = Self::union_articles(&imports);
                    let article = read_file_with_context(
                        package.directory.join(&filename),
                        imported.thms(&NativeTheoryBackend),
                        &interpretation,
                    )?;
                    let objects = ObjectThms::from_exports(article.exports.values())?;
                    self.add(TheoryParts {
                        imports: imports.into_iter().collect(),
                        interpretation,
                        node: Node::Article { filename },
                        article: Article::from_parts(true, objects, article.inferences),
                    })
                }
                BlockNode::Include {
                    package,
                    checksum,
                    interpretation,
                } => self.resolve(
                    &Specification {
                        package,
                        checksum,
                        imports: spec.imports.union(&local).cloned().collect(),
                        interpretation: interpretation.compose(&spec.interpretation),
                    },
                    finder,
                    active,
                )?,
                BlockNode::Union => {
                    let article = Self::union_articles(&local);
                    self.add(TheoryParts {
                        imports: local.into_iter().collect(),
                        interpretation: spec.interpretation.clone(),
                        node: Node::Union,
                        article,
                    })
                }
            };
            named.insert(block.name.clone(), theory.clone());
            nested.push((block.name, theory));
        }

        let main = named
            .get("main")
            .ok_or_else(|| GraphError::MissingMain(package.id.clone()))?;
        let article = Article::union_list(&NativeTheoryBackend, [main.article()]);
        Ok(self.add(TheoryParts {
            imports: spec.imports.iter().cloned().collect(),
            interpretation: spec.interpretation.clone(),
            node: Node::Package {
                package: package.id,
                checksum: package.checksum,
                nested: Nested(nested),
            },
            article,
        }))
    }

    fn union_articles(theories: &RealizedSet) -> RealizedArticle {
        Article::union_list(
            &NativeTheoryBackend,
            theories.iter().map(RealizedTheory::article),
        )
    }

    fn add(&mut self, parts: TheoryParts<NativeTheoryBackend>) -> RealizedTheory {
        let theory = RealizedTheory::mk(parts);
        self.theories.insert(theory.clone());
        if let Some(package) = theory.dest_package() {
            self.packages
                .entry(package.clone())
                .or_default()
                .insert(theory.clone());
        }
        theory
    }
}

pub fn parents(theory: &RealizedTheory) -> RealizedSet {
    theory.imports().iter().cloned().collect()
}

pub fn ancestors(theory: &RealizedTheory) -> RealizedSet {
    let mut found = BTreeSet::new();
    let mut pending: Vec<_> = theory.imports().iter().collect();
    while let Some(theory) = pending.pop() {
        if found.insert(theory.clone()) {
            pending.extend(theory.imports());
        }
    }
    found
}

#[derive(Debug)]
pub enum GraphError {
    Article(ArticleReadError),
    PackageSource(Box<dyn std::error::Error + Send + Sync>),
    MissingDefinition(MissingDefinition),
    MissingPackage(PackageId),
    PackageMismatch(PackageId),
    PackageCycle(PackageId),
    ForeignImport(TheoryId),
    DuplicateBlock(String),
    UnknownBlock(String),
    MissingMain(PackageId),
}

impl From<ArticleReadError> for GraphError {
    fn from(error: ArticleReadError) -> Self {
        Self::Article(error)
    }
}

impl From<MissingDefinition> for GraphError {
    fn from(error: MissingDefinition) -> Self {
        Self::MissingDefinition(error)
    }
}

impl fmt::Display for GraphError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Article(error) => error.fmt(f),
            Self::PackageSource(error) => error.fmt(f),
            Self::MissingDefinition(error) => error.fmt(f),
            Self::MissingPackage(package) => write!(f, "package {package} was not found"),
            Self::PackageMismatch(package) => {
                write!(f, "finder returned a different release for {package}")
            }
            Self::PackageCycle(package) => write!(f, "package import cycle at {package}"),
            Self::ForeignImport(id) => write!(f, "imported theory {id} belongs to another graph"),
            Self::DuplicateBlock(name) => write!(f, "duplicate theory block {name}"),
            Self::UnknownBlock(name) => write!(f, "unknown theory import {name}"),
            Self::MissingMain(package) => write!(f, "package {package} has no main theory"),
        }
    }
}

impl std::error::Error for GraphError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Article(error) => Some(error),
            Self::PackageSource(error) => Some(error.as_ref()),
            Self::MissingDefinition(error) => Some(error),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(name: &str) -> PackageId {
        PackageId {
            name: name.into(),
            version: vec![1, 0],
        }
    }

    fn spec(package: &str) -> Specification {
        Specification {
            package: id(package),
            checksum: None,
            imports: TheorySet::new(),
            interpretation: Interpretation::natural(),
        }
    }

    fn block(name: &str, imports: &[&str], node: BlockNode) -> TheoryBlock {
        TheoryBlock {
            name: name.into(),
            imports: imports.iter().map(|&name| name.into()).collect(),
            node,
        }
    }

    fn package(name: &str, blocks: Vec<TheoryBlock>) -> Package {
        Package {
            id: id(name),
            checksum: Some("abc".into()),
            directory: PathBuf::new(),
            blocks,
        }
    }

    #[test]
    fn graph_preserves_local_ancestry_and_caches_by_interpretation() {
        let blocks = vec![
            block("shared", &[], BlockNode::Union),
            block("left", &["shared"], BlockNode::Union),
            block("right", &["shared"], BlockNode::Union),
            block("main", &["left", "right"], BlockNode::Union),
        ];
        let package = package("diamond", blocks);
        let finder = |_: &PackageId, _: Option<&str>| Some(package.clone());
        let mut graph = TheoryGraph::default();
        let mut request = spec("diamond");
        request.checksum = Some("abc".into());

        let first = graph.import(&request, finder).unwrap();
        let Node::Package { nested, .. } = first.node() else {
            panic!("expected a package")
        };
        let main = nested.main().unwrap();
        assert_eq!(parents(main).len(), 2);
        assert_eq!(ancestors(main).len(), 3);
        assert_eq!(ancestors(&first).len(), 0);
        assert_eq!(graph.theories().len(), 5);
        assert!(
            graph
                .import(&request, |_, _| panic!("cached import"))
                .unwrap()
                == first
        );

        request.interpretation = r#"const "x" as "y""#.parse().unwrap();
        let other = graph.import(&request, finder).unwrap();
        assert!(other != first);
        assert_eq!(graph.lookup(&request.package).count(), 2);
    }

    #[test]
    fn invalid_package_does_not_commit_already_realized_blocks() {
        let package = package("bad", vec![block("first", &[], BlockNode::Union)]);
        let mut graph = TheoryGraph::default();
        let result = graph.import(&spec("bad"), |_, _| Some(package.clone()));
        assert!(matches!(result, Err(GraphError::MissingMain(package)) if package == id("bad")));
        assert!(graph.theories().is_empty());
    }

    #[test]
    fn mutually_included_packages_report_a_cycle() {
        let include = |name: &str| {
            block(
                "main",
                &[],
                BlockNode::Include {
                    package: id(name),
                    checksum: None,
                    interpretation: Interpretation::natural(),
                },
            )
        };
        let a = package("a", vec![include("b")]);
        let b = package("b", vec![include("a")]);
        let packages = BTreeMap::from([(a.id.clone(), a), (b.id.clone(), b)]);
        let mut graph = TheoryGraph::default();
        let result = graph.import(&spec("a"), |id, _| packages.get(id).cloned());
        assert!(matches!(result, Err(GraphError::PackageCycle(package)) if package == id("a")));
        assert!(graph.theories().is_empty());
    }
}
