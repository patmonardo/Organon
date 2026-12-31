//! Language retains Structures independently of the modules they yield.
//!
//! Modules collect analysis results and their provenance. Structure is the
//! value used by Logic's structural operations.

use std::collections::BTreeMap;

use super::{LanguageModule, Structure, StructureError};
use crate::collections::dataset::corpus::Corpus;
use crate::collections::dataset::meta_frame::MetaFrameMaterialization;

#[derive(Debug, Clone, Default)]
pub struct Language {
    pub(super) structures: BTreeMap<String, Structure>,
    pub(super) modules: Vec<LanguageModule>,
}

impl Language {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_modules(modules: Vec<LanguageModule>) -> Self {
        Self::new().with_modules(modules)
    }

    pub(crate) fn with_modules(&self, modules: Vec<LanguageModule>) -> Self {
        let mut language = Self {
            structures: self.structures.clone(),
            modules: Vec::with_capacity(modules.len()),
        };
        for module in modules {
            language.add_module(module);
        }
        language
    }

    pub fn add_structure(&mut self, structure: Structure) -> String {
        let id = structure.id();
        self.structures.entry(id.clone()).or_insert(structure);
        id
    }

    /// Keep a checked row judgment and its Corpus witnesses together.
    /// A refusal leaves Language unchanged. No module is needed.
    pub fn add_feature(
        &mut self,
        corpus: &Corpus,
        stage: &MetaFrameMaterialization,
        feature: &str,
    ) -> Result<String, StructureError> {
        let structure = Structure::from_feature(corpus, stage, feature)?;
        Ok(self.add_structure(structure))
    }

    pub fn structures(&self) -> &BTreeMap<String, Structure> {
        &self.structures
    }

    pub fn structure(&self, id: &str) -> Option<&Structure> {
        self.structures.get(id)
    }

    pub fn modules(&self) -> &[LanguageModule] {
        &self.modules
    }

    pub fn into_modules(self) -> Vec<LanguageModule> {
        self.modules
    }

    pub fn add_module(&mut self, module: LanguageModule) {
        if let Some(origin) = module.structure() {
            self.add_structure(origin.clone());
        }
        self.modules.push(module);
    }
}

impl From<Vec<LanguageModule>> for Language {
    fn from(modules: Vec<LanguageModule>) -> Self {
        Self::from_modules(modules)
    }
}
