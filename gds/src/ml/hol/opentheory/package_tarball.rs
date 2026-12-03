// Original PackageTarball source copyright (c) 2010 Joe Leslie-Hurd.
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

//! Pack, inspect, verify, and unpack local OpenTheory .tgz files.

use std::collections::BTreeSet;
use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};

use flate2::{read::MultiGzDecoder, write::GzEncoder, Compression};
use sha1::{Digest, Sha1};
use sha2::Sha256;
use tar::{Archive, Builder};

use super::{
    package::{valid_checksum, PackageError, PackageInformation},
    theory_graph::PackageId,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChecksumAlgorithm {
    /// The default used by OpenTheory's shasum --binary configuration.
    #[default]
    Sha1,
    Sha256,
}

pub struct PackageTarball {
    compressed: Vec<u8>,
    information: PackageInformation,
    theory_file: String,
    other_files: Vec<String>,
}

impl PackageTarball {
    pub fn read_file(path: impl AsRef<Path>) -> Result<Self, TarballError> {
        Self::from_bytes(fs::read(path)?)
    }

    /// Verify the compressed bytes before opening the tar stream.
    pub fn read_verified(path: impl AsRef<Path>, expected: &str) -> Result<Self, TarballError> {
        let bytes = fs::read(path)?;
        verify(&bytes, expected)?;
        Self::from_bytes(bytes)
    }

    pub fn from_bytes(compressed: Vec<u8>) -> Result<Self, TarballError> {
        let (information, theory_file, other_files) = inspect(&compressed)?;
        Ok(Self {
            compressed,
            information,
            theory_file,
            other_files,
        })
    }

    /// Build an archive from files in an unpacked package directory.
    /// The callers supply the exact files to include, including the .thy manifest.
    pub fn pack(
        directory: impl AsRef<Path>,
        package: &PackageId,
        files: impl IntoIterator<Item = impl AsRef<Path>>,
    ) -> Result<Self, TarballError> {
        let root = package.to_string();
        if root.parse::<PackageId>().ok().as_ref() != Some(package) {
            return Err(TarballError::Format(format!(
                "invalid package identity {root}"
            )));
        }

        let directory = directory.as_ref();
        let mut builder = Builder::new(GzEncoder::new(Vec::new(), Compression::default()));
        for file in files {
            let file = file.as_ref();
            if !matches!(
                file.components().collect::<Vec<_>>().as_slice(),
                [Component::Normal(_)]
            ) || file.file_name() != Some(file.as_os_str())
            {
                return Err(TarballError::Format(format!(
                    "expected a package filename, got {}",
                    file.display()
                )));
            }
            let source = directory.join(file);
            if !fs::symlink_metadata(&source)?.is_file() {
                return Err(TarballError::Format(format!(
                    "not a regular package file: {}",
                    source.display()
                )));
            }
            builder.append_path_with_name(source, Path::new(&root).join(file))?;
        }
        Self::from_bytes(builder.into_inner()?.finish()?)
    }

    pub fn information(&self) -> &PackageInformation {
        &self.information
    }

    pub fn id(&self) -> &PackageId {
        self.information.id()
    }

    pub fn theory_file(&self) -> &str {
        &self.theory_file
    }

    pub fn other_files(&self) -> &[String] {
        &self.other_files
    }

    pub fn checksum(&self, algorithm: ChecksumAlgorithm) -> String {
        digest(&self.compressed, algorithm)
    }

    pub fn verify_checksum(&self, expected: &str) -> Result<(), TarballError> {
        verify(&self.compressed, expected)
    }

    pub fn write_file(&self, path: impl AsRef<Path>) -> Result<(), TarballError> {
        fs::write(path, &self.compressed)?;
        Ok(())
    }

    /// Extract into a new NAME-VERSION directory under the supplied root.
    /// An existing package directory is left intact.
    pub fn unpack(&self, root: impl AsRef<Path>) -> Result<PathBuf, TarballError> {
        let directory = root.as_ref().join(self.id().to_string());
        fs::create_dir(&directory)?;
        if let Err(error) = self.extract_into(&directory) {
            if let Err(cleanup) = fs::remove_dir_all(&directory) {
                return Err(TarballError::Cleanup {
                    directory,
                    error: Box::new(error),
                    cleanup,
                });
            }
            return Err(error);
        }
        Ok(directory)
    }

    fn extract_into(&self, directory: &Path) -> Result<(), TarballError> {
        let mut archive = Archive::new(MultiGzDecoder::new(self.compressed.as_slice()));
        for entry in archive.entries()? {
            let mut entry = entry?;
            let path = entry.path_bytes();
            let (_, basename) = member_names(&path)?;
            let destination = directory.join(basename);
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(destination)?;
            io::copy(&mut entry, &mut file)?;
        }
        Ok(())
    }
}

fn digest(bytes: &[u8], algorithm: ChecksumAlgorithm) -> String {
    match algorithm {
        ChecksumAlgorithm::Sha1 => format!("{:x}", Sha1::digest(bytes)),
        ChecksumAlgorithm::Sha256 => format!("{:x}", Sha256::digest(bytes)),
    }
}

fn verify(bytes: &[u8], expected: &str) -> Result<(), TarballError> {
    let algorithm = match expected.len() {
        40 if valid_checksum(expected) => ChecksumAlgorithm::Sha1,
        64 if valid_checksum(expected) => ChecksumAlgorithm::Sha256,
        _ => return Err(TarballError::ChecksumFormat),
    };
    let actual = digest(bytes, algorithm);
    if actual != expected {
        return Err(TarballError::ChecksumMismatch {
            expected: expected.to_owned(),
            actual,
        });
    }
    Ok(())
}

fn inspect(compressed: &[u8]) -> Result<(PackageInformation, String, Vec<String>), TarballError> {
    let mut archive = Archive::new(MultiGzDecoder::new(compressed));
    let mut names = BTreeSet::new();
    let mut package_id: Option<PackageId> = None;
    let mut manifest = None;
    let mut other = Vec::new();
    for entry in archive.entries()? {
        let mut entry = entry?;
        let path = entry.path_bytes();
        let (directory, basename) = member_names(&path)?;
        if !entry.header().entry_type().is_file() {
            return Err(TarballError::Format(format!(
                "{} is not a regular package entry",
                String::from_utf8_lossy(&path)
            )));
        }
        let member_id: PackageId = directory.parse()?;
        let id = package_id.get_or_insert_with(|| member_id.clone());
        if id != &member_id {
            return Err(TarballError::Format(
                "entries use different package directories".into(),
            ));
        }
        let basename = basename.to_owned();
        if !names.insert(basename.clone()) {
            return Err(TarballError::Format(format!(
                "duplicate archive member {basename}"
            )));
        }
        if basename == format!("{}.thy", id.name) {
            let mut text = String::new();
            entry.read_to_string(&mut text)?;
            let information: PackageInformation = text.parse()?;
            if information.id() != id {
                return Err(TarballError::PackageMismatch {
                    expected: id.clone(),
                    actual: information.id().clone(),
                });
            }
            manifest = Some((information, basename));
        } else {
            other.push(basename);
            io::copy(&mut entry, &mut io::sink())?;
        }
    }
    // Tar may stop at an end marker before the gzip footer has been checked.
    io::copy(&mut archive.into_inner(), &mut io::sink())?;
    let (information, theory_file) = manifest
        .ok_or_else(|| TarballError::Format("archive has no package .thy manifest".into()))?;
    Ok((information, theory_file, other))
}

fn member_names(path: &[u8]) -> Result<(&str, &str), TarballError> {
    let invalid = || {
        TarballError::Format(format!(
            "expected a NAME-VERSION/filename archive member, got {}",
            String::from_utf8_lossy(path),
        ))
    };
    let path = std::str::from_utf8(path).map_err(|_| invalid())?;
    let (directory, basename) = path.split_once('/').ok_or_else(invalid)?;
    if directory.is_empty()
        || basename.is_empty()
        || basename.contains(['/', '\\', '\0'])
        || matches!(directory, "." | "..")
        || matches!(basename, "." | "..")
        || !matches!(
            Path::new(basename)
                .components()
                .collect::<Vec<_>>()
                .as_slice(),
            [Component::Normal(_)]
        )
    {
        return Err(invalid());
    }
    Ok((directory, basename))
}

#[derive(Debug)]
pub enum TarballError {
    Io(io::Error),
    Package(PackageError),
    Format(String),
    ChecksumUnavailable(PackageId),
    ChecksumFormat,
    ChecksumMismatch {
        expected: String,
        actual: String,
    },
    PackageMismatch {
        expected: PackageId,
        actual: PackageId,
    },
    Cleanup {
        directory: PathBuf,
        error: Box<TarballError>,
        cleanup: io::Error,
    },
}

impl From<io::Error> for TarballError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<PackageError> for TarballError {
    fn from(error: PackageError) -> Self {
        Self::Package(error)
    }
}

impl fmt::Display for TarballError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => error.fmt(f),
            Self::Package(error) => error.fmt(f),
            Self::Format(message) => f.write_str(message),
            Self::ChecksumUnavailable(id) => write!(f, "no indexed archive checksum for {id}"),
            Self::ChecksumFormat => f.write_str("expected a lowercase SHA-1 or SHA-256 checksum"),
            Self::ChecksumMismatch { expected, actual } => {
                write!(f, "archive checksum is {actual}, expected {expected}")
            }
            Self::PackageMismatch { expected, actual } => {
                write!(f, "archive contains {actual}, expected {expected}")
            }
            Self::Cleanup {
                directory,
                error,
                cleanup,
            } => write!(
                f,
                "{error}; cleaning {} failed: {cleanup}",
                directory.display()
            ),
        }
    }
}

