// Original OpenTheory source copyright (c) 2011 Joe Leslie-Hurd.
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

//! Index and reconstruct article Objects by their payload.

use std::collections::{btree_map::Entry, BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt;

use super::{
    object::ObjectId,
    object_data::ObjectData,
    object_read::{construct_object, ArticleObject},
    term::ConstantProvenance,
};

type Filter = dyn Fn(&ObjectData) -> bool + Send + Sync;

pub struct ObjectStore {
    filter: Box<Filter>,
    index: Index,
}

#[derive(Default)]
struct Index {
    data: BTreeMap<ObjectData, ArticleObject>,
    seen: BTreeSet<ObjectId>,
}

impl ObjectStore {
    pub fn new(filter: impl Fn(&ObjectData) -> bool + Send + Sync + 'static) -> Self {
        Self {
            filter: Box::new(filter),
            index: Index::default(),
        }
    }

    pub fn dictionary() -> Self {
        Self::new(ObjectData::in_dictionary)
    }

    pub fn term_builder() -> Self {
        Self::new(ObjectData::is_term_builder)
    }

    pub fn add(&mut self, object: &ArticleObject) {
        self.index.add(object, self.filter.as_ref(), None);
    }

    pub fn add_all<'a>(&mut self, objects: impl IntoIterator<Item = &'a ArticleObject>) {
        for object in objects {
            self.add(object);
        }
    }

    pub fn peek(&self, data: &ObjectData) -> Option<&ArticleObject> {
        self.index.data.get(data)
    }

    pub fn get(&self, data: &ObjectData) -> Result<&ArticleObject, StoreError> {
        self.peek(data).ok_or(StoreError::MissingObject)
    }

    pub fn objects(&self) -> impl Iterator<Item = &ArticleObject> {
        self.index.data.values()
    }

    /// Reuse a known Object or build it from its default command and arguments.
    ///
    /// A theorem without a stored proof is rebuilt with an explicit axiom dependency.
    /// Defined symbols require an existing Object carrying their definition.
    pub fn build(&mut self, data: &ObjectData) -> Result<ArticleObject, StoreError> {
        let mut additions = Index::default();
        let object = self.build_with(data, &mut additions)?;
        for (data, new) in additions.data {
            self.index.insert(data, &new);
        }
        self.index.seen.extend(additions.seen);
        Ok(object)
    }

    fn build_with(
        &self,
        data: &ObjectData,
        additions: &mut Index,
    ) -> Result<ArticleObject, StoreError> {
        if let Some(object) = self.peek(data).or_else(|| additions.data.get(data)) {
            return Ok(object.clone());
        }

        match data {
            ObjectData::TypeOp(operator) if operator.definition().is_some() => {
                return Err(StoreError::MissingDefinition(operator.name().clone()));
            }
            ObjectData::Const(constant)
                if !matches!(constant.provenance(), ConstantProvenance::Undefined) =>
            {
                return Err(StoreError::MissingDefinition(constant.name().clone()));
            }
            _ => {}
        }

        let (command, arguments) = data.command();
        let arguments = arguments
            .iter()
            .map(|arg| self.build_with(arg, additions))
            .collect::<Result<Vec<_>, _>>()?;
        let object = construct_object(&command, arguments).map_err(StoreError::Construction)?;
        if object.data() != data {
            return Err(StoreError::MismatchedData);
        }
        additions.add(&object, self.filter.as_ref(), Some(&self.index.seen));
        Ok(object)
    }
}

impl Index {
    fn add(&mut self, object: &ArticleObject, filter: &Filter, prior: Option<&BTreeSet<ObjectId>>) {
        object.fold(
            self,
            |object, index| {
                let id = object.id();
                let unseen = !prior.is_some_and(|seen| seen.contains(&id)) && index.seen.insert(id);
                (unseen, index)
            },
            |object, index| {
                if filter(object.data()) {
                    index.insert(object.data().clone(), object);
                }
                index
            },
        );
    }

