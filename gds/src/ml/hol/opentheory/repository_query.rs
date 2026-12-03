// Original RepositoryQuery source copyright (c) 2012 Joe Leslie-Hurd.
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

//! Local package queries over an OpenTheory catalog.

mod parser;

use std::collections::{BTreeMap, BTreeSet};

use super::{
    package_dependency::PackageDependency, repository::Repository, theory_graph::PackageId,
};

pub use parser::QueryParseError;

pub type PackageSet = BTreeSet<PackageId>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Selection {
    Name(String),
    Release(PackageId),
    All,
    None,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Predicate {
    Empty,
    Closed,
    Acyclic,
    Not(Box<Self>),
    And(Box<Self>, Box<Self>),
    Or(Box<Self>, Box<Self>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RepositoryQuery {
    Identity,
    Constant(Selection),
    Filter(Predicate),
    Requires,
    RequiredBy,
    Includes,
    IncludedBy,
    Subtheories,
    SubtheoryOf,
    Versions,
    Latest,
    Deprecated,
    Obsolete,
    Union(Box<Self>, Box<Self>),
    Intersect(Box<Self>, Box<Self>),
    Difference(Box<Self>, Box<Self>),
    ReflexiveTransitive(Box<Self>),
    Transitive(Box<Self>),
    Optional(Box<Self>),
    /// Apply the right query first, as in `Includes example-1.0`.
    Compose(Box<Self>, Box<Self>),
}

impl RepositoryQuery {
    /// Evaluate from the latest non-empty releases outside a parent package's subtheories.
    pub fn evaluate(&self, repository: &Repository) -> PackageSet {
        let catalog = Catalog::new(repository);
        let subtheories = catalog.related(&catalog.all, PackageDependency::subtheories);
        let mut roots = latest(&catalog.all);
        roots.retain(|id| !subtheories.contains(id) && !catalog.is_empty_package(id));
        catalog.apply(self, &roots)
    }

    /// Apply a query to an explicit input set of releases.
    pub fn evaluate_from(&self, repository: &Repository, input: &PackageSet) -> PackageSet {
        Catalog::new(repository).apply(self, input)
    }
}

struct Catalog<'a> {
    repository: &'a Repository,
    all: PackageSet,
    dependencies: PackageDependency,
}

impl<'a> Catalog<'a> {
    fn new(repository: &'a Repository) -> Self {
        Self {
            repository,
            all: repository
                .packages()
                .map(|entry| entry.information.id().clone())
                .collect(),
            dependencies: repository.dependencies(),
        }
    }

    fn apply(&self, query: &RepositoryQuery, input: &PackageSet) -> PackageSet {
        use RepositoryQuery::*;
        match query {
            Identity => input.clone(),
            Constant(selection) => self.select(selection),
            Filter(predicate) => self.filter(predicate, input),
            Requires => self.related(input, PackageDependency::requires),
            RequiredBy => self.related(input, PackageDependency::required_by),
            Includes => self.related(input, PackageDependency::includes),
            IncludedBy => self.related(input, PackageDependency::included_by),
            Subtheories => self.related(input, PackageDependency::subtheories),
            SubtheoryOf => self.related(input, PackageDependency::subtheory_of),
            Versions => {
                let names: BTreeSet<_> = input.iter().map(|id| &id.name).collect();
                self.all
                    .iter()
                    .filter(|id| names.contains(&id.name))
                    .cloned()
                    .collect()
            }
            Latest => latest(input),
            Deprecated => {
                let closure = close(input.clone(), |set| self.dependencies_of(set));
                closure.difference(&latest(&closure)).cloned().collect()
            }
            Obsolete => {
                let closure = close(input.clone(), |set| self.dependencies_of(set));
                self.all.difference(&closure).cloned().collect()
            }
            Union(left, right) => self
                .apply(left, input)
                .union(&self.apply(right, input))
                .cloned()
                .collect(),
            Intersect(left, right) => self
                .apply(left, input)
                .intersection(&self.apply(right, input))
                .cloned()
                .collect(),
            Difference(left, right) => self
                .apply(left, input)
                .difference(&self.apply(right, input))
                .cloned()
                .collect(),
            ReflexiveTransitive(inner) => close(input.clone(), |set| self.apply(inner, set)),
            Transitive(inner) => close(self.apply(inner, input), |set| self.apply(inner, set)),
            Optional(inner) => input.union(&self.apply(inner, input)).cloned().collect(),
            Compose(left, right) => self.apply(left, &self.apply(right, input)),
        }
    }

    fn select(&self, selection: &Selection) -> PackageSet {
        match selection {
            Selection::All => self.all.clone(),
            Selection::None => PackageSet::new(),
            Selection::Release(id) => self.all.get(id).cloned().into_iter().collect(),
            Selection::Name(name) => self
                .all
                .iter()
                .rev()
                .find(|id| id.name == *name)
                .cloned()
                .into_iter()
                .collect(),
        }
    }

    fn related<'g, I>(
        &'g self,
        input: &PackageSet,
        neighbors: impl Fn(&'g PackageDependency, &PackageId) -> I,
    ) -> PackageSet
    where
        I: Iterator<Item = &'g PackageId>,
    {
        input
            .iter()
            .flat_map(|id| neighbors(&self.dependencies, id))
            .cloned()
            .collect()
    }

    fn dependencies_of(&self, input: &PackageSet) -> PackageSet {
        let mut result = self.related(input, PackageDependency::requires);
        result.extend(self.related(input, PackageDependency::includes));
        result
    }

    fn dependencies_within(&self, id: &PackageId, set: &PackageSet) -> bool {
        self.dependencies
            .requires(id)
            .chain(self.dependencies.includes(id))
            .all(|dep| set.contains(dep))
    }

    fn is_empty_package(&self, id: &PackageId) -> bool {
        self.repository
            .get(id)
            .is_some_and(|entry| entry.information.empty_theories())
    }

    fn filter(&self, predicate: &Predicate, input: &PackageSet) -> PackageSet {
        if input.is_empty() {
            return PackageSet::new();
        }
        match predicate {
            Predicate::Empty => input
                .iter()
                .filter(|id| self.is_empty_package(id))
                .cloned()
                .collect(),
            Predicate::Closed => input.intersection(&self.closed()).cloned().collect(),
            Predicate::Acyclic => {
                let acyclic = close(PackageSet::new(), |accepted| {
                    self.all
                        .iter()
                        .filter(|id| self.dependencies_within(id, accepted))
                        .cloned()
                        .collect()
                });
                input.intersection(&acyclic).cloned().collect()
            }
            Predicate::Not(inner) => input
                .difference(&self.filter(inner, input))
                .cloned()
                .collect(),
            Predicate::And(left, right) => self.filter(right, &self.filter(left, input)),
            Predicate::Or(left, right) => {
                let mut output = self.filter(left, input);
                output.extend(self.filter(right, &input.difference(&output).cloned().collect()));
                output
            }
        }
    }

    fn closed(&self) -> PackageSet {
        let mut closed: PackageSet = self
            .all
            .iter()
            .filter(|id| self.dependencies.requires_installed(id))
            .cloned()
            .collect();
        loop {
            let before = closed.len();
            closed = closed
                .iter()
                .filter(|id| self.dependencies_within(id, &closed))
                .cloned()
                .collect();
            if closed.len() == before {
                return closed;
            }
        }
    }
}

fn latest(input: &PackageSet) -> PackageSet {
    let mut versions = BTreeMap::new();
    for id in input {
        versions.insert(&id.name, id);
    }
    versions.into_values().cloned().collect()
}

fn close(mut input: PackageSet, expand: impl Fn(&PackageSet) -> PackageSet) -> PackageSet {
    loop {
        let before = input.len();
        input.extend(expand(&input));
        if input.len() == before {
            return input;
        }
    }
}