impl std::error::Error for TarballError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Package(error) => Some(error),
            Self::Cleanup { error, .. } => Some(error),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compressed(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut builder = Builder::new(GzEncoder::new(Vec::new(), Compression::default()));
        for (path, bytes) in files {
            let mut header = tar::Header::new_gnu();
            header.set_mode(0o644);
            header.set_size(bytes.len() as u64);
            builder.append_data(&mut header, path, *bytes).unwrap();
        }
        builder.into_inner().unwrap().finish().unwrap()
    }

    const MANIFEST: &[u8] = b"name: demo\nversion: 1.0\nmain {}\n";

    #[test]
    fn validates_the_package_header_and_both_checksum_sizes() {
        let archive = PackageTarball::from_bytes(compressed(&[
            ("demo-1.0/demo.thy", MANIFEST),
            ("demo-1.0/notes", b"notes"),
        ]))
        .unwrap();
        assert_eq!(archive.id().to_string(), "demo-1.0");
        assert_eq!(archive.theory_file(), "demo.thy");
        assert_eq!(archive.other_files(), ["notes"]);
        for algorithm in [ChecksumAlgorithm::Sha1, ChecksumAlgorithm::Sha256] {
            archive
                .verify_checksum(&archive.checksum(algorithm))
                .unwrap();
        }
        assert!(matches!(
            archive.verify_checksum(&"0".repeat(40)),
            Err(TarballError::ChecksumMismatch { .. })
        ));
    }

    #[test]
    fn rejects_entries_outside_the_flat_package_layout_and_duplicate_names() {
        for files in [
            vec![("demo-1.0/demo.thy", MANIFEST), ("demo-1.0/dir/item", b"")],
            vec![("demo-1.0/demo.thy", MANIFEST), ("other-1.0/item", b"")],
            vec![
                ("demo-1.0/demo.thy", MANIFEST),
                ("demo-1.0/demo.thy", MANIFEST),
            ],
        ] {
            assert!(matches!(
                PackageTarball::from_bytes(compressed(&files)),
                Err(TarballError::Format(_))
            ));
        }
    }

    #[test]
    fn rejects_a_mismatched_manifest_and_a_corrupt_gzip_footer() {
        assert!(matches!(
            PackageTarball::from_bytes(compressed(&[("demo-2.0/demo.thy", MANIFEST)])),
            Err(TarballError::PackageMismatch { .. })
        ));
        let mut corrupt = compressed(&[("demo-1.0/demo.thy", MANIFEST)]);
        let footer = corrupt.len() - 8;
        corrupt[footer] ^= 0x01;
        assert!(PackageTarball::from_bytes(corrupt).is_err());
    }
}
