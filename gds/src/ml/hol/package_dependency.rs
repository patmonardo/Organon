// Original PackageDependency source copyright (c) 2011 Joe Leslie-Hurd.
// Translated from OpenTheory, distributed under the MIT license.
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

//! Package relationships derived from a repository's manifests.

use std::collections::{BTreeMap, BTreeSet};

use super::{package::PackageInformation, theory_graph::PackageId};

/// A snapshot of the package relations in a source or installed catalog.
#[derive(Debug, Default)]
pub struct PackageDependency {
    missing_requirements: BTreeMap<PackageId, BTreeSet<String>>,
    includes: Edges,
    requires: Edges,
    subtheories: Edges,
}

impl PackageDependency {
    pub(crate) fn from_packages<'a>(
        packages: impl IntoIterator<Item = &'a PackageInformation>,
    ) -> Self {
        let packages: Vec<_> = packages.into_iter().collect();
        let mut latest = BTreeMap::<&str, &PackageId>::new();
        for package in &packages {
            let id = package.id();
            let previous = latest.entry(&id.name).or_insert(id);
            *previous = (*previous).max(id);
        }

        let mut graph = Self::default();
        for package in packages {
            let id = package.id();
            let missing = graph.missing_requirements.entry(id.clone()).or_default();
            for name in package.requires() {
                if let Some(required) = latest.get(name) {
                    graph.requires.add(id, required);
                    if is_subtheory_name(&id.name, &required.name) {
                        graph.subtheories.add(id, required);
                    }
                } else {
                    missing.insert(name.to_owned());
                }
            }
            for (included, _) in package.includes() {
                graph.includes.add(id, included);
                if is_subtheory_name(&id.name, &included.name) {
                    graph.subtheories.add(id, included);
                }
            }
        }
        graph
    }

    pub fn len(&self) -> usize {
        self.missing_requirements.len()
    }

    pub fn is_empty(&self) -> bool {
        self.missing_requirements.is_empty()
    }

    pub fn contains(&self, package: &PackageId) -> bool {
        self.missing_requirements.contains_key(package)
    }

    /// Requirements are names. The graph resolves them to the latest release in the catalog.
    pub fn requires(&self, package: &PackageId) -> impl Iterator<Item = &PackageId> {
        neighbors(&self.requires.dependencies, package)
    }

    pub fn required_by(&self, package: &PackageId) -> impl Iterator<Item = &PackageId> {
        neighbors(&self.requires.dependents, package)
    }

    pub fn missing_requirements(&self, package: &PackageId) -> Option<&BTreeSet<String>> {
        self.missing_requirements.get(package)
    }

    pub fn requires_installed(&self, package: &PackageId) -> bool {
        self.missing_requirements(package)
            .is_some_and(BTreeSet::is_empty)
    }

    /// Includes are explicit releases. The edges retain references to packages absent from the catalog.
    /// The manifest and the theory finder handle checksum checks.
    pub fn includes(&self, package: &PackageId) -> impl Iterator<Item = &PackageId> {
        neighbors(&self.includes.dependencies, package)
    }

    pub fn included_by(&self, package: &PackageId) -> impl Iterator<Item = &PackageId> {
        neighbors(&self.includes.dependents, package)
    }

    /// Includes and resolved requirements whose names descend from the package's name.
    pub fn subtheories(&self, package: &PackageId) -> impl Iterator<Item = &PackageId> {
        neighbors(&self.subtheories.dependencies, package)
    }

    pub fn subtheory_of(&self, package: &PackageId) -> impl Iterator<Item = &PackageId> {
        neighbors(&self.subtheories.dependents, package)
    }

    /// Tests whether the catalog can resolve all required names under this package's name.
    /// Explicit includes are tracked by release even when their entries are absent.
    pub fn subtheories_installed(&self, package: &PackageId) -> bool {
        self.missing_requirements(package).is_some_and(|missing| {
            missing
                .iter()
                .all(|name| !is_subtheory_name(&package.name, name))
        })
    }
}

fn is_subtheory_name(parent: &str, child: &str) -> bool {
    child
        .strip_prefix(parent)
        .is_some_and(|suffix| suffix.starts_with('-'))
}

type Adjacency = BTreeMap<PackageId, BTreeSet<PackageId>>;

#[derive(Debug, Default)]
struct Edges {
    dependencies: Adjacency,
    dependents: Adjacency,
}

impl Edges {
    fn add(&mut self, package: &PackageId, dependency: &PackageId) {
        self.dependencies
            .entry(package.clone())
            .or_default()
            .insert(dependency.clone());
        self.dependents
            .entry(dependency.clone())
            .or_default()
            .insert(package.clone());
    }
}

fn neighbors<'a>(edges: &'a Adjacency, package: &PackageId) -> impl Iterator<Item = &'a PackageId> {
    edges.get(package).into_iter().flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_requirements_and_release_includes_resolve_independently() {
        let bundle: PackageInformation = r#"
            name: example
            version: 1
            requires: example-child
            requires: example-absent
            main {
                package: example-child-2.2
            }
        "#
        .parse()
        .unwrap();
        let newer: PackageInformation = "name: example-child\nversion: 2.10\nmain {}\n"
            .parse()
            .unwrap();
        let older: PackageInformation = "name: example-child\nversion: 2.2\nmain {}\n"
            .parse()
            .unwrap();

        let graph = PackageDependency::from_packages([&bundle, &newer, &older]);
        let id = bundle.id();
        assert_eq!(graph.requires(id).collect::<Vec<_>>(), [newer.id()]);
        assert_eq!(graph.includes(id).collect::<Vec<_>>(), [older.id()]);
        assert_eq!(graph.required_by(newer.id()).collect::<Vec<_>>(), [id]);
        assert_eq!(graph.included_by(older.id()).collect::<Vec<_>>(), [id]);
        assert_eq!(
            graph.subtheories(id).collect::<Vec<_>>(),
            [older.id(), newer.id()]
        );
        assert_eq!(
            graph.missing_requirements(id),
            Some(&BTreeSet::from(["example-absent".to_owned()]))
        );
        assert!(!graph.requires_installed(id));
        assert!(!graph.subtheories_installed(id));
    }
}
