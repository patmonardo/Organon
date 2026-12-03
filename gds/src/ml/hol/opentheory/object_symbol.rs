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

//! The constant and type-operator view of an Object store.

use super::{
    object_data::ObjectData, object_read::ArticleObject, object_store::ObjectStore, term::Constant,
    types::TypeOp,
};

pub struct ObjectSymbol(ObjectStore);

impl Default for ObjectSymbol {
    fn default() -> Self {
        Self(ObjectStore::new(|data| {
            matches!(data, ObjectData::Const(_) | ObjectData::TypeOp(_))
        }))
    }
}

impl ObjectSymbol {
    pub fn add(&mut self, object: &ArticleObject) {
        self.0.add(object);
    }

    pub fn peek_const(&self, constant: &Constant) -> Option<&ArticleObject> {
        self.0.peek(&ObjectData::Const(constant.clone()))
    }

    pub fn peek_type_op(&self, operator: &TypeOp) -> Option<&ArticleObject> {
        self.0.peek(&ObjectData::TypeOp(operator.clone()))
    }

    pub fn objects(&self) -> impl Iterator<Item = &ArticleObject> {
        self.0.objects()
    }
}
