//! The common form of the three Frames. See gds/doc/ABSOLUTE-IDEA.md.
//! A, U and M are positions in a whole, independent of execution order.
//! The same form articulates Oculus into Frames and one Frame into Drivers.

use std::any::TypeId;

use super::{
    catalog::FrameComponent,
    folder::{FrameFolder, FrameFolderError},
    frame::{ConceptDriver, ConceptFrames, FrameError},
    history::SeedFrames,
    ImageFrames,
};
use crate::collections::dataset::{
    corpus::CorpusFrames, feature::FeatureFrames, language::LanguageFrames, link::component::Link,
    logic::LogicFrames, model::ModelFrames, node::component::Node, path::component::Path,
    plan::PlanFrames,
};

#[derive(Clone, Copy, Debug)]
pub struct Triad<T> {
    pub a: T,
    pub u: T,
    pub m: T,
}

impl<T> Triad<T> {
    pub fn members(&self) -> [&T; 3] {
        [&self.a, &self.u, &self.m]
    }
}

/// One Idea, one Concept. The three Drivers retain their own Object schemas.
#[derive(Debug)]
pub struct FrameIdea {
    pub level: &'static str,
    pub name: &'static str,
    pub concept: Triad<Driver>,
}

/// Bind the catalog and reconstruction operations to the same Rust type.
/// Only the stable Component name crosses the persistence boundary.
#[derive(Debug)]
pub struct Driver {
    pub component: &'static str,
    identity: TypeId,
    describe: fn() -> FrameComponent,
    pub(crate) read: fn(&FrameFolder, &str, usize) -> Result<ConceptFrames, FrameFolderError>,
}

impl Driver {
    /// Ask the Component for its current declaration without opening a Dataset.
    pub fn schema(&self) -> FrameComponent {
        (self.describe)()
    }

    pub(super) const fn of<D: ConceptDriver>() -> Self {
        Self {
            component: D::COMPONENT,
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

pub static OCULUS: Triad<FrameIdea> = Triad {
    a: FrameIdea {
        level: "bf",
        name: "BaseFrame",
        concept: Triad {
            a: Driver::of::<Node>(),
            u: Driver::of::<Link>(),
            m: Driver::of::<Path>(),
        },
    },
    u: FrameIdea {
        level: "mf",
        name: "MetaFrame",
        concept: Triad {
            a: Driver::of::<ModelFrames>(),
            u: Driver::of::<FeatureFrames>(),
            m: Driver::of::<PlanFrames>(),
        },
    },
    m: FrameIdea {
        level: "lf",
        name: "LogicFrame",
        concept: Triad {
            a: Driver::of::<CorpusFrames>(),
            u: Driver::of::<LanguageFrames>(),
            m: Driver::of::<LogicFrames>(),
        },
    },
};

impl FrameIdea {
    /// Recover the same whole from any one of its Drivers. History is outside the triad.
    pub fn of<D: ConceptDriver>() -> Option<&'static Self> {
        OCULUS.members().into_iter().find(|idea| {
            idea.concept
                .members()
                .iter()
                .any(|driver| driver.identity == TypeId::of::<D>())
        })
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

/// The recorded Image belongs to the stage history, outside the nine Components.
pub(super) static IMAGE: Driver = Driver::of::<ImageFrames>();

pub(super) static SEED_HISTORY: Driver = Driver::of::<SeedFrames>();

pub(super) fn check_owner<D: ConceptDriver>(level: &str) -> Result<(), FrameError> {
    let owner = if [IMAGE.identity, SEED_HISTORY.identity].contains(&TypeId::of::<D>()) {
        "history"
    } else {
        FrameIdea::of::<D>()
            .ok_or_else(|| FrameError::refused(D::COMPONENT, "unregistered Dataset driver"))?
            .level
    };
    if owner != level {
        return Err(FrameError::refused(
            D::COMPONENT,
            format!("expected level {owner}, found {level}"),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_driver_recovers_its_whole_and_its_place() {
        fn check<D: ConceptDriver>(idea: &FrameIdea, driver: &Driver) {
            assert!(std::ptr::eq(FrameIdea::of::<D>().unwrap(), idea));
            assert_eq!(driver.identity, TypeId::of::<D>());
            assert_eq!(driver.component, D::COMPONENT);
            let schema = driver.schema();
            assert_eq!(schema.frame, idea.name);
            assert_eq!(schema.name, D::COMPONENT);
            if let Some(root) = schema.spec_table {
                assert_eq!(root, format!("{}_spec", D::COMPONENT));
                assert_eq!(schema.required[0].name(), root);
            }
            let declared = schema.tables().map(|(table, optional)| {
                (table.name(), optional, table.is_open(), table.columns())
            });
            let required = D::schemas();
            let optional = D::optional_schemas();
            let expected = required.iter().map(|t| (t, false))
                .chain(optional.iter().map(|t| (t, true)))
                .map(|(t, flag)| (t.name(), flag, t.is_open(), t.columns()));
            assert!(declared.eq(expected));
        }
        let [base, meta, logic] = OCULUS.members();
        check::<Node>(base, &base.concept.a);
        check::<Link>(base, &base.concept.u);
        check::<Path>(base, &base.concept.m);
        check::<ModelFrames>(meta, &meta.concept.a);
        check::<FeatureFrames>(meta, &meta.concept.u);
        check::<PlanFrames>(meta, &meta.concept.m);
        check::<CorpusFrames>(logic, &logic.concept.a);
        check::<LanguageFrames>(logic, &logic.concept.u);
        check::<LogicFrames>(logic, &logic.concept.m);
        assert!(FrameIdea::of::<ImageFrames>().is_none());
        assert!(FrameIdea::of::<SeedFrames>().is_none());
        assert!(check_owner::<ImageFrames>("history").is_ok());
        assert!(check_owner::<ImageFrames>("mf").is_err());
        assert!(check_owner::<SeedFrames>("history").is_ok());
        assert!(check_owner::<SeedFrames>("mf").is_err());
    }
}
