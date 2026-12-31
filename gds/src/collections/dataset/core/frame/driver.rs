//! Resolve the Oculus declaration once for Direct Collect and graph projection.
//! A Component's three moments are available together, in any order of inquiry.

use super::super::{
    catalog::FrameComponent,
    folder::{FrameFolder, FrameFolderError},
    idea::{FrameIdea, Moment, Triad, MOMENT_NAMES, OCULUS},
};
use super::{ConceptDriver, ConceptFrames, FrameError, Method};
use std::any::TypeId;

/// Bind the catalog and reconstruction operations to the same Rust type.
/// Only the stable Component name crosses the persistence boundary.
#[derive(Debug)]
pub struct Driver {
    pub component: &'static str,
    /// History drivers live outside the Oculus triad.
    pub concept: Option<Triad<Moment>>,
    identity: TypeId,
    describe: fn() -> FrameComponent,
    pub(crate) read: fn(&FrameFolder, &str, usize) -> Result<ConceptFrames, FrameFolderError>,
}

impl Driver {
    pub(in crate::collections::dataset::core) fn is<D: ConceptDriver>(&self) -> bool {
        self.identity == TypeId::of::<D>()
    }

    /// Ask the Component for its current declaration without opening a Dataset.
    pub fn schema(&self) -> FrameComponent {
        (self.describe)()
    }

    pub(in crate::collections::dataset::core) const fn of<D: ConceptDriver>() -> Self {
        Self {
            component: D::COMPONENT,
            concept: D::MOMENTS,
            identity: TypeId::of::<D>(),
            describe: || FrameComponent {
                name: D::COMPONENT,
                spec_table: D::SPEC_TABLE,
                frame: FrameIdea::of::<D>().map_or("history", |frame| frame.name),
                required: D::schemas(),
                optional: D::optional_schemas(),
                object_index: D::object_frame_index(),
            },
            read: |folder, level, stage| {
                let frames = folder.concept_frames::<D>(level, stage)?;
                D::from_frames(&frames)?;
                Ok(frames)
            },
        }
    }
}

/// A Component in its owning Frame. The two axes intersect at this cell.
pub struct ComponentCell<'a> {
    pub frame: &'a FrameIdea,
    pub driver: &'a Driver,
    pub coordinate: String,
    pub method: Method,
    pub frame_axis: [&'static str; 3],
    pub component_axis: [&'static str; 3],
    position: [&'static str; 2],
}

/// A local question addressed by Frame, Component and moment.
pub struct ComponentMoment {
    pub name: &'static str,
    pub position: [&'static str; 3],
    pub definition: Moment,
}

impl ComponentMoment {
    pub fn coordinate(&self) -> String {
        self.position.concat()
    }
}

/// The complete declaration of one Component, including optional Object Frames.
/// Its three moments are Concept as such, Judgment and Syllogism.
/// The label `Concept` names only the first moment.
pub struct ComponentConcept {
    pub schema: FrameComponent,
    pub moments: [ComponentMoment; 3],
}

impl ComponentCell<'_> {
    /// Resolve all three moments against this Driver's own Object schemas.
    /// Use `cell.concept()?.moments[0]` to inspect just the Concept as such.
    pub fn concept(&self) -> Result<ComponentConcept, FrameError> {
        let owner = self.driver.component;
        let triad = self
            .driver
            .concept
            .as_ref()
            .ok_or_else(|| FrameError::refused(owner, "missing Component triad"))?;
        let schema = self.driver.schema();
        let [frame, component] = self.position;
        let slots = triad.positions();
        let moments = std::array::from_fn(|i| {
            let (slot, definition) = slots[i];
            ComponentMoment {
                name: MOMENT_NAMES[i],
                position: [frame, component, slot],
                definition: *definition,
            }
        });
        for moment in &moments {
            for &table in moment.definition.tables {
                if !schema.tables().any(|(s, _)| s.name() == table) {
                    return Err(FrameError::refused(
                        owner,
                        format!("{} references undeclared table {table}", moment.name),
                    ));
                }
            }
        }
        Ok(ComponentConcept { schema, moments })
    }

    /// Read just this Component, using its Frame's level and its own reconstruction checks.
    pub fn read(
        &self,
        folder: &FrameFolder,
        stage: usize,
    ) -> Result<ConceptFrames, FrameFolderError> {
        (self.driver.read)(folder, self.frame.level, stage)
    }
}

impl Triad<FrameIdea> {
    /// Each row retains the Frame and its three Components together.
    pub(super) fn rows(
        &self,
    ) -> impl Iterator<Item = (&'static str, &FrameIdea, [ComponentCell<'_>; 3])> {
        self.positions().into_iter().map(|(frame, idea)| {
            let slots = idea.concept.positions();
            let methods = [Method::Immediate, Method::Mediate, Method::MediatedImmediacy];
            let cells = std::array::from_fn(|index| {
                let (slot, driver) = slots[index];
                ComponentCell {
                    frame: idea,
                    coordinate: format!("{frame}{slot}"),
                    method: methods[index],
                    frame_axis: self.members().map(|f| f.concept.members()[index].component),
                    component_axis: idea.concept.members().map(|d| d.component),
                    driver,
                    position: [frame, slot],
                }
            });
            (frame, idea, cells)
        })
    }

    pub fn cells(&self) -> impl Iterator<Item = ComponentCell<'_>> {
        self.rows().flat_map(|(_, _, cells)| cells)
    }

    pub fn cell(&self, name: &str) -> Option<ComponentCell<'_>> {
        self.cells().find(|cell| cell.driver.component == name)
    }
}

impl FrameIdea {
    /// Recover the same whole from any one of its Drivers. History is outside the triad.
    pub fn of<D: ConceptDriver>() -> Option<&'static Self> {
        OCULUS
            .members()
            .into_iter()
            .find(|idea| idea.concept.members().iter().any(|driver| driver.is::<D>()))
    }

    /// Reconstruct the three contributions to one saved Frame. Each Driver
    /// checks its Objects. FrameFolder::verify additionally checks history.
    pub fn read(
        &self,
        folder: &FrameFolder,
        stage: usize,
    ) -> Result<Triad<ConceptFrames>, FrameFolderError> {
        folder.instance_of(stage, self.level)?;
        let [a, u, m] = self.concept.members();
        Ok(Triad {
            a: (a.read)(folder, self.level, stage)?,
            u: (u.read)(folder, self.level, stage)?,
            m: (m.read)(folder, self.level, stage)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn all_cells_are_addressable_independently_of_traversal_order() {
        let mut found = BTreeSet::new();
        for cell in OCULUS.cells() {
            let concept = cell.concept().unwrap();
            assert_eq!(concept.schema.frame, cell.frame.name);
            assert_eq!(concept.schema.name, cell.driver.component);
            for moment in concept.moments.iter().rev() {
                assert!(moment.coordinate().starts_with(&cell.coordinate));
                assert!(found.insert(moment.coordinate()));
            }
        }
        assert_eq!(found.len(), 27);
        let feature = OCULUS.cell("feature").unwrap();
        assert_eq!(feature.concept().unwrap().moments[1].coordinate(), "UUU");
        assert!(OCULUS.cell("history").is_none());
    }
}
