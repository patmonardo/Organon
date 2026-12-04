// Original PackageInformation and PackageTheory source copyright (c) 2009 Joe Leslie-Hurd.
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

//! OpenTheory package information and named theory blocks from .thy files.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use super::{
    interpretation::{parse_rewrite, parse_rewrites, Interpretation, Rewrite},
    theory_graph::{BlockNode, Package, PackageId, TheoryBlock},
};

#[derive(Clone, Debug)]
pub struct PackageInformation {
    id: PackageId,
    tags: Vec<(String, String)>,
    blocks: Vec<ManifestBlock>,
}

#[derive(Clone, Debug)]
struct ManifestBlock {
    name: String,
    imports: Vec<String>,
    article: Option<String>,
    package: Option<PackageId>,
    checksum: Option<String>,
    rewrites: Vec<Rewrite>,
    interpretation_files: Vec<String>,
}

impl PackageInformation {
    pub fn read_file(path: impl AsRef<Path>) -> Result<Self, PackageError> {
        let path = path.as_ref();
        read(path)?
            .parse()
            .map_err(|error: PackageError| error.at_path(path))
    }

    pub fn id(&self) -> &PackageId {
        &self.id
    }

    pub fn tags(&self) -> &[(String, String)] {
        &self.tags
    }

    pub fn requires(&self) -> impl Iterator<Item = &str> {
        self.tags
            .iter()
            .filter(|(tag, _)| tag == "requires")
            .map(|(_, value)| value.as_str())
    }

    /// An empty package has only a main block and supplies no article or imports.
    pub fn empty_theories(&self) -> bool {
        matches!(self.blocks.as_slice(), [block] if block.name == "main"
            && block.article.is_none() && block.package.is_none() && block.imports.is_empty())
    }

    pub fn includes(&self) -> impl Iterator<Item = (&PackageId, Option<&str>)> {
        self.blocks.iter().filter_map(|block| {
            block
                .package
                .as_ref()
                .map(|package| (package, block.checksum.as_deref()))
        })
    }

    /// Load the blocks' interpretation files and prepare dependency-ordered input for TheoryGraph.
    pub fn realize(
        &self,
        directory: impl AsRef<Path>,
        checksum: Option<String>,
    ) -> Result<Package, PackageError> {
        let directory = directory.as_ref();
        let blocks = sort_blocks(&self.blocks)?
            .into_iter()
            .map(|block| block.realize(directory))
            .collect::<Result<_, _>>()?;
        Ok(Package {
            id: self.id.clone(),
            checksum,
            directory: directory.to_owned(),
            blocks,
        })
    }
}

impl ManifestBlock {
    fn realize(&self, directory: &Path) -> Result<TheoryBlock, PackageError> {
        let mut rewrites = self.rewrites.clone();
        for file in &self.interpretation_files {
            let path = directory.join(file);
            let text = read(&path)?;
            rewrites.extend(
                parse_rewrites(&text)
                    .map_err(|error| PackageError::new(error.to_string()).at_path(&path))?,
            );
        }
        let interpretation = Interpretation::from_rewrites(rewrites)
            .map_err(|error| PackageError::new(format!("block {}: {error}", self.name)))?;
        let node = match (&self.article, &self.package) {
            (Some(filename), None) => BlockNode::Article {
                filename: filename.clone(),
                interpretation,
            },
            (None, Some(package)) => BlockNode::Include {
                package: package.clone(),
                checksum: self.checksum.clone(),
                interpretation,
            },
            (None, None) => BlockNode::Union,
            (Some(_), Some(_)) => {
                unreachable!("manifest parser rejected conflicting block sources")
            }
        };
        Ok(TheoryBlock {
            name: self.name.clone(),
            imports: self.imports.clone(),
            node,
        })
    }
}

impl FromStr for PackageId {
    type Err = PackageError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let (name, version) = value
            .rsplit_once('-')
            .ok_or_else(|| PackageError::new("expected a package NAME-VERSION identifier"))?;
        parse_id(name, version)
    }
}

fn parse_id(name: &str, version: &str) -> Result<PackageId, PackageError> {
    if !valid_name(name) {
        return Err(PackageError::new(format!("invalid package name {name:?}")));
    }
    let version = version
        .split('.')
        .map(|part| {
            if part.len() > 1 && part.starts_with('0') || !part.bytes().all(|c| c.is_ascii_digit())
            {
                return Err(PackageError::new(format!(
                    "invalid package version {version:?}"
                )));
            }
            part.parse()
                .map_err(|_| PackageError::new(format!("invalid package version {version:?}")))
        })
        .collect::<Result<Vec<u64>, _>>()?;
    Ok(PackageId {
        name: name.to_owned(),
        version,
    })
}

fn valid_name(name: &str) -> bool {
    name.split('-').all(|part| {
        let mut chars = part.bytes();
        chars.next().is_some_and(|c| c.is_ascii_lowercase())
            && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
    })
}

