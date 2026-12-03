// Original ArticleVersion source copyright (c) 2014 Joe Leslie-Hurd.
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

//! Article version handling from ArticleVersion.sml.

use std::fmt;

use super::command::Command;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum ArticleVersion {
    #[default]
    V5,
    V6,
}

impl ArticleVersion {
    pub fn supports(self, command: &Command) -> bool {
        match command {
            Command::DefineTypeOpLegacy => self == Self::V5,
            Command::DefineConstList
            | Command::DefineTypeOp
            | Command::HdTl
            | Command::Pragma
            | Command::ProveHyp
            | Command::Sym
            | Command::Trans
            | Command::Version => self == Self::V6,
            _ => true,
        }
    }

    pub(crate) fn interpret(self, command: Command) -> Command {
        if self == Self::V5 && command == Command::DefineTypeOp {
            Command::DefineTypeOpLegacy
        } else {
            command
        }
    }
}

impl TryFrom<i64> for ArticleVersion {
    type Error = UnsupportedVersion;

    fn try_from(version: i64) -> Result<Self, Self::Error> {
        match version {
            5 => Ok(Self::V5),
            6 => Ok(Self::V6),
            _ => Err(UnsupportedVersion(version)),
        }
    }
}

impl fmt::Display for ArticleVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::V5 => "5",
            Self::V6 => "6",
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnsupportedVersion(pub i64);

impl fmt::Display for UnsupportedVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "article version {} is outside the supported range 5–6",
            self.0
        )
    }
}

impl std::error::Error for UnsupportedVersion {}
