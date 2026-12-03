// Original Command source copyright (c) 2004 Joe Leslie-Hurd.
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

//! The OpenTheory article command vocabulary and text lexer.

use std::fmt;

use super::name::Name;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Command {
    Num(i64),
    Name(Name),
    AbsTerm,
    AbsThm,
    AppTerm,
    AppThm,
    Assume,
    Axiom,
    BetaConv,
    Cons,
    Const,
    ConstTerm,
    DeductAntisym,
    Def,
    DefineConst,
    DefineConstList,
    DefineTypeOp,
    DefineTypeOpLegacy,
    EqMp,
    HdTl,
    Nil,
    OpType,
    Pop,
    Pragma,
    ProveHyp,
    Ref,
    Refl,
    Remove,
    Subst,
    Sym,
    Thm,
    Trans,
    TypeOp,
    Var,
    VarTerm,
    VarType,
    Version,
}

const KEYWORDS: &[(&str, Command)] = &[
    ("absTerm", Command::AbsTerm),
    ("absThm", Command::AbsThm),
    ("appTerm", Command::AppTerm),
    ("appThm", Command::AppThm),
    ("assume", Command::Assume),
    ("axiom", Command::Axiom),
    ("betaConv", Command::BetaConv),
    ("cons", Command::Cons),
    ("const", Command::Const),
    ("constTerm", Command::ConstTerm),
    ("deductAntisym", Command::DeductAntisym),
    ("def", Command::Def),
    ("defineConst", Command::DefineConst),
    ("defineConstList", Command::DefineConstList),
    ("defineTypeOp", Command::DefineTypeOp),
    ("eqMp", Command::EqMp),
    ("hdTl", Command::HdTl),
    ("nil", Command::Nil),
    ("opType", Command::OpType),
    ("pop", Command::Pop),
    ("pragma", Command::Pragma),
    ("proveHyp", Command::ProveHyp),
    ("ref", Command::Ref),
    ("refl", Command::Refl),
    ("remove", Command::Remove),
    ("subst", Command::Subst),
    ("sym", Command::Sym),
    ("thm", Command::Thm),
    ("trans", Command::Trans),
    ("typeOp", Command::TypeOp),
    ("var", Command::Var),
    ("varTerm", Command::VarTerm),
    ("varType", Command::VarType),
    ("version", Command::Version),
];

impl Command {
    pub fn is_inference(&self) -> bool {
        matches!(
            self,
            Self::AbsThm
                | Self::AppThm
                | Self::Assume
                | Self::Axiom
                | Self::BetaConv
                | Self::DeductAntisym
                | Self::DefineConst
                | Self::DefineConstList
                | Self::DefineTypeOp
                | Self::DefineTypeOpLegacy
                | Self::EqMp
                | Self::ProveHyp
                | Self::Refl
                | Self::Subst
                | Self::Sym
                | Self::Trans
        )
    }
}

impl fmt::Display for Command {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Num(number) => write!(f, "{number}"),
            Self::Name(name) => f.write_str(&name.quoted()),
            Self::DefineTypeOpLegacy => f.write_str("defineTypeOp"),
            command => {
                let (text, _) = KEYWORDS
                    .iter()
                    .find(|(_, known)| known == command)
                    .expect("every regular command has a spelling");
                f.write_str(text)
            }
        }
    }
}

#[derive(Debug)]
pub struct LocatedCommand {
    pub line: usize,
    pub command: Command,
}

#[derive(Debug, PartialEq, Eq)]
pub struct CommandParseError {
    pub line: usize,
    pub column: usize,
}

impl fmt::Display for CommandParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "invalid article command at line {}, column {}",
            self.line, self.column
        )
    }
}

impl std::error::Error for CommandParseError {}

/// Articles permit full-line comments and optional whitespace between commands.
pub fn parse(text: &str) -> Result<Vec<LocatedCommand>, CommandParseError> {
    let mut commands = Vec::new();
    for (index, source) in text.lines().enumerate() {
        let mut rest = source.trim_start_matches(|ch: char| ch.is_ascii_whitespace());
        if rest.starts_with('#') {
            continue;
        }
        while !rest.is_empty() {
            let (command, length) = parse_prefix(rest).ok_or(CommandParseError {
                line: index + 1,
                column: source.len() - rest.len() + 1,
            })?;
            commands.push(LocatedCommand {
                line: index + 1,
                command,
            });
            rest = rest[length..].trim_start_matches(|ch: char| ch.is_ascii_whitespace());
        }
    }
    Ok(commands)
}

fn parse_prefix(input: &str) -> Option<(Command, usize)> {
    if input.starts_with('"') {
        let (name, remaining) = Name::quoted_prefix(input).ok()?;
        return Some((Command::Name(name), input.len() - remaining.len()));
    }

    if input.starts_with('0') {
        return Some((Command::Num(0), 1));
    }
    let digits = input.strip_prefix('-').unwrap_or(input);
    if digits
        .as_bytes()
        .first()
        .is_some_and(|byte| matches!(byte, b'1'..=b'9'))
    {
        let length = digits.bytes().take_while(u8::is_ascii_digit).count()
            + usize::from(digits.len() != input.len());
        return Some((Command::Num(input[..length].parse().ok()?), length));
    }

    KEYWORDS
        .iter()
        .filter(|(word, _)| input.starts_with(word))
        .max_by_key(|(word, _)| word.len())
        .map(|(word, command)| (command.clone(), word.len()))
}
