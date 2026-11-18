//! The Language moment of a LogicFrame, assembled from Corpus-derived modules.
//!
//! A module is one determination of Language. `Language` keeps those
//! determinations together; Logic judges which of them can be admitted.

use super::module::LanguageModule;

#[derive(Debug, Clone, Default)]
pub struct Language {
    modules: Vec<LanguageModule>,
}

impl Language {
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
