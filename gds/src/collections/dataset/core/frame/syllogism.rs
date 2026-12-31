//! Syllogism is the third moment of a Component. As synthesis it retains
//! the judgment and the mediation through which its conclusion follows.
//! The Component's Method is the same throughout all three moments.

use super::Judgment;

/// What follows from this judgment, and through what mediation?
///
/// The premise is exactly the standing returned by [Judgment::judge].
/// The Component determines what can mediate it and what counts as a
/// conclusion. A successful inference may still leave a value open.
pub trait Syllogism<'s, 'p>: Judgment<'s, 'p> + Sized {
    type Mediation;
    type Conclusion;
    type InferenceError;

    fn infer(
        premise: Self::Standing,
        mediation: Self::Mediation,
    ) -> Result<Synthesis<'s, 'p, Self>, Self::InferenceError>;
}

/// Inspect the conclusion together with its grounds. For a streaming
/// judgment, [Self::into_parts] also returns the remaining cursor.
pub struct Synthesis<'s, 'p, C: Syllogism<'s, 'p>> {
    premise: C::Standing,
    mediation: C::Mediation,
    conclusion: C::Conclusion,
}

impl<'s, 'p, C: Syllogism<'s, 'p>> Synthesis<'s, 'p, C> {
    pub(crate) fn new(
        premise: C::Standing,
        mediation: C::Mediation,
        conclusion: C::Conclusion,
    ) -> Self {
        Self {
            premise,
            mediation,
            conclusion,
        }
    }

    pub fn premise(&self) -> &C::Standing {
        &self.premise
    }

    pub fn mediation(&self) -> &C::Mediation {
        &self.mediation
    }

    pub fn conclusion(&self) -> &C::Conclusion {
        &self.conclusion
    }

    pub fn into_parts(self) -> (C::Standing, C::Mediation, C::Conclusion) {
        (self.premise, self.mediation, self.conclusion)
    }
}
