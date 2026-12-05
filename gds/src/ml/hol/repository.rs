// Original Repository and RepositoryChecksums source copyright (c) 2009-2010 Joe Leslie-Hurd.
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

//! Local OpenTheory package catalogs and the TheoryGraph finder.

mod install;

use std::collections::{btree_map::Entry, BTreeMap};
use std::fs;
use std::path::{Path, PathBuf};

use super::{
    object_read::ArticleReadError,
    package::{read, valid_checksum, PackageError, PackageInformation},
    package_dependency::PackageDependency,
    package_tarball::{PackageTarball, TarballError},
    package_theorems::PackageTheorems,
    theory_graph::{GraphError, Package, PackageId, RealizedTheory, Specification, TheoryGraph},
};

#[derive(Clone, Debug)]
pub struct PackageEntry {
    pub information: PackageInformation,
    pub manifest: PathBuf,
    pub checksum: Option<String>,
}

impl PackageEntry {
    /// Read the release's generated theorem catalog alongside its manifest.
    pub fn read_theorems(&self) -> Result<PackageTheorems, ArticleReadError> {
        let id = self.information.id();
        let path = self.manifest.with_file_name(PackageTheorems::filename(id));
        PackageTheorems::read_file(id.clone(), path)
    }

    /// Verify the compressed bytes against this installed index entry.
    pub fn verify_archive(&self, path: impl AsRef<Path>) -> Result<PackageTarball, TarballError> {
        let id = self.information.id();
        let checksum = self
            .checksum
            .as_deref()
            .ok_or_else(|| TarballError::ChecksumUnavailable(id.clone()))?;
        let archive = PackageTarball::read_verified(path, checksum)?;
        if archive.id() != id {
            return Err(TarballError::PackageMismatch {
                expected: id.clone(),
                actual: archive.id().clone(),
            });
        }
        Ok(archive)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Repository {
    packages: BTreeMap<PackageId, PackageEntry>,
}

impl Repository {
    /// Open a directory of .thy manifests or package subdirectories, such as data/theories.
    pub fn open_source(root: impl AsRef<Path>) -> Result<Self, PackageError> {
        let root = root.as_ref();
        let entries = |directory: &Path| -> Result<Vec<_>, PackageError> {
            fs::read_dir(directory)
                .and_then(|entries| entries.collect())
                .map_err(|error| PackageError::new(error.to_string()).at_path(directory))
        };

        let mut paths = Vec::new();
        for entry in entries(root)? {
            let path = entry.path();
            if entry
                .file_type()
                .map_err(|error| PackageError::new(error.to_string()).at_path(&path))?
                .is_dir()
            {
                paths.extend(entries(&path)?.into_iter().map(|entry| entry.path()));
            } else {
                paths.push(path);
            }
        }
        paths.retain(|path| {
            path.extension().is_some_and(|extension| extension == "thy") && path.is_file()
        });
        paths.sort();

        let mut repository = Self::default();
        for manifest in paths {
            let information = PackageInformation::read_file(&manifest)?;
            repository.insert(PackageEntry {
                information,
                manifest,
                checksum: None,
            })?;
        }
        Ok(repository)
    }

    /// Open OpenTheory's installed.pkg index and its unpacked packages.
    /// Checksums come from the installed index, as they do for the SML finder.
    pub fn open_installed(root: impl AsRef<Path>) -> Result<Self, PackageError> {
        let root = root.as_ref();
        let index = root.join("installed.pkg");
        let text = read(&index)?;
        let mut repository = Self::default();
        for (index_line, line) in text.lines().enumerate() {
            if line.is_empty() {
                continue;
            }
            let bad_entry = || {
                PackageError::new(format!(
                    "invalid installed package entry on line {}",
                    index_line + 1
                ))
                .at_path(&index)
            };
            let (id, checksum) = line.split_once(' ').ok_or_else(bad_entry)?;
            let id: PackageId = id.parse().map_err(|_| bad_entry())?;
            if !valid_checksum(checksum) {
                return Err(bad_entry());
            }
            let manifest = root
                .join("packages")
                .join(id.to_string())
                .join(format!("{}.thy", id.name));
            let information = PackageInformation::read_file(&manifest)?;
            if information.id() != &id {
                return Err(PackageError::new(format!(
                    "manifest identifies {}, expected {id}",
                    information.id()
                ))
                .at_path(&manifest));
            }
            repository.insert(PackageEntry {
                information,
                manifest,
                checksum: Some(checksum.to_owned()),
            })?;
        }
        Ok(repository)
    }

    /// Derive package relationships from this catalog without replaying articles.
    pub fn dependencies(&self) -> PackageDependency {
        PackageDependency::from_packages(self.packages.values().map(|entry| &entry.information))
    }

    pub fn packages(&self) -> impl Iterator<Item = &PackageEntry> {
        self.packages.values()
    }

    pub fn get(&self, id: &PackageId) -> Option<&PackageEntry> {
        self.packages.get(id)
    }

    pub fn find(
        &self,
        id: &PackageId,
        checksum: Option<&str>,
    ) -> Result<Option<Package>, PackageError> {
        let entry = self
            .get(id)
            .filter(|entry| checksum.is_none() || entry.checksum.as_deref() == checksum);
        entry
            .map(|entry| {
                let directory = entry
                    .manifest
                    .parent()
                    .expect("a manifest file has a parent path");
                entry
                    .information
                    .realize(directory, entry.checksum.clone())
                    .map_err(|error| error.at_path(&entry.manifest))
            })
            .transpose()
    }

    /// Run TheoryGraph with this catalog as the source of recursively included releases.
    pub fn import(
        &self,
        graph: &mut TheoryGraph,
        spec: &Specification,
    ) -> Result<RealizedTheory, GraphError> {
        graph.try_import(spec, |id, checksum| {
            self.find(id, checksum)
                .map_err(|error| GraphError::PackageSource(Box::new(error)))
        })
    }

    fn insert(&mut self, entry: PackageEntry) -> Result<(), PackageError> {
        let id = entry.information.id().clone();
        match self.packages.entry(id) {
            Entry::Vacant(slot) => {
                slot.insert(entry);
                Ok(())
            }
            Entry::Occupied(slot) => Err(PackageError::new(format!(
                "duplicate package {} (also in {})",
                slot.key(),
                slot.get().manifest.display()
            ))
            .at_path(&entry.manifest)),
        }
    }
}
