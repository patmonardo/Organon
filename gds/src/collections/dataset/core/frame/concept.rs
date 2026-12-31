//! The first question about a Component is what it contains.
//! Its declaration can be read before any judgment is made.

use super::{ComponentCell, ConceptDriver, FrameError, Locations, Method};
use crate::collections::dataset::core::idea::OCULUS;

/// Concept as such. Each Component lends its own typed content without
/// running a Plan, collecting a table, or deciding a claim.
///
/// `feature.conceive()` reads the authored operation. `Feature::locations()`
/// locates the three questions about any Feature in the Oculus.
pub trait Concept: 'static {
    type Driver: ConceptDriver;
    type Content<'a>;

    fn conceive(&self) -> Self::Content<'_>;

    /// The Method belongs to the Component across all three operations.
    fn method() -> Result<Method, FrameError> {
        Ok(cell::<Self::Driver>()?.method)
    }

    /// Resolve the declaration only on request. Judging a graph record
    /// does not require a catalog lookup.
    fn locations() -> Result<Locations, FrameError> {
        cell::<Self::Driver>()?.locations()
    }
}

fn cell<D: ConceptDriver>() -> Result<ComponentCell<'static>, FrameError> {
    OCULUS
        .cells()
        .find(|cell| cell.driver.is::<D>())
        .ok_or_else(|| FrameError::refused(D::COMPONENT, "outside the Oculus"))
}
