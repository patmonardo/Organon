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

//! HOL variables, constants, and terms from TypeTerm.sml and Term.sml.

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::fmt;
use std::sync::Arc;

use super::{
    name::Name,
    types::{Type, TypeOp},
};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Variable {
    pub name: Name,
    pub ty: Type,
}

impl Variable {
    pub fn new(name: Name, ty: Type) -> Self {
        Self { name, ty }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Constant {
    name: Name,
    provenance: ConstantProvenance,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ConstantProvenance {
    Undefined,
    Definition(Term),
    Abstraction(TypeOp),
    Representation(TypeOp),
}

impl Constant {
    pub fn undefined(name: Name) -> Self {
        Self {
            name,
            provenance: ConstantProvenance::Undefined,
        }
    }

    pub(crate) fn with_provenance(name: Name, provenance: ConstantProvenance) -> Self {
        Self { name, provenance }
    }

    pub fn name(&self) -> &Name {
        &self.name
    }

    pub fn provenance(&self) -> &ConstantProvenance {
        &self.provenance
    }

    fn is_equality(&self) -> bool {
        self.name.namespace().is_empty()
            && self.name.component() == "="
            && self.provenance == ConstantProvenance::Undefined
    }
}

#[derive(Clone, Debug)]
pub struct Term(Arc<TermData>);

#[derive(Debug)]
struct TermData {
    kind: TermKind,
    ty: Type,
    size: usize,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TermKind {
    Constant(Constant, Type),
    Variable(Variable),
    Application(Term, Term),
    Abstraction(Variable, Term),
}

impl Term {
    fn new(kind: TermKind, ty: Type, size: usize) -> Self {
        Self(Arc::new(TermData { kind, ty, size }))
    }

    pub fn constant(constant: Constant, ty: Type) -> Self {
        Self::new(TermKind::Constant(constant, ty.clone()), ty, 1)
    }

    pub fn variable(variable: Variable) -> Self {
        let ty = variable.ty.clone();
        Self::new(TermKind::Variable(variable), ty, 1)
    }

    pub fn apply(function: Self, argument: Self) -> Result<Self, TermError> {
        let (domain, range) = function
            .ty()
            .as_function()
            .ok_or(TermError::ExpectedFunction)?;
        if domain != argument.ty() {
            return Err(TermError::IncompatibleArgument);
        }
        let ty = range.clone();
        let size = 1 + function.size() + argument.size();
        Ok(Self::new(
            TermKind::Application(function, argument),
            ty,
            size,
        ))
    }

    /// Apply the arguments in order, checking the type at each application.
    pub fn apply_many(
        function: Self,
        arguments: impl IntoIterator<Item = Self>,
    ) -> Result<Self, TermError> {
        arguments.into_iter().try_fold(function, Self::apply)
    }

    /// Return the head and the arguments in application order.
    pub fn strip_applications(&self) -> (&Self, Vec<&Self>) {
        let mut head = self;
        let mut arguments = Vec::new();
        while let TermKind::Application(function, argument) = head.kind() {
            arguments.push(argument);
            head = function;
        }
        arguments.reverse();
        (head, arguments)
    }

    pub fn abstract_over(variable: Variable, body: Self) -> Self {
        let ty = Type::function(variable.ty.clone(), body.ty().clone());
        let size = 1 + body.size();
        Self::new(TermKind::Abstraction(variable, body), ty, size)
    }

    /// Abstract over the variables, with the first variable outermost.
    pub fn abstract_many(variables: impl DoubleEndedIterator<Item = Variable>, body: Self) -> Self {
        variables
            .rev()
            .fold(body, |body, variable| Self::abstract_over(variable, body))
    }

    /// Return the outermost binders first, followed by the remaining body.
    pub fn strip_abstractions(&self) -> (Vec<&Variable>, &Self) {
        let mut body = self;
        let mut variables = Vec::new();
        while let TermKind::Abstraction(variable, inner_body) = body.kind() {
            variables.push(variable);
            body = inner_body;
        }
        (variables, body)
    }

    pub fn equality(left: Self, right: Self) -> Result<Self, TermError> {
        let ty = left.ty().clone();
        let equality = Self::constant(
            Constant::undefined(Name::global("=")),
            Type::function(ty.clone(), Type::function(ty, Type::bool())),
        );
        Self::apply_many(equality, [left, right])
    }

    /// Decompose a curried application `(operator left) right`.
    pub fn as_binary_application(&self) -> Option<(&Self, &Self, &Self)> {
        let TermKind::Application(applied, right) = self.kind() else {
            return None;
        };
        let TermKind::Application(operator, left) = applied.kind() else {
            return None;
        };
        Some((operator, left, right))
    }

    pub fn as_equality(&self) -> Option<(&Self, &Self)> {
        let (operator, left, right) = self.as_binary_application()?;
        let TermKind::Constant(constant, ty) = operator.kind() else {
            return None;
        };
        let (domain, range) = ty.as_function()?;
        let (other_domain, result) = range.as_function()?;
        (constant.is_equality() && domain == other_domain && result.is_bool())
            .then_some((left, right))
    }

    pub fn kind(&self) -> &TermKind {
        &self.0.kind
    }

    pub fn ty(&self) -> &Type {
        &self.0.ty
    }

    pub fn size(&self) -> usize {
        self.0.size
    }

    pub fn is_bool(&self) -> bool {
        self.ty().is_bool()
    }

    pub fn alpha_cmp(&self, other: &Self) -> Ordering {
        self.alpha_cmp_with(other, &mut Vec::new())
    }

    pub fn alpha_eq(&self, other: &Self) -> bool {
        self.alpha_cmp(other).is_eq()
    }

    fn alpha_cmp_with<'a>(
        &'a self,
        other: &'a Self,
        binders: &mut Vec<(&'a Variable, &'a Variable)>,
    ) -> Ordering {
        self.size()
            .cmp(&other.size())
            .then_with(|| match (self.kind(), other.kind()) {
                (TermKind::Variable(left), TermKind::Variable(right)) => {
                    let left_depth = binders.iter().rposition(|(var, _)| *var == left);
                    let right_depth = binders.iter().rposition(|(_, var)| *var == right);
                    match (left_depth, right_depth) {
                        (None, None) => left.cmp(right),
                        (Some(left), Some(right)) => left.cmp(&right),
                        (Some(_), None) => Ordering::Less,
                        (None, Some(_)) => Ordering::Greater,
                    }
                }
                (TermKind::Application(lf, la), TermKind::Application(rf, ra)) => lf
                    .alpha_cmp_with(rf, binders)
                    .then_with(|| la.alpha_cmp_with(ra, binders)),
                (TermKind::Abstraction(lv, lb), TermKind::Abstraction(rv, rb)) => {
                    lv.ty.cmp(&rv.ty).then_with(|| {
                        binders.push((lv, rv));
                        let order = lb.alpha_cmp_with(rb, binders);
                        binders.pop();
                        order
                    })
                }
                _ => self.kind().cmp(other.kind()),
            })
    }

    pub fn free_variables(&self) -> BTreeSet<Variable> {
        fn visit<'a>(term: &'a Term, bound: &mut Vec<&'a Variable>, free: &mut BTreeSet<Variable>) {
            match term.kind() {
                TermKind::Constant(_, _) => {}
                TermKind::Variable(variable) => {
                    if !bound.contains(&variable) {
                        free.insert(variable.clone());
                    }
                }
                TermKind::Application(function, argument) => {
                    visit(function, bound, free);
                    visit(argument, bound, free);
                }
                TermKind::Abstraction(variable, body) => {
                    bound.push(variable);
                    visit(body, bound, free);
                    bound.pop();
                }
            }
        }
        let mut free = BTreeSet::new();
        visit(self, &mut Vec::new(), &mut free);
        free
    }

    pub fn type_variables(&self) -> BTreeSet<Name> {
        let mut variables = BTreeSet::new();
        let mut pending = vec![self];
        while let Some(term) = pending.pop() {
            match term.kind() {
                TermKind::Constant(_, ty) => ty.add_variables(&mut variables),
                TermKind::Variable(variable) => variable.ty.add_variables(&mut variables),
                TermKind::Application(function, argument) => pending.extend([function, argument]),
                TermKind::Abstraction(variable, body) => {
                    variable.ty.add_variables(&mut variables);
                    pending.push(body);
                }
            }
        }
        variables
    }
}

impl Ord for Term {
    fn cmp(&self, other: &Self) -> Ordering {
        if Arc::ptr_eq(&self.0, &other.0) {
            return Ordering::Equal;
        }
        self.size()
            .cmp(&other.size())
            .then_with(|| self.kind().cmp(other.kind()))
    }
}

impl PartialOrd for Term {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Term {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl Eq for Term {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TermError {
    ExpectedFunction,
    IncompatibleArgument,
}

impl fmt::Display for TermError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::ExpectedFunction => "expected a term with function type",
            Self::IncompatibleArgument => "term argument has incompatible type",
        })
    }
}

impl std::error::Error for TermError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applications_round_trip_in_argument_order() {
        let function = Term::variable(Variable::new(
            Name::global("f"),
            Type::function(Type::bool(), Type::function(Type::ind(), Type::bool())),
        ));
        let p = Term::variable(Variable::new(Name::global("p"), Type::bool()));
        let x = Term::variable(Variable::new(Name::global("x"), Type::ind()));
        let term = Term::apply_many(function.clone(), [p.clone(), x.clone()]).unwrap();
        let (head, arguments) = term.strip_applications();

