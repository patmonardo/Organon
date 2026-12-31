//! Logic declares the basis of admission and parses the formulas it receives.

use super::{Formula, Logic};
use crate::collections::dataset::core::frame::Concept;
use crate::collections::dataset::core::graph::Graph;
use crate::collections::dataset::language::LanguageModule;
use crate::ml::nlp::sem::logic::LogicParser;

impl Concept for Logic {
    type Driver = super::LogicFrames;
    type Content<'a> = LogicContent<'a>;

    fn conceive(&self) -> Self::Content<'_> {
        LogicContent {
            spec: self.spec(),
            modules: self.modules(),
            dependencies: self.dag(),
        }
    }
}

/// The basis of this Logic and the system of modules it has admitted.
#[derive(Clone, Copy)]
pub struct LogicContent<'a> {
    pub spec: &'a LogicSpec,
    pub modules: &'a [LanguageModule],
    pub dependencies: &'a Graph<String>,
}

/// The basis for module admission, fixed before any module is judged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogicSpec {
    Dependencies,
    OverCorpus { corpus_id: String },
}

impl LogicSpec {
    /// Local to a saved LogicFrame. Changing admission results leaves the declaration intact.
    pub fn id(&self) -> String {
        match self {
            Self::Dependencies => "logic:dependencies".into(),
            Self::OverCorpus { corpus_id } => format!("logic:over_corpus:{corpus_id}"),
        }
    }

    pub fn corpus_id(&self) -> Option<&str> {
        match self {
            Self::Dependencies => None,
            Self::OverCorpus { corpus_id } => Some(corpus_id),
        }
    }
}

impl Logic {
    /// Parse submitted formulas, retaining each parse result or refusal.
    pub fn parse_formulas(formulas: &mut [Formula]) -> usize {
        let parser = LogicParser::new();
        let mut parsed = 0;
        for formula in formulas {
            match parser.parse(&formula.text) {
                Ok(expr) => {
                    formula.expr = Some(expr);
                    formula.error = None;
                    parsed += 1;
                }
                Err(error) => {
                    formula.expr = None;
                    formula.error = Some(error.to_string());
                }
            }
        }
        parsed
    }
}
