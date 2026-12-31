//! A judgment occupies the middle position within a Component. Its method
//! depends on the Component's position within its Frame. For example, Plan's
//! judgment is UMU. Its method comes from M and its local question from U.

use super::{Concept, FrameError, Location};

/// What holds of a subject under a predicate?
///
/// Judge once. The standing carries its own scope and ground. Node and
/// Link expose the Boolean decision through `holds()`. A Path returns a
/// live cursor, so its bindings and any traversal errors arrive on demand.
///
/// Subject and predicate are borrowed independently. A warrant can outlive
/// the name used to find it. A Model's formation borrows both mark and Form.
pub trait Judgment<'s, 'p>: Concept {
    type Subject;
    type Predicate;
    type Standing: for<'a> Grounded<'a>;
    type Error;

    fn judge(
        subject: Self::Subject,
        predicate: Self::Predicate,
    ) -> Result<Self::Standing, Self::Error>;

    /// The same location as `Self::locations()?.judgment`.
    fn location() -> Result<Location, FrameError> {
        Ok(Self::locations()?.judgment)
    }
}

/// Inspect an answer where it was established. Both views can borrow from
/// the result. Neither repeats the judgment or advances a Path cursor.
pub trait Grounded<'a> {
    type Scope;
    type Ground;

    fn scope(&'a self) -> Self::Scope;
    fn ground(&'a self) -> Self::Ground;
}
