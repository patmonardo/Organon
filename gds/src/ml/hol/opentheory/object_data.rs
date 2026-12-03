// Original ObjectData source copyright (c) 2004 Joe Leslie-Hurd.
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

//! Concrete stack payloads used by the OpenTheory article reader.

use std::fmt;

use super::{
    command::Command,
    name::Name,
    term::{Constant, Term, TermKind, Variable},
    theorem::Theorem,
    types::{Type, TypeKind, TypeOp},
};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ObjectData {
    Num(i64),
    Name(Name),
    TypeOp(TypeOp),
    Type(Type),
    Const(Constant),
    Var(Variable),
    Term(Term),
    Thm(Theorem),
    List(Vec<ObjectData>),
}

macro_rules! accessor {
    ($method:ident, $variant:ident, $output:ty, $expected:literal) => {
        pub fn $method(&self) -> Result<&$output, ObjectShapeError> {
            match self {
                Self::$variant(value) => Ok(value),
                _ => Err(ObjectShapeError($expected)),
            }
        }
    };
}

impl ObjectData {
    accessor!(number, Num, i64, "number");
    accessor!(name, Name, Name, "name");
    accessor!(type_operator, TypeOp, TypeOp, "type operator");
    accessor!(ty, Type, Type, "type");
    accessor!(constant, Const, Constant, "constant");
    accessor!(variable, Var, Variable, "variable");
    accessor!(term, Term, Term, "term");
    accessor!(theorem, Thm, Theorem, "theorem");
    accessor!(list, List, [ObjectData], "list");

    pub fn in_dictionary(&self) -> bool {
        match self {
            Self::Num(_) | Self::Name(_) => false,
            Self::List(values) => !values.is_empty(),
            _ => true,
        }
    }

    pub fn is_term_builder(&self) -> bool {
        match self {
            Self::Num(_) | Self::Name(_) | Self::Thm(_) => false,
            Self::List(values) => values.iter().any(Self::is_term_builder),
            _ => true,
        }
    }

    /// The default command and data arguments used to reconstruct this payload.
    pub fn command(&self) -> (Command, Vec<Self>) {
        match self {
            Self::Num(value) => (Command::Num(*value), vec![]),
            Self::Name(name) => (Command::Name(name.clone()), vec![]),
            Self::TypeOp(op) => (Command::TypeOp, vec![Self::Name(op.name().clone())]),
            Self::Type(ty) => match ty.kind() {
                TypeKind::Variable(name) => (Command::VarType, vec![Self::Name(name.clone())]),
                TypeKind::Operator(op, args) => (
                    Command::OpType,
                    vec![
                        Self::TypeOp(op.clone()),
                        Self::List(args.iter().cloned().map(Self::Type).collect()),
                    ],
                ),
            },
            Self::Const(c) => (Command::Const, vec![Self::Name(c.name().clone())]),
            Self::Var(var) => (
                Command::Var,
                vec![Self::Name(var.name.clone()), Self::Type(var.ty.clone())],
            ),
            Self::Term(term) => match term.kind() {
                TermKind::Constant(c, ty) => (
                    Command::ConstTerm,
                    vec![Self::Const(c.clone()), Self::Type(ty.clone())],
                ),
                TermKind::Variable(var) => (Command::VarTerm, vec![Self::Var(var.clone())]),
                TermKind::Application(fun, arg) => (
                    Command::AppTerm,
                    vec![Self::Term(fun.clone()), Self::Term(arg.clone())],
                ),
                TermKind::Abstraction(var, body) => (
                    Command::AbsTerm,
                    vec![Self::Var(var.clone()), Self::Term(body.clone())],
                ),
            },
            Self::Thm(theorem) => (
                Command::Axiom,
                vec![
                    Self::List(
                        theorem
                            .hypotheses()
                            .iter()
                            .cloned()
                            .map(Self::Term)
                            .collect(),
                    ),
                    Self::Term(theorem.conclusion().clone()),
                ],
            ),
            Self::List(values) => match values.split_first() {
                None => (Command::Nil, vec![]),
                Some((head, tail)) => {
                    (Command::Cons, vec![head.clone(), Self::List(tail.to_vec())])
                }
            },
        }
    }

    pub fn pair(&self) -> Result<(&Self, &Self), ObjectShapeError> {
        match self {
            Self::List(values) => match values.as_slice() {
                [left, right] => Ok((left, right)),
                _ => Err(ObjectShapeError("two-element list")),
            },
            _ => Err(ObjectShapeError("two-element list")),
        }
    }

    pub fn global_name(&self) -> Result<&Name, ObjectShapeError> {
        let name = self.name()?;
        if name.namespace().is_empty() {
            Ok(name)
        } else {
            Err(ObjectShapeError("global name"))
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObjectShapeError(pub &'static str);

impl fmt::Display for ObjectShapeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "expected an article object of kind {}", self.0)
    }
}

impl std::error::Error for ObjectShapeError {}
