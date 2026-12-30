//! The common form of the three Frames. See gds/doc/ABSOLUTE-IDEA.md.
//! A, U and M are positions in a whole, independent of execution order.
//! The same form articulates Oculus into Frames, a Frame into Components,
//! and a Component into Concept as such, Judgment and Syllogism.

use super::{
    frame::{ConceptDriver, FrameError},
    history::SeedFrames,
    ImageFrames,
};
// Keep the original declaration paths available to callers.
pub use super::frame::{ComponentCell, Driver};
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

    /// Positions within this whole. They impose no order of evaluation.
    pub fn positions(&self) -> [(&'static str, &T); 3] {
        [("A", &self.a), ("U", &self.u), ("M", &self.m)]
    }
}

/// The third position belongs to the Component in every cell.
pub const MOMENT_NAMES: [&str; 3] = ["Concept", "Judgment", "Syllogism"];

/// A question within a Component and the local Object Frames to consult.
/// Several questions may need the same table. Optional tables can be absent.
#[derive(Debug, Clone, Copy)]
pub struct Moment {
    pub question: &'static str,
    pub tables: &'static [&'static str],
}

impl Moment {
    pub const fn new(question: &'static str, tables: &'static [&'static str]) -> Self {
        Self { question, tables }
    }
}

/// One Idea, one Concept. The three Drivers retain their own Object schemas.
#[derive(Debug)]
pub struct FrameIdea {
    pub level: &'static str,
    pub name: &'static str,
    pub concept: Triad<Driver>,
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

/// The recorded Image belongs to the stage history, outside the nine Components.
pub(super) static IMAGE: Driver = Driver::of::<ImageFrames>();

pub(super) static SEED_HISTORY: Driver = Driver::of::<SeedFrames>();

pub(super) fn check_owner<D: ConceptDriver>(level: &str) -> Result<(), FrameError> {
    let owner = if IMAGE.is::<D>() || SEED_HISTORY.is::<D>() {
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
            assert!(driver.is::<D>());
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
