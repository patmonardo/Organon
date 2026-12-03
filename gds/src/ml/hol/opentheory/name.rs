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

//! Core names and namespaces from Name.sml and Namespace.sml.

use std::cmp::Ordering;
use std::fmt;

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Name(Vec<String>);

impl Name {
    pub fn new(mut namespace: Vec<String>, component: impl Into<String>) -> Self {
        let component = component.into();
        if !namespace.is_empty() || !component.is_empty() {
            namespace.push(component);
        }
        Self(namespace)
    }

    pub fn global(component: impl Into<String>) -> Self {
        Self::new(Vec::new(), component)
    }

    pub fn namespace(&self) -> &[String] {
        &self.0[..self.0.len().saturating_sub(1)]
    }

    pub fn component(&self) -> &str {
        self.0.last().map_or("", String::as_str)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn quoted(&self) -> String {
        let mut output = String::from("\"");
        for (index, component) in self.0.iter().enumerate() {
            if index > 0 {
                output.push('.');
            }
            for ch in component.chars() {
                match ch {
                    '\\' | '"' | '.' => {
                        output.push('\\');
                        output.push(ch);
                    }
                    '\n' => output.push_str("\\n"),
                    '\t' => output.push_str("\\t"),
                    _ => output.push(ch),
                }
            }
        }
        output.push('"');
        output
    }

    pub fn from_quoted(input: &str) -> Result<Self, QuotedNameError> {
        let (name, rest) = Self::quoted_prefix(input)?;
        if rest.is_empty() {
            Ok(name)
        } else {
            Err(QuotedNameError)
        }
    }

    pub(crate) fn quoted_prefix(input: &str) -> Result<(Self, &str), QuotedNameError> {
        let body = input.strip_prefix('"').ok_or(QuotedNameError)?;
        let mut parts = Vec::new();
        let mut component = String::new();
        let mut chars = body.char_indices();
        while let Some((offset, ch)) = chars.next() {
            match ch {
                '.' => parts.push(std::mem::take(&mut component)),
                '\\' => component.push(match chars.next().map(|(_, ch)| ch) {
                    Some(ch @ ('\\' | '"' | '.')) => ch,
                    Some('n') => '\n',
                    Some('t') => '\t',
                    _ => return Err(QuotedNameError),
                }),
                '"' => return Ok((Self::new(parts, component), &body[offset + 1..])),
                '\n' | '\t' => return Err(QuotedNameError),
                _ => component.push(ch),
            }
        }
        Err(QuotedNameError)
    }
}

fn component_class(value: &str) -> u8 {
    match value.as_bytes().first() {
        None => 0,
        Some(byte) if byte.is_ascii_uppercase() => 3,
        Some(byte) if byte.is_ascii_alphanumeric() => 2,
        Some(_) => 1,
    }
}

impl Ord for Name {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0
            .iter()
            .map(|part| (component_class(part), part))
            .cmp(other.0.iter().map(|part| (component_class(part), part)))
    }
}

impl PartialOrd for Name {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_empty() {
            f.write_str("_")
        } else {
            f.write_str(&self.0.join("."))
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuotedNameError;

impl fmt::Display for QuotedNameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("invalid quoted OpenTheory name")
    }
}

impl std::error::Error for QuotedNameError {}
