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

//! The OpenTheory article machine's operand stack.

use std::fmt;

use super::object::Object;

pub struct ObjectStack<D, C> {
    objects: Vec<Object<D, C>>,
}

impl<D, C> ObjectStack<D, C> {
    pub const fn new() -> Self {
        Self {
            objects: Vec::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.objects.len()
    }

    pub fn is_empty(&self) -> bool {
        self.objects.is_empty()
    }

    /// Iterate from the top of the stack, as ObjectStack.objects does.
    pub fn objects(&self) -> impl Iterator<Item = &Object<D, C>> {
        self.objects.iter().rev()
    }

    pub fn peek(&self) -> Result<&Object<D, C>, StackUnderflow> {
        self.objects.last().ok_or(StackUnderflow {
            needed: 1,
            available: 0,
        })
    }

    pub fn push(&mut self, object: Object<D, C>) {
        self.objects.push(object);
    }

    pub fn push_many<const N: usize>(&mut self, objects: [Object<D, C>; N]) {
        self.objects.extend(objects);
    }

    pub fn pop(&mut self) -> Result<Object<D, C>, StackUnderflow> {
        self.objects.pop().ok_or(StackUnderflow {
            needed: 1,
            available: 0,
        })
    }

    /// Pop operands in their push order. Underflow preserves the stack.
    pub fn pop_many<const N: usize>(&mut self) -> Result<[Object<D, C>; N], StackUnderflow> {
        let available = self.len();
        if available < N {
            return Err(StackUnderflow {
                needed: N,
                available,
            });
        }

        let mut objects =
            std::array::from_fn(|_| self.objects.pop().expect("operand count checked"));
        objects.reverse();
        Ok(objects)
    }
}

impl<D, C> Default for ObjectStack<D, C> {
    fn default() -> Self {
        Self::new()
    }
}

impl<D: fmt::Display, C> fmt::Display for ObjectStack<D, C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[")?;
        for (index, object) in self.objects().enumerate() {
            if index > 0 {
                f.write_str(", ")?;
            }
            write!(f, "{object}")?;
        }
        f.write_str("]")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StackUnderflow {
    pub needed: usize,
    pub available: usize,
}

impl fmt::Display for StackUnderflow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "operand stack needs {} values and contains {}",
            self.needed, self.available
        )
    }
}

impl std::error::Error for StackUnderflow {}
