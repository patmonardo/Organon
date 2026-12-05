// Original Interpretation source copyright (c) 2004 Joe Leslie-Hurd.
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

//! OpenTheory constant and type-operator name interpretations.

use std::cmp::Ordering;
use std::collections::{btree_map::Entry, BTreeMap};
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use super::{name::Name, object_thms::ObjectThms};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rewrite {
    TypeOp(Name, Name),
    Const(Name, Name),
}

impl Ord for Rewrite {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::TypeOp(a, b), Self::TypeOp(c, d)) | (Self::Const(a, b), Self::Const(c, d)) => {
                b.cmp(d).then_with(|| a.cmp(c))
            }
            (Self::TypeOp(..), Self::Const(..)) => Ordering::Less,
            (Self::Const(..), Self::TypeOp(..)) => Ordering::Greater,
        }
    }
}

impl PartialOrd for Rewrite {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Rewrite {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (kind, from, to) = match self {
            Self::TypeOp(from, to) => ("type", from, to),
            Self::Const(from, to) => ("const", from, to),
        };
        write!(f, "{kind} {} as {}", from.quoted(), to.quoted())
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Interpretation {
    type_ops: BTreeMap<Name, Name>,
    consts: BTreeMap<Name, Name>,
}

impl Interpretation {
    pub fn natural() -> Self {
        Self::default()
    }

    pub fn from_rewrites(
        rewrites: impl IntoIterator<Item = Rewrite>,
    ) -> Result<Self, DuplicateRewrite> {
        let mut interpretation = Self::default();
        for rewrite in rewrites {
            let (kind, index, from, to) = match rewrite {
                Rewrite::TypeOp(from, to) => ("type", &mut interpretation.type_ops, from, to),
                Rewrite::Const(from, to) => ("const", &mut interpretation.consts, from, to),
            };
            match index.entry(from) {
                Entry::Vacant(entry) => {
                    entry.insert(to);
                }
                Entry::Occupied(entry) => {
                    return Err(DuplicateRewrite {
                        kind,
                        name: entry.key().clone(),
                    })
                }
            }
        }
        interpretation.type_ops.retain(|from, to| from != to);
        interpretation.consts.retain(|from, to| from != to);
        Ok(interpretation)
    }

    pub fn rewrites(&self) -> Vec<Rewrite> {
        let mut rewrites: Vec<_> = self
            .type_ops
            .iter()
            .map(|(from, to)| Rewrite::TypeOp(from.clone(), to.clone()))
            .chain(
                self.consts
                    .iter()
                    .map(|(from, to)| Rewrite::Const(from.clone(), to.clone())),
            )
            .collect();
        rewrites.sort();
        rewrites
    }

    pub fn interpret_type_op<'a>(&'a self, name: &'a Name) -> &'a Name {
        self.type_ops.get(name).unwrap_or(name)
    }

    pub fn interpret_const<'a>(&'a self, name: &'a Name) -> &'a Name {
        self.consts.get(name).unwrap_or(name)
    }

    /// Apply self first, then next. A single interpretation performs one lookup.
    pub fn compose(&self, next: &Self) -> Self {
        Self {
            type_ops: compose_names(&self.type_ops, &next.type_ops),
            consts: compose_names(&self.consts, &next.consts),
        }
    }

    /// Keep mappings for the symbols visible in the supplied theorem environment.
    pub fn restrict(&self, symbols: &ObjectThms) -> Self {
        let mut restricted = self.clone();
        restricted
            .type_ops
            .retain(|name, _| symbols.peek_type_op(name).is_some());
        restricted
            .consts
            .retain(|name, _| symbols.peek_const(name).is_some());
        restricted
    }

    pub fn restrict_equal(&self, other: &Self, symbols: &ObjectThms) -> bool {
        self.restrict(symbols) == other.restrict(symbols)
    }

    pub fn read_file(path: impl AsRef<Path>) -> Result<Self, InterpretationFileError> {
        let path = path.as_ref();
        let read = || -> Result<Self, InterpretationFileCause> {
            let text = fs::read_to_string(path).map_err(InterpretationFileCause::Io)?;
            text.parse().map_err(InterpretationFileCause::Parse)
        };
        read().map_err(|cause| InterpretationFileError {
            path: path.to_owned(),
            cause,
        })
    }

    pub fn write_file(&self, path: impl AsRef<Path>) -> io::Result<()> {
        let mut text = self.to_string();
        if !text.is_empty() {
            text.push('\n');
        }
        fs::write(path, text)
    }
}

fn compose_names(
    first: &BTreeMap<Name, Name>,
    next: &BTreeMap<Name, Name>,
) -> BTreeMap<Name, Name> {
    let mut composed = next.clone();
    for (from, intermediate) in first {
        let to = next.get(intermediate).unwrap_or(intermediate);
        if from == to {
            composed.remove(from);
        } else {
            composed.insert(from.clone(), to.clone());
        }
    }
    composed
}

impl Ord for Interpretation {
    fn cmp(&self, other: &Self) -> Ordering {
        fn compare_map(left: &BTreeMap<Name, Name>, right: &BTreeMap<Name, Name>) -> Ordering {
            left.len()
                .cmp(&right.len())
                .then_with(|| left.iter().cmp(right.iter()))
        }
        compare_map(&self.type_ops, &other.type_ops)
            .then_with(|| compare_map(&self.consts, &other.consts))
    }
}

impl PartialOrd for Interpretation {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Interpretation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, rewrite) in self.rewrites().into_iter().enumerate() {
            if index > 0 {
                f.write_str("\n")?;
            }
            write!(f, "{rewrite}")?;
        }
        Ok(())
    }
}