pub(crate) fn valid_checksum(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

impl FromStr for PackageInformation {
    type Err = PackageError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let text = text
            .lines()
            .map(|line| {
                if line.trim_start().starts_with('#') {
                    ""
                } else {
                    line
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        let mut parser = Parser {
            source: &text,
            rest: &text,
        };
        let mut tags = Vec::new();
        let mut blocks = Vec::new();
        while !parser.is_empty() {
            let name = parser.name()?.to_owned();
            if parser.take(":") {
                if !blocks.is_empty() {
                    return Err(parser.error("package tags must precede theory blocks"));
                }
                let end = parser.rest.find('\n').unwrap_or(parser.rest.len());
                let value = parser.rest[..end]
                    .trim_start_matches([' ', '\t'])
                    .to_owned();
                parser.rest = &parser.rest[end..];
                tags.push((name, value));
            } else {
                parser.expect("{")?;
                blocks.push(parser.block(name)?);
            }
        }
        if blocks.is_empty() {
            return Err(parser.error("expected at least one theory block"));
        }
        let id = parse_id(one_tag(&tags, "name")?, one_tag(&tags, "version")?)?;
        for (_, name) in tags.iter().filter(|(tag, _)| tag == "requires") {
            if !valid_name(name) {
                return Err(PackageError::new(format!(
                    "invalid required package name {name:?}"
                )));
            }
        }
        Ok(Self { id, tags, blocks })
    }
}

fn one_tag<'a>(tags: &'a [(String, String)], name: &str) -> Result<&'a str, PackageError> {
    let mut values = tags
        .iter()
        .filter(|(tag, _)| tag == name)
        .map(|(_, value)| value.as_str());
    let value = values
        .next()
        .ok_or_else(|| PackageError::new(format!("missing {name} tag")))?;
    if values.next().is_some() {
        return Err(PackageError::new(format!("multiple {name} tags")));
    }
    Ok(value)
}

struct Parser<'a> {
    source: &'a str,
    rest: &'a str,
}

impl<'a> Parser<'a> {
    fn skip_space(&mut self) {
        self.rest = self
            .rest
            .trim_start_matches(|c: char| c.is_ascii_whitespace());
    }

    fn is_empty(&mut self) -> bool {
        self.skip_space();
        self.rest.is_empty()
    }

    fn take(&mut self, prefix: &str) -> bool {
        self.skip_space();
        match self.rest.strip_prefix(prefix) {
            Some(rest) => {
                self.rest = rest;
                true
            }
            None => false,
        }
    }

    fn expect(&mut self, value: &str) -> Result<(), PackageError> {
        if self.take(value) {
            Ok(())
        } else {
            Err(self.error(format!("expected {value:?}")))
        }
    }

    fn word(&mut self) -> &'a str {
        self.skip_space();
        let end = self
            .rest
            .find(|c: char| c.is_ascii_whitespace() || matches!(c, ':' | '{' | '}'))
            .unwrap_or(self.rest.len());
        let word = &self.rest[..end];
        self.rest = &self.rest[end..];
        word
    }

    fn name(&mut self) -> Result<&'a str, PackageError> {
        let word = self.word();
        if valid_name(word) {
            Ok(word)
        } else {
            Err(self.error(format!("invalid package or block name {word:?}")))
        }
    }

    fn filename(&mut self) -> Result<String, PackageError> {
        self.expect("\"")?;
        let mut value = String::new();
        let mut chars = self.rest.char_indices();
        while let Some((offset, ch)) = chars.next() {
            match ch {
                '"' => {
                    self.rest = &self.rest[offset + 1..];
                    return Ok(value);
                }
                '\\' => value.push(match chars.next().map(|(_, next)| next) {
                    Some(next @ ('\\' | '"')) => next,
                    Some('n') => '\n',
                    Some('t') => '\t',
                    _ => return Err(self.error("invalid filename escape")),
                }),
                '\n' | '\t' => return Err(self.error("unescaped whitespace in filename")),
                _ => value.push(ch),
            }
        }
        Err(self.error("unterminated filename"))
    }

    fn block(&mut self, name: String) -> Result<ManifestBlock, PackageError> {
        let mut block = ManifestBlock {
            name,
            imports: Vec::new(),
            article: None,
            package: None,
            checksum: None,
            rewrites: Vec::new(),
            interpretation_files: Vec::new(),
        };
        while !self.take("}") {
            let field = self.name()?;
            self.expect(":")?;
            match field {
                "import" => block.imports.push(self.name()?.to_owned()),
                "interpretation" => block.interpretation_files.push(self.filename()?),
                "interpret" => {
                    self.skip_space();
                    let (rewrite, rest) = parse_rewrite(self.rest)
                        .ok_or_else(|| self.error("expected an interpretation rewrite"))?;
                    block.rewrites.push(rewrite);
                    self.rest = rest;
                }
                "article" if block.article.is_none() => block.article = Some(self.filename()?),
                "package" if block.package.is_none() => {
                    block.package = Some(
                        self.word()
                            .parse::<PackageId>()
                            .map_err(|error| self.error(error.message))?,
                    );
                }
                "checksum" if block.checksum.is_none() => {
                    let checksum = self.word();
                    if !valid_checksum(checksum) {
                        return Err(self.error("invalid package checksum"));
                    }
                    block.checksum = Some(checksum.to_owned());
                }
                _ => return Err(self.error(format!("unknown or repeated block field {field:?}"))),
            }
        }
        if block.article.is_some() && block.package.is_some() {
            return Err(self.error("block has both an article and a package"));
        }
        if block.checksum.is_some() && block.package.is_none() {
            return Err(self.error("checksum requires a package block"));
        }
        if block.article.is_none()
            && block.package.is_none()
            && (!block.rewrites.is_empty() || !block.interpretation_files.is_empty())
        {
            return Err(self.error("union block cannot have an interpretation"));
        }
        Ok(block)
    }

    fn error(&self, message: impl Into<String>) -> PackageError {
        let offset = self.source.len() - self.rest.len();
        let line = self.source.as_bytes()[..offset]
            .iter()
            .filter(|&&c| c == b'\n')
            .count()
            + 1;
        PackageError {
            line: Some(line),
            ..PackageError::new(message)
        }
    }
}

