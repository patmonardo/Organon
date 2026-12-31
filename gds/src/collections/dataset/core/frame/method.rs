//! The Component's column determines its Method. The final coordinate
//! names the operation within the Component. Feature therefore has one
//! Mediate Method at UUA, UUU and UUM.

use super::{ComponentCell, ComponentMoment, FrameError};

/// Logical roles within any Frame, independent of execution order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// Node, Model, Corpus
    Immediate,
    /// Link, Feature, Language
    Mediate,
    /// Path, Plan, Logic
    MediatedImmediacy,
}

/// A local question together with its Component's Method.
pub struct Location {
    pub method: Method,
    pub moment: ComponentMoment,
}

/// Three questions at one Component. The declarations and tables are
/// the same ones that Direct Collect and the Concept graph consult.
pub struct Locations {
    pub concept: Location,
    pub judgment: Location,
    pub syllogism: Location,
}

impl ComponentCell<'_> {
    pub fn locations(&self) -> Result<Locations, FrameError> {
        // Within each Component we read these moments as Thesis, Antithesis
        // and Synthesis. The public names say what the caller can inspect.
        // All three inherit the same Method from the enclosing cell.
        let [concept, judgment, syllogism] = self.concept()?.moments;
        let locate = |moment| Location {
            method: self.method,
            moment,
        };
        Ok(Locations {
            concept: locate(concept),
            judgment: locate(judgment),
            syllogism: locate(syllogism),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Method::{self, *};
    use crate::collections::dataset::{
        core::frame::Syllogism, corpus::Corpus, feature::Feature, language::Language,
        link::component::Link, logic::Logic, model::Model, node::component::Node,
        path::component::Path, plan::Plan,
    };

    fn check<C: Syllogism<'static, 'static>>(cell: &str, method: Method) {
        let positions = C::locations().unwrap();
        assert_eq!(C::method().unwrap(), method);
        assert_eq!(
            C::location().unwrap().moment.coordinate(),
            format!("{cell}U")
        );
        for (location, axis, name) in [
            (positions.concept, "A", "Concept"),
            (positions.judgment, "U", "Judgment"),
            (positions.syllogism, "M", "Syllogism"),
        ] {
            assert_eq!(location.moment.coordinate(), format!("{cell}{axis}"));
            assert_eq!(location.moment.name, name);
            assert_eq!(location.method, method, "{cell}{axis}");
        }
    }

    #[test]
    fn one_method_per_component_across_the_three_local_questions() {
        check::<Node>("AA", Immediate);
        check::<Link>("AU", Mediate);
        check::<Path>("AM", MediatedImmediacy);
        check::<Model>("UA", Immediate);
        check::<Feature>("UU", Mediate);
        check::<Plan>("UM", MediatedImmediacy);
        check::<Corpus>("MA", Immediate);
        check::<Language>("MU", Mediate);
        check::<Logic>("MM", MediatedImmediacy);
    }
}
