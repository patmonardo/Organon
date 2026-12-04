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

//! Local staging and installation for an initialized OpenTheory repository.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use super::super::{
    interpretation::Interpretation,
    package_tarball::ChecksumAlgorithm,
    package_theorems::PackageTheorems,
    theory::TheorySet,
    theory_graph::{NativeTheoryBackend, RealizedTheory},
};
use super::{
    PackageEntry, PackageError, PackageId, PackageTarball, Repository, Specification, TheoryGraph,
};

impl Repository {
    /// Verify and stage a local tarball. Pass an expected digest to check it
    /// before reading the archive. Otherwise the returned digest is SHA-1.
    /// The repository must already have an installed.pkg index (possibly empty).
    pub fn stage_tarball(
        root: impl AsRef<Path>,
        path: impl AsRef<Path>,
        expected: Option<&str>,
    ) -> Result<(PackageId, String), PackageError> {
        let root = root.as_ref();
        let path = path.as_ref();
        let archive = match expected {
            Some(checksum) => PackageTarball::read_verified(path, checksum),
            None => PackageTarball::read_file(path),
        }
        .map_err(|error| at(path, error))?;
        let id = archive.id();
        let checksum =
            expected.map_or_else(|| archive.checksum(ChecksumAlgorithm::Sha1), str::to_owned);

        let work = WriteDirectory::acquire(root)?;
        let mut repository = Self::open_installed(root)?;
        let staging = root.join("staging");
        let destination = staging.join(id.to_string());
        repository.check_available(id, &root.join("packages").join(id.to_string()))?;
        ensure_absent(&destination)?;

        let directory = unpack_package(&archive, &work.path)?;
        repository.check_archive(&archive, &checksum, &directory)?;
        fs::create_dir_all(&staging).map_err(|error| at(&staging, error))?;
        fs::rename(&directory, &destination).map_err(|error| at(&destination, error))?;
        Ok((id.clone(), checksum))
    }

    /// Install a release using the digest returned by staging (or an external
    /// catalog). Re-extract and replay the verified archive before publishing it.
    /// Generate the release's theorem catalog from the replayed exports.
    /// Concurrent calls through this API fail while a writer holds the lock.
    /// If interrupted, inspect the repository and .organon-opentheory-write
    /// before clearing the lock and retrying.
    pub fn install_staged(
        root: impl AsRef<Path>,
        id: &PackageId,
        checksum: &str,
    ) -> Result<(), PackageError> {
        let root = root.as_ref();
        // PackageId has public fields. Recheck before using an ID as a path.
        let release = id.to_string();
        if release.parse::<PackageId>()? != *id {
            return Err(PackageError::new(format!("invalid package ID {id}")));
        }

        let work = WriteDirectory::acquire(root)?;
        let mut repository = Self::open_installed(root)?;
        let packages = root.join("packages");
        let destination = packages.join(&release);
        repository.check_available(id, &destination)?;

        let staged = root.join("staging").join(&release);
        let tarball = staged.join(format!("{release}.tgz"));
        let archive = PackageTarball::read_verified(&tarball, checksum)
            .map_err(|error| at(&tarball, error))?;
        if archive.id() != id {
            return Err(at(
                &tarball,
                format!("archive contains {}, expected {id}", archive.id()),
            ));
        }
        let directory = unpack_package(&archive, &work.path)?;
        let theory = repository.check_archive(&archive, checksum, &directory)?;
        let catalog = directory.join(PackageTheorems::filename(id));
        ensure_absent(&catalog)?;
        let summary = theory.summary(&NativeTheoryBackend);
        let text =
            PackageTheorems::to_text(id, &summary.provides).map_err(|error| at(&catalog, error))?;
        fs::write(&catalog, text).map_err(|error| at(&catalog, error))?;

        let index = root.join("installed.pkg");
        let pending_index = work.path.join("installed.pkg");
        let mut entries = String::new();
        for (id, entry) in &repository.packages {
            let checksum = entry
                .checksum
                .as_deref()
                .expect("installed entry has a checksum");
            entries.push_str(&format!("{id} {checksum}\n"));
        }
        fs::write(&pending_index, entries).map_err(|error| at(&pending_index, error))?;
        fs::create_dir_all(&packages).map_err(|error| at(&packages, error))?;

        // Claim the stage before publishing. Restore it if the commit fails.
        let claimed_stage = work.path.join("stage");
        fs::rename(&staged, &claimed_stage).map_err(|error| at(&staged, error))?;
        if let Err(error) = fs::rename(&directory, &destination) {
            return Err(work.restore_stage(&claimed_stage, &staged, at(&destination, error)));
        }
        if let Err(error) = fs::rename(&pending_index, &index) {
            let mut error = at(&index, error);
            if let Err(rollback) = fs::rename(&destination, &directory) {
                error = at(
                    &index,
                    format!(
                        "{error}; could not roll back {}: {rollback}",
                        destination.display()
                    ),
                );
            }
            return Err(work.restore_stage(&claimed_stage, &staged, error));
        }
        Ok(())
    }