fn sort_blocks(blocks: &[ManifestBlock]) -> Result<Vec<&ManifestBlock>, PackageError> {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Visit {
        New,
        Active,
        Done,
    }

    fn visit<'a>(
        block: &'a ManifestBlock,
        positions: &mut BTreeMap<&'a str, (&'a ManifestBlock, Visit)>,
        ordered: &mut Vec<&'a ManifestBlock>,
    ) -> Result<(), PackageError> {
        match positions[block.name.as_str()].1 {
            Visit::Done => return Ok(()),
            Visit::Active => {
                return Err(PackageError::new(format!(
                    "theory import cycle at {}",
                    block.name
                )))
            }
            Visit::New => {}
        }
        positions.insert(&block.name, (block, Visit::Active));
        for import in &block.imports {
            let &(parent, _) = positions.get(import.as_str()).ok_or_else(|| {
                PackageError::new(format!(
                    "block {} imports unknown theory {import}",
                    block.name
                ))
            })?;
            visit(parent, positions, ordered)?;
        }
        positions.insert(&block.name, (block, Visit::Done));
        ordered.push(block);
        Ok(())
    }

    let mut positions = BTreeMap::new();
    for block in blocks {
        if positions
            .insert(block.name.as_str(), (block, Visit::New))
            .is_some()
        {
            return Err(PackageError::new(format!(
                "duplicate theory block {}",
                block.name
            )));
        }
    }
    let mut ordered = Vec::with_capacity(blocks.len());
    for block in blocks {
        visit(block, &mut positions, &mut ordered)?;
    }
    Ok(ordered)
}

pub(crate) fn read(path: &Path) -> Result<String, PackageError> {
    fs::read_to_string(path).map_err(|error| PackageError::new(error.to_string()).at_path(path))
}

#[derive(Debug)]
pub struct PackageError {
    path: Option<PathBuf>,
    line: Option<usize>,
    message: String,
}

impl PackageError {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self {
            path: None,
            line: None,
            message: message.into(),
        }
    }

    pub(crate) fn at_path(mut self, path: &Path) -> Self {
        if self.path.is_none() {
            self.path = Some(path.to_owned());
        }
        self
    }
}

impl fmt::Display for PackageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(path) = &self.path {
            write!(f, "{}: ", path.display())?;
        }
        if let Some(line) = self.line {
            write!(f, "line {line}: ")?;
        }
        f.write_str(&self.message)
    }
}

impl std::error::Error for PackageError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ml::hol::opentheory::name::Name;

    #[test]
    fn manifest_preserves_metadata_and_realizes_its_blocks_in_import_order() {
        let package: PackageInformation = r#"
            name: test-pkg
            version: 1.2
            requires: some-package
            main { import: body }
            body {
                interpret: const "Old.name" as "New.name"
                package: other-1.2
                checksum: af01
            }
        "#
        .parse()
        .unwrap();
        assert_eq!(package.id().to_string(), "test-pkg-1.2");
        assert_eq!(package.requires().collect::<Vec<_>>(), ["some-package"]);
        let (included, checksum) = package.includes().next().unwrap();
        assert_eq!(included.to_string(), "other-1.2");
        assert_eq!(checksum, Some("af01"));

        let realized = package.realize("/unused", None).unwrap();
        assert_eq!(realized.blocks[0].name, "body");
        assert_eq!(realized.blocks[1].name, "main");
        let BlockNode::Include { interpretation, .. } = &realized.blocks[0].node else {
            panic!("expected an include");
        };
        let name = Name::from_quoted(r#""Old.name""#).unwrap();
        assert_eq!(
            interpretation.interpret_const(&name).quoted(),
            r#""New.name""#
        );
    }

    #[test]
    fn realization_rejects_a_cycle_between_named_blocks() {
        let package: PackageInformation =
            "name: cyclic\nversion: 1\nmain {import: other} other {import: main}"
                .parse()
                .unwrap();
        let error = package.realize("/unused", None).unwrap_err();
        assert!(error.to_string().contains("theory import cycle"));
    }
}
