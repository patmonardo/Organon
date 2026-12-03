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

//! Sequent construction and alpha-equivalent hypotheses from Sequent.sml.

use std::cmp::Ordering;
use std::fmt;

use super::term::Term;

#[derive(Clone, Debug)]
pub struct Sequent {
    hypotheses: Vec<Term>,
    conclusion: Term,
}

impl Sequent {
    pub fn new(
        hypotheses: impl IntoIterator<Item = Term>,
        conclusion: Term,
    ) -> Result<Self, NonBooleanSequent> {
        let mut hypotheses: Vec<_> = hypotheses.into_iter().collect();
        if !conclusion.is_bool() || hypotheses.iter().any(|term| !term.is_bool()) {
            return Err(NonBooleanSequent);
        }
        hypotheses.sort_by(Term::alpha_cmp);
        hypotheses.dedup_by(|left, right| left.alpha_eq(right));
        Ok(Self {
            hypotheses,
            conclusion,
        })
    }

    pub fn hypotheses(&self) -> &[Term] {
        &self.hypotheses
    }

    pub fn conclusion(&self) -> &Term {
        &self.conclusion
    }
}

// This implements the ordinary conclusion-and-hypotheses ordering. The SML
// standard-axiom priority depends on the three distinguished axiom terms.
impl Ord for Sequent {
    fn cmp(&self, other: &Self) -> Ordering {
        self.conclusion
            .alpha_cmp(&other.conclusion)
            .then_with(|| self.hypotheses.len().cmp(&other.hypotheses.len()))
            .then_with(|| {
                self.hypotheses
                    .iter()
                    .zip(&other.hypotheses)
                    .map(|(left, right)| left.alpha_cmp(right))
                    .find(|order| !order.is_eq())
                    .unwrap_or(Ordering::Equal)
            })
    }
}

impl PartialOrd for Sequent {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Sequent {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl Eq for Sequent {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NonBooleanSequent;

impl fmt::Display for NonBooleanSequent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("sequent hypotheses and conclusion must be Boolean")
    }
}

impl std::error::Error for NonBooleanSequent {}