    fn check_available(&self, id: &PackageId, path: &Path) -> Result<(), PackageError> {
        if self.get(id).is_some() {
            return Err(at(path, format!("{id} is already installed")));
        }
        ensure_absent(path)
    }

    fn check_archive(
        &mut self,
        archive: &PackageTarball,
        checksum: &str,
        directory: &Path,
    ) -> Result<RealizedTheory, PackageError> {
        let manifest = directory.join(archive.theory_file());
        for (id, checksum) in archive.information().includes() {
            let installed = self
                .get(id)
                .is_some_and(|entry| checksum.is_none() || entry.checksum.as_deref() == checksum);
            if !installed {
                let release = match checksum {
                    Some(digest) => format!("{id} with checksum {digest}"),
                    None => id.to_string(),
                };
                return Err(at(
                    &manifest,
                    format!("included package {release} is not installed"),
                ));
            }
        }
        self.insert(PackageEntry {
            information: archive.information().clone(),
            manifest: manifest.clone(),
            checksum: Some(checksum.to_owned()),
        })?;
        let spec = Specification {
            package: archive.id().clone(),
            checksum: Some(checksum.to_owned()),
            imports: TheorySet::new(),
            interpretation: Interpretation::natural(),
        };
        self.import(&mut TheoryGraph::default(), &spec)
            .map_err(|error| at(&manifest, error))
    }
}

fn unpack_package(archive: &PackageTarball, parent: &Path) -> Result<PathBuf, PackageError> {
    let directory = archive.unpack(parent).map_err(|error| at(parent, error))?;
    let tarball = directory.join(format!("{}.tgz", archive.id()));
    ensure_absent(&tarball)?;
    archive
        .write_file(&tarball)
        .map_err(|error| at(&tarball, error))?;
    Ok(directory)
}

fn ensure_absent(path: &Path) -> Result<(), PackageError> {
    match fs::symlink_metadata(path) {
        Ok(_) => Err(at(path, "package path already exists")),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(at(path, error)),
    }
}

fn at(path: &Path, error: impl ToString) -> PackageError {
    PackageError::new(error.to_string()).at_path(path)
}

struct WriteDirectory {
    path: PathBuf,
    preserve: bool,
}

impl WriteDirectory {
    fn acquire(root: &Path) -> Result<Self, PackageError> {
        let path = root.join(".organon-opentheory-write");
        fs::create_dir(&path).map_err(|error| at(&path, error))?;
        Ok(Self {
            path,
            preserve: false,
        })
    }

    fn restore_stage(mut self, claimed: &Path, staged: &Path, error: PackageError) -> PackageError {
        if let Err(rollback) = fs::rename(claimed, staged) {
            self.preserve = true;
            return at(
                &self.path,
                format!(
                    "{error}; could not restore {}: {rollback}",
                    staged.display()
                ),
            );
        }
        error
    }
}

impl Drop for WriteDirectory {
    fn drop(&mut self) {
        if !self.preserve {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}
