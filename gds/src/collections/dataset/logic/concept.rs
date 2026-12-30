//! Logic declares the basis of admission and parses the formulas it receives.

use super::{Formula, Logic};
use crate::ml::nlp::sem::logic::LogicParser;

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