        assert_eq!(head, &function);
        assert_eq!(arguments, vec![&p, &x]);
        assert_eq!(
            Term::apply_many(head.clone(), arguments.into_iter().cloned()).unwrap(),
            term
        );
        assert_eq!(Term::apply_many(function.clone(), []).unwrap(), function);
        assert_eq!(
            Term::apply_many(function, [p.clone(), p]),
            Err(TermError::IncompatibleArgument)
        );
    }

    #[test]
    fn abstractions_round_trip_from_outermost_to_innermost() {
        let p = Variable::new(Name::global("p"), Type::bool());
        let x = Variable::new(Name::global("x"), Type::ind());
        let body = Term::variable(p.clone());
        let term = Term::abstract_many([p.clone(), x.clone()].into_iter(), body.clone());
        let (binders, inner) = term.strip_abstractions();

        assert_eq!(binders, vec![&p, &x]);
        assert_eq!(inner, &body);
        assert_eq!(
            term.ty(),
            &Type::function(Type::bool(), Type::function(Type::ind(), Type::bool()))
        );
        assert!(term.free_variables().is_empty());
        assert_eq!(
            Term::abstract_many(binders.into_iter().cloned(), inner.clone()),
            term
        );
        assert_eq!(Term::abstract_many(std::iter::empty(), body.clone()), body);
    }
}
