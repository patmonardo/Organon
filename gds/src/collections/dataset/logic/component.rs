//! The Logic component of a LogicFrame: admitted Language modules and their relations.
//!
//! `system` owns the rules that admit modules and determine their typed edges.

use crate::collections::dataset::core::graph::Graph;
use crate::collections::dataset::language::module::LanguageModule;

/// The modules admitted in dependency order, and the typed edges among them.
#[derive(Debug, Clone)]
pub struct Logic {
    pub(super) modules: Vec<LanguageModule>,
    /// `module -> module it takes something from`.
    pub(super) dag: Graph<String>,
}
