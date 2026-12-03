// Original OpenTheory source copyright (c) 2004 Joe Leslie-Hurd.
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

//! HOL types and type operators from TypeTerm.sml, Type.sml, and TypeOp.sml.

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::sync::Arc;

use super::{name::Name, term::Term};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct TypeOp {
    name: Name,
    definition: Option<Arc<TypeOpDefinition>>,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct TypeOpDefinition {
    pub predicate: Term,
    pub variables: Vec<Name>,
}

impl TypeOp {
    pub fn undefined(name: Name) -> Self {
        Self {
            name,
            definition: None,
        }
    }

    pub(crate) fn defined(name: Name, predicate: Term, variables: Vec<Name>) -> Self {
        Self {
            name,
            definition: Some(Arc::new(TypeOpDefinition {
                predicate,
                variables,
            })),
        }
    }

    pub fn name(&self) -> &Name {
        &self.name
    }

    pub fn definition(&self) -> Option<&TypeOpDefinition> {
        self.definition.as_deref()
    }

    fn is_primitive(&self, name: &str) -> bool {
        self.definition.is_none()
            && self.name.namespace().is_empty()
            && self.name.component() == name
    }
}

#[derive(Clone, Debug)]
pub struct Type(Arc<TypeData>);

#[derive(Debug)]
struct TypeData {
    kind: TypeKind,
    size: usize,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TypeKind {
    Variable(Name),
    Operator(TypeOp, Vec<Type>),
}

impl Type {
    pub fn variable(name: Name) -> Self {
        Self(Arc::new(TypeData {
            kind: TypeKind::Variable(name),
            size: 1,
        }))
    }

    pub fn operator(operator: TypeOp, arguments: Vec<Self>) -> Self {
        let size = 1 + arguments.iter().map(Self::size).sum::<usize>();
        Self(Arc::new(TypeData {
            kind: TypeKind::Operator(operator, arguments),
            size,
        }))
    }

    pub fn bool() -> Self {
        Self::operator(TypeOp::undefined(Name::global("bool")), vec![])
    }

    pub fn ind() -> Self {
        Self::operator(TypeOp::undefined(Name::global("ind")), vec![])
    }

    pub fn function(domain: Self, range: Self) -> Self {
        Self::operator(TypeOp::undefined(Name::global("->")), vec![domain, range])
    }

    pub fn kind(&self) -> &TypeKind {
        &self.0.kind
    }

    pub fn size(&self) -> usize {
        self.0.size
    }

    pub fn is_bool(&self) -> bool {
        matches!(self.kind(), TypeKind::Operator(op, args) if op.is_primitive("bool") && args.is_empty())
    }

    pub fn as_function(&self) -> Option<(&Self, &Self)> {
        match self.kind() {
            TypeKind::Operator(op, arguments) if op.is_primitive("->") => {
                match arguments.as_slice() {
                    [domain, range] => Some((domain, range)),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    pub fn variables(&self) -> BTreeSet<Name> {
        let mut variables = BTreeSet::new();
        self.add_variables(&mut variables);
        variables
    }

    pub(crate) fn add_variables(&self, variables: &mut BTreeSet<Name>) {
        match self.kind() {
            TypeKind::Variable(name) => {
                variables.insert(name.clone());
            }
            TypeKind::Operator(_, arguments) => {
                for argument in arguments {
                    argument.add_variables(variables);
                }
            }
        }
    }
}

impl Ord for Type {
    fn cmp(&self, other: &Self) -> Ordering {
        if Arc::ptr_eq(&self.0, &other.0) {
            return Ordering::Equal;
        }
        self.size()
            .cmp(&other.size())
            .then_with(|| self.kind().cmp(other.kind()))
    }
}

impl PartialOrd for Type {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Type {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl Eq for Type {}
