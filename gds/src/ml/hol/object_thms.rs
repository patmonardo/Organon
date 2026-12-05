// Original ObjectThms source copyright (c) 2010 Joe Leslie-Hurd.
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

//! Import lookups for exported OpenTheory theorem Objects.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use super::{
    name::Name,
    object::Object,
    object_data::ObjectData,
    object_read::{ArticleObject, TheoremExport},
    object_symbol::ObjectSymbol,
    sequent::Sequent,
    term::{Constant, ConstantProvenance, TermKind},
    theorem::Theorem,
    types::{TypeKind, TypeOp},
};

/// The proofs and symbol Objects available to a later article.
#[derive(Clone, Default)]
pub struct ObjectThms {
    exports: BTreeMap<Sequent, TheoremExport>,
    constants: BTreeMap<Name, ArticleObject>,
    type_operators: BTreeMap<Name, ArticleObject>,
}

impl ObjectThms {
    /// Build the import index for the reader's savable exports.
    pub fn from_exports<'a>(
        exports: impl IntoIterator<Item = &'a TheoremExport>,
    ) -> Result<Self, MissingDefinition> {
        let mut imports = Self::default();
        let mut visible = VisibleSymbols::default();
        let mut definitions = ObjectSymbol::default();
        for export in exports {
            let sequent = export.theorem.sequent();
            imports.insert_export(sequent, export);
            visible.add(sequent);
            definitions.add(&export.hypotheses);
            definitions.add(&export.conclusion);
        }

        for constant in visible.constants {
            let object = match definitions.peek_const(constant) {
                Some(object) => object.clone(),
                None if matches!(constant.provenance(), ConstantProvenance::Undefined) => {
                    Object::from_data(ObjectData::Const(constant.clone()))
                }
                None => return Err(MissingDefinition::Constant(constant.name().clone())),
            };
            imports.constants.insert(constant.name().clone(), object);
        }
        for operator in visible.type_operators {
            let object = match definitions.peek_type_op(operator) {
                Some(object) => object.clone(),
                None if operator.definition().is_none() => {
                    Object::from_data(ObjectData::TypeOp(operator.clone()))
                }
                None => return Err(MissingDefinition::TypeOperator(operator.name().clone())),
            };
            imports
                .type_operators
                .insert(operator.name().clone(), object);
        }
        Ok(imports)
    }

    pub fn len(&self) -> usize {
        self.exports.len()
    }

    pub fn is_empty(&self) -> bool {
        self.exports.is_empty()
    }

    pub fn proofs(&self) -> impl Iterator<Item = (&Sequent, &ArticleObject)> {
        self.exports
            .iter()
            .map(|(sequent, export)| (sequent, &export.proof))
    }

    pub fn peek_thm(&self, sequent: &Sequent) -> Option<&ArticleObject> {
        self.exports.get(sequent).map(|export| &export.proof)
    }

    pub(crate) fn exports(&self) -> &BTreeMap<Sequent, TheoremExport> {
        &self.exports
    }

    pub fn peek_const(&self, name: &Name) -> Option<&ArticleObject> {
        self.constants.get(name)
    }

    pub(super) fn constant_names(&self) -> impl Iterator<Item = &Name> {
        self.constants.keys()
    }

    pub(super) fn theorem_constant_names(theorem: &Theorem) -> impl Iterator<Item = &Name> {
        let mut visible = VisibleSymbols::default();
        visible.add(theorem.sequent());
        for axiom in theorem.axioms() {
            visible.add(axiom);
        }
        visible.constants.into_iter().map(Constant::name)
    }

    pub fn peek_type_op(&self, name: &Name) -> Option<&ArticleObject> {
        self.type_operators.get(name)
    }

    pub fn peek_specific_const(&self, constant: &Constant) -> Option<&ArticleObject> {
        self.peek_const(constant.name())
            .filter(|object| object.data().constant().ok() == Some(constant))
    }

    pub fn peek_specific_type_op(&self, operator: &TypeOp) -> Option<&ArticleObject> {
        self.peek_type_op(operator.name())
            .filter(|object| object.data().type_operator().ok() == Some(operator))
    }

    /// Combine environments using the earliest Object for duplicate keys.
    pub fn union(&self, other: &Self) -> Self {
        let mut output = self.clone();
        for (sequent, export) in &other.exports {
            output.insert_export(sequent, export);
        }
        for (name, constant) in &other.constants {
            insert_earliest(&mut output.constants, name.clone(), constant);
        }
        for (name, operator) in &other.type_operators {
            insert_earliest(&mut output.type_operators, name.clone(), operator);
        }
        output
    }

    fn insert_export(&mut self, sequent: &Sequent, export: &TheoremExport) {
        use std::collections::btree_map::Entry;
        match self.exports.entry(sequent.clone()) {
            Entry::Vacant(entry) => {
                entry.insert(export.clone());
            }
            Entry::Occupied(mut entry) if export.proof < entry.get().proof => {
                entry.insert(export.clone());
            }
            Entry::Occupied(_) => {}
        }
    }
}

#[derive(Default)]
struct VisibleSymbols<'a> {
    constants: BTreeSet<&'a Constant>,
    type_operators: BTreeSet<&'a TypeOp>,
}

impl<'a> VisibleSymbols<'a> {
    fn add(&mut self, sequent: &'a Sequent) {
        let mut terms = sequent.hypotheses().iter().collect::<Vec<_>>();
        terms.push(sequent.conclusion());
        let mut types = Vec::new();
        while let Some(term) = terms.pop() {
            match term.kind() {
                TermKind::Constant(constant, ty) => {
                    self.constants.insert(constant);
                    types.push(ty);
                }
                TermKind::Variable(var) => types.push(&var.ty),
                TermKind::Application(function, argument) => terms.extend([function, argument]),
                TermKind::Abstraction(var, body) => {
                    types.push(&var.ty);
                    terms.push(body);
                }
            }
        }
        while let Some(ty) = types.pop() {
            if let TypeKind::Operator(operator, arguments) = ty.kind() {
                self.type_operators.insert(operator);
                types.extend(arguments);
            }
        }
    }
}

fn insert_earliest<K: Ord>(index: &mut BTreeMap<K, ArticleObject>, key: K, object: &ArticleObject) {
    use std::collections::btree_map::Entry;
    match index.entry(key) {
        Entry::Vacant(entry) => {
            entry.insert(object.clone());
        }
        Entry::Occupied(mut entry) if object < entry.get() => {
            entry.insert(object.clone());
        }
        Entry::Occupied(_) => {}
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum MissingDefinition {
    Constant(Name),
    TypeOperator(Name),
}

impl fmt::Display for MissingDefinition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Constant(name) => write!(f, "exported constant {name} has no defining Object"),
            Self::TypeOperator(name) => {
                write!(f, "exported type operator {name} has no defining Object")
            }
        }
    }
}

impl std::error::Error for MissingDefinition {}
