//! The Language moment of a LogicFrame, assembled from Corpus-derived modules.
//!
//! Modules collect analysis results and their provenance. Structure is the
//! value used by Logic's structural operations.

use super::module::LanguageModule;
use super::Structure;
use crate::collections::dataset::plan::prep::PreparedFeature;

#[derive(Debug, Clone, Default)]
pub struct Language {
    modules: Vec<LanguageModule>,
}

impl Language {
    /// Read the structural content of a prepared Feature into Language.
    pub fn structure_from_feature(feature: &PreparedFeature) -> Option<Structure> {
        feature.structure.clone().map(Structure::new)
    }

    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_modules(modules: Vec<LanguageModule>) -> Self {
        Self { modules }
    }

    pub fn modules(&self) -> &[LanguageModule] {
        &self.modules
    }

    pub fn into_modules(self) -> Vec<LanguageModule> {
        self.modules
    }

    pub fn add_module(&mut self, module: LanguageModule) {
        self.modules.push(module);
    }
}

impl From<Vec<LanguageModule>> for Language {
    fn from(modules: Vec<LanguageModule>) -> Self {
        Self::from_modules(modules)
    }
}