    fn insert(&mut self, data: ObjectData, object: &ArticleObject) {
        match self.data.entry(data) {
            Entry::Vacant(entry) => {
                entry.insert(object.clone());
            }
            Entry::Occupied(mut entry) if object < entry.get() => {
                entry.insert(object.clone());
            }
            Entry::Occupied(_) => {}
        }
    }
}

impl fmt::Display for ObjectStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "ObjectStore {{data = {}, cache = {}}}",
            self.index.data.len(),
            self.index.seen.len()
        )
    }
}

#[derive(Debug)]
pub enum StoreError {
    MissingObject,
    MissingDefinition(super::name::Name),
    Construction(Box<dyn Error + Send + Sync>),
    MismatchedData,
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingObject => f.write_str("Object is absent from the store"),
            Self::MissingDefinition(name) => {
                write!(f, "defined symbol {name} needs a stored Object")
            }
            Self::Construction(error) => error.fmt(f),
            Self::MismatchedData => {
                f.write_str("reconstructed Object differs from the requested payload")
            }
        }
    }
}

impl Error for StoreError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Construction(error) => Some(error.as_ref()),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ml::hol::opentheory::{
        command::Command,
        name::Name,
        object::{Object, Provenance},
        term::{Constant, Term, Variable},
        theorem::Theorem,
        types::Type,
    };
    use std::sync::Arc;

    #[test]
    fn retains_the_earliest_object_and_visits_arguments_and_definitions() {
        let ty = Type::bool();
        let earlier = Object::from_data(ObjectData::Type(ty.clone()));
        let later = Object::from_data(ObjectData::Type(ty));
        let constant = ObjectData::Const(Constant::undefined(Name::global("c")));
        let definition = Object::from_data(constant.clone());
        let data = ObjectData::List(vec![earlier.data().clone()]);
        let root = Object::command_result(
            Command::Cons,
            vec![earlier.clone()],
            vec![definition.clone()],
            Arc::from([data]),
            0,
        )
        .unwrap();

        let mut store = ObjectStore::dictionary();
        store.add_all([&later, &root, &root]);
        assert_eq!(store.get(earlier.data()).unwrap().id(), earlier.id());
        assert_eq!(store.get(&constant).unwrap().id(), definition.id());
        assert_eq!(store.objects().count(), 3);
    }

    #[test]
    fn rebuild_reuses_existing_proofs_and_tags_an_unknown_proof_as_an_axiom() {
        let term = Term::variable(Variable::new(Name::global("x"), Type::bool()));
        let theorem = Theorem::refl(term).unwrap();
        let data = ObjectData::Thm(theorem.clone());
        let mut cold = ObjectStore::dictionary();
        let assumed = cold.build(&data).unwrap();
        assert_eq!(assumed.data().theorem().unwrap().axioms().len(), 1);
        assert!(matches!(
            assumed.provenance(),
            Provenance::Special {
                command: Command::Axiom,
                ..
            }
        ));

        let mut warm = ObjectStore::dictionary();
        let proved = Object::from_data(data.clone());
        warm.add(&proved);
        assert_eq!(warm.build(&data).unwrap().id(), proved.id());
        assert!(warm
            .build(&data)
            .unwrap()
            .data()
            .theorem()
            .unwrap()
            .axioms()
            .is_empty());
    }

    #[test]
    fn defined_symbols_require_their_original_object_and_failure_keeps_the_store_intact() {
        let x = Variable::new(Name::global("x"), Type::bool());
        let identity = Term::abstract_over(x.clone(), Term::variable(x));
        let (constant, _) = Theorem::define_const(Name::global("id"), identity).unwrap();
        let constant = ObjectData::Const(constant);
        let composite = ObjectData::List(vec![ObjectData::Type(Type::bool()), constant.clone()]);
        let mut store = ObjectStore::dictionary();

        assert!(matches!(
            store.build(&composite),
            Err(StoreError::MissingDefinition(_))
        ));
        assert_eq!(store.objects().count(), 0);

        let definition = Object::from_data(constant);
        store.add(&definition);
        let object = store.build(&composite).unwrap();
        assert_eq!(object.data(), &composite);
        assert_eq!(store.build(&composite).unwrap().id(), object.id());
    }
}
