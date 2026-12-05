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

//! Simultaneous type substitutions and pattern matching from TypeSubst.sml.

use std::collections::{btree_map::Entry, BTreeMap};
use std::fmt;

use super::{
    name::Name,
    types::{Type, TypeKind},
};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TypeSubst {
    replacements: BTreeMap<Name, Type>,
}

impl TypeSubst {
    pub fn new(replacements: impl IntoIterator<Item = (Name, Type)>) -> Self {
        let mut replacements: BTreeMap<_, _> = replacements.into_iter().collect();
        replacements
            .retain(|name, ty| !matches!(ty.kind(), TypeKind::Variable(var) if var == name));
        Self { replacements }
    }

    pub fn replacements(&self) -> &BTreeMap<Name, Type> {
        &self.replacements
    }

    pub fn is_empty(&self) -> bool {
        self.replacements.is_empty()
    }

    /// Apply substitutions simultaneously. Replacement types are used as supplied.
    pub fn apply(&self, ty: &Type) -> Option<Type> {
        if self.is_empty() {
            return None;
        }
        match ty.kind() {
            TypeKind::Variable(name) => self.replacements.get(name).cloned(),
            TypeKind::Operator(operator, arguments) => {
                let mut changed = false;
                let arguments = arguments
                    .iter()
                    .map(|argument| {
                        self.apply(argument).map_or_else(
                            || argument.clone(),
                            |updated| {
                                changed = true;
                                updated
                            },
                        )
                    })
                    .collect();
                changed.then(|| Type::operator(operator.clone(), arguments))
            }
        }
    }

    /// Compose in execution order, applying self first and next second.
    pub fn compose(&self, next: &Self) -> Self {
        let mut replacements = next.replacements.clone();
        for (name, ty) in &self.replacements {
            let ty = next.apply(ty).unwrap_or_else(|| ty.clone());
            replacements.insert(name.clone(), ty);
        }
        Self::new(replacements)
    }

    pub fn match_type(pattern: &Type, target: &Type) -> Result<Self, TypeMatchError> {
        Self::match_types([(pattern, target)])
    }

    /// Match several pairs using one consistent assignment of pattern variables.
    pub fn match_types<'a>(
        pairs: impl IntoIterator<Item = (&'a Type, &'a Type)>,
    ) -> Result<Self, TypeMatchError> {
        let mut replacements: BTreeMap<Name, Type> = BTreeMap::new();
        let mut pending: Vec<_> = pairs.into_iter().collect();
        pending.reverse();
        while let Some((pattern, target)) = pending.pop() {
            match pattern.kind() {
                TypeKind::Variable(name) => match replacements.entry(name.clone()) {
                    Entry::Vacant(entry) => {
                        entry.insert(target.clone());
                    }
                    Entry::Occupied(entry) if entry.get() != target => {
                        return Err(TypeMatchError::InconsistentVariable(name.clone()));
                    }
                    Entry::Occupied(_) => {}
                },
                TypeKind::Operator(operator, arguments) => {
                    let TypeKind::Operator(target_operator, target_arguments) = target.kind()
                    else {
                        return Err(TypeMatchError::ExpectedOperator);
                    };
                    if operator != target_operator {
                        return Err(TypeMatchError::DifferentOperators);
                    }
                    if arguments.len() != target_arguments.len() {
                        return Err(TypeMatchError::DifferentArities);
                    }
                    pending.extend(arguments.iter().zip(target_arguments).rev());
                }
            }
        }
        Ok(Self::new(replacements))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypeMatchError {
    InconsistentVariable(Name),
    ExpectedOperator,
    DifferentOperators,
    DifferentArities,
}

impl fmt::Display for TypeMatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InconsistentVariable(name) => {
                write!(f, "inconsistent type assignments for {name}")
            }
            Self::ExpectedOperator => f.write_str("expected a type operator application"),
            Self::DifferentOperators => f.write_str("type operators differ"),
            Self::DifferentArities => f.write_str("type operator argument counts differ"),
        }
    }
}

impl std::error::Error for TypeMatchError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simultaneous_substitutions_compose_in_execution_order() {
        let a = Name::global("A");
        let b = Name::global("B");
        let aty = Type::variable(a.clone());
        let bty = Type::variable(b.clone());
        let boolean = Type::bool();

        let one_step = TypeSubst::new([(a.clone(), bty.clone()), (b.clone(), boolean.clone())]);
        assert_eq!(one_step.apply(&aty), Some(bty.clone()));

        let first = TypeSubst::new([(a, bty)]);
        let second = TypeSubst::new([(b, boolean.clone())]);
        assert_eq!(first.compose(&second).apply(&aty), Some(boolean));
    }

    #[test]
    fn matching_requires_consistent_repeated_variables() {
        let a = Name::global("A");
        let variable = Type::variable(a.clone());
        let pattern = Type::function(variable.clone(), variable);
        let matching = Type::function(Type::bool(), Type::bool());
        let conflict = Type::function(Type::bool(), Type::ind());

        assert_eq!(
            TypeSubst::match_type(&pattern, &matching)
                .unwrap()
                .replacements()
                .get(&a),
            Some(&Type::bool()),
        );
        assert_eq!(
            TypeSubst::match_type(&pattern, &conflict),
            Err(TypeMatchError::InconsistentVariable(a)),
        );
    }
}