impl FromStr for Interpretation {
    type Err = InterpretationParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::from_rewrites(parse_rewrites(text)?).map_err(InterpretationParseError::Duplicate)
    }
}

pub(crate) fn parse_rewrites(text: &str) -> Result<Vec<Rewrite>, InterpretationParseError> {
    let text = text
        .lines()
        .map(|line| {
            if trim(line).starts_with('#') {
                ""
            } else {
                line
            }
        })
        .collect::<Vec<_>>()
        .join("\n");

    let mut rest = trim(&text);
    let mut rewrites = Vec::new();
    while !rest.is_empty() {
        let (rewrite, remaining) = parse_rewrite(rest).ok_or_else(|| {
            let offset = text.len() - rest.len();
            InterpretationParseError::Syntax {
                line: text.as_bytes()[..offset]
                    .iter()
                    .filter(|&&byte| byte == b'\n')
                    .count()
                    + 1,
            }
        })?;
        rewrites.push(rewrite);
        rest = trim(remaining);
    }
    Ok(rewrites)
}

fn trim(text: &str) -> &str {
    text.trim_start_matches(|ch: char| ch.is_ascii_whitespace())
}

pub(crate) fn parse_rewrite(text: &str) -> Option<(Rewrite, &str)> {
    let (make, rest) = if let Some(rest) = text.strip_prefix("type") {
        (Rewrite::TypeOp as fn(Name, Name) -> Rewrite, rest)
    } else {
        (
            Rewrite::Const as fn(Name, Name) -> Rewrite,
            text.strip_prefix("const")?,
        )
    };
    let (from, rest) = Name::quoted_prefix(trim(rest)).ok()?;
    let rest = trim(rest).strip_prefix("as")?;
    let (to, rest) = Name::quoted_prefix(trim(rest)).ok()?;
    Some((make(from, to), rest))
}

#[derive(Debug, PartialEq, Eq)]
pub struct DuplicateRewrite {
    pub kind: &'static str,
    pub name: Name,
}

impl fmt::Display for DuplicateRewrite {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "duplicate {} interpretation for {}",
            self.kind,
            self.name.quoted()
        )
    }
}

impl std::error::Error for DuplicateRewrite {}

#[derive(Debug, PartialEq, Eq)]
pub enum InterpretationParseError {
    Syntax { line: usize },
    Duplicate(DuplicateRewrite),
}

impl fmt::Display for InterpretationParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax { line } => {
                write!(f, "invalid interpretation rewrite starting on line {line}")
            }
            Self::Duplicate(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for InterpretationParseError {}

#[derive(Debug)]
pub struct InterpretationFileError {
    pub path: PathBuf,
    cause: InterpretationFileCause,
}

#[derive(Debug)]
enum InterpretationFileCause {
    Io(io::Error),
    Parse(InterpretationParseError),
}

impl fmt::Display for InterpretationFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: ", self.path.display())?;
        match &self.cause {
            InterpretationFileCause::Io(error) => error.fmt(f),
            InterpretationFileCause::Parse(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for InterpretationFileError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(match &self.cause {
            InterpretationFileCause::Io(error) => error,
            InterpretationFileCause::Parse(error) => error,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing_normalizes_identities_and_round_trips_quoted_names() {
        let interpretation: Interpretation = r#"
            # Rewrites may span lines.
            const "old\.name"
                as "New.name"
            type "ty" as "ty"
        "#
        .parse()
        .unwrap();
        assert_eq!(
            interpretation.to_string(),
            r#"const "old\.name" as "New.name""#
        );
        assert_eq!(interpretation.to_string().parse(), Ok(interpretation));
        assert!(matches!(
            r#"const "a" as "a" const "a" as "b""#.parse::<Interpretation>(),
            Err(InterpretationParseError::Duplicate(_))
        ));
    }

    #[test]
    fn composition_applies_the_second_lookup_to_the_first_result() {
        let first: Interpretation = r#"
            const "a" as "b"
            const "d" as "x"
        "#
        .parse()
        .unwrap();
        let next: Interpretation = r#"
            const "b" as "a"
            const "c" as "z"
            const "d" as "q"
        "#
        .parse()
        .unwrap();

        assert_eq!(
            first.compose(&next).to_string(),
            concat!(
                "const \"b\" as \"a\"\n",
                "const \"d\" as \"x\"\n",
                "const \"c\" as \"z\"",
            )
        );
    }
}
