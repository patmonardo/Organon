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

//! The OpenTheory article machine's integer-keyed Object dictionary.

use std::collections::BTreeMap;
use std::fmt;

use super::object::Object;

pub type Key = i64;

pub struct ObjectDict<D, C> {
    entries: BTreeMap<Key, Object<D, C>>,
}

impl<D, C> ObjectDict<D, C> {
    pub const fn new() -> Self {
        Self {
            entries: BTreeMap::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn define(&mut self, key: Key, object: Object<D, C>) {
        self.entries.insert(key, object);
    }

    pub fn refer(&self, key: Key) -> Result<&Object<D, C>, MissingKey> {
        self.entries.get(&key).ok_or(MissingKey { key })
    }

    pub fn remove(&mut self, key: Key) -> Result<Object<D, C>, MissingKey> {
        self.entries.remove(&key).ok_or(MissingKey { key })
    }
}

impl<D, C> Default for ObjectDict<D, C> {
    fn default() -> Self {
        Self::new()
    }
}

impl<D, C> fmt::Display for ObjectDict<D, C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}]", self.len())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MissingKey {
    pub key: Key,
}

impl fmt::Display for MissingKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "no object dictionary entry for key {}", self.key)
    }
}

impl std::error::Error for MissingKey {}
