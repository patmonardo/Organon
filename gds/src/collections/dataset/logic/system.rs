//! `Logic`: the system through which Language modules determine one another.
//!
//! The Logic is the third moment of the LogicFrame's triad `<Corpus, Language, Logic>`. Where a
//! Language module is an applied Corpus feature, the Logic is what makes the modules a *system*: each
//! module states what it requires and provides (its [`Port`]s), and the Logic admits a module only if
//! what it requires is provided, in a type it accepts, by modules that are themselves admitted.
//! It is the Feature dependency DAG over modules, with the same moves:
//!
//! - **Typed edges.** A requirement (`pos` at `N`, in a tagset) is met by a module that provides the
//!   attribute at that sort or below. Where two modules read the sort in different tagsets, the edge is
//!   typed by [`Compatibility`]: a provider's tagset that is a non-breaking extension of the
//!   requirement's (or the other way round) still types it; an incompatible one does not.
//! - **Refusal with a ground.** A module is refused as `ill-typed`, `unprovided`, `stale` (its base is no
//!   longer the Corpus), `duplicate`, `cyclic`, or `depends-on-refused`, and each refusal is kept as a row,
//!   not dropped.
//! - **An order.** Admitted modules come in dependency order, the earliest written first wherever the
//!   dependencies leave a choice.
//!
//! Admission is determinative: it judges the modules it is given and never invents one.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use sha2::{Digest, Sha256};

use crate::collections::dataframe::pl::{Column, DataFrame, PolarsResult};
use crate::collections::dataframe::GDSDataFrame;
use crate::collections::dataset::core::graph::{Graph, DagError};
use crate::collections::dataset::core::taxonomy::{Compatibility, Taxonomy};
use crate::collections::dataset::corpus::{Corpus, CorpusError};
use crate::collections::dataset::language::module::{FeatureJudgment, LanguageModule, Port};

/// Why a module was not admitted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModuleRefusalReason {
    /// Another module has the same id.
    Duplicate,
    /// The Corpus is no longer what the module was fitted from.
    Stale,
    /// It requires an attribute no module provides.
    Unprovided,
    /// It requires a sort that what is provided does not meet.
    IllTyped,
    /// It would close a ring of modules.
    Cyclic,
    /// Everything that could provide what it requires was refused.
    DependsOnRefused,
}

impl ModuleRefusalReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Duplicate => "duplicate",
            Self::Stale => "stale",
            Self::Unprovided => "unprovided",
            Self::IllTyped => "ill-typed",
            Self::Cyclic => "cyclic",
            Self::DependsOnRefused => "depends-on-refused",
        }
    }
}

/// One module that was not admitted, with the reason and its ground.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleRefusal {
    pub module: String,
    pub reason: ModuleRefusalReason,
    pub ground: String,
}

/// How a provided port meets a required one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PortTyping {
    WellTyped,
    IllTyped(String),
}

/// Whether `provided` meets `required`: the same attribute, at the required sort or below it.
///
/// With one tagset (or two that are equal) this is subsumption in it. With two that differ, the edge
/// is typed by [`Compatibility`]: if the provider's tagset is a non-breaking extension of the
/// requirement's, the sorts are read in the provider's (it is the finer); if the requirement's is a
/// non-breaking extension of the provider's, in the requirement's; otherwise the tagsets are
/// incompatible and the edge is ill typed. With no tagset, the sorts must be the same.
pub fn type_port(required: &Port, provided: &Port) -> PortTyping {
    let ill = |why: String| PortTyping::IllTyped(why);
    match (&required.tagset, &provided.tagset) {
        (Some(wanted), Some(offered)) => {
            let reading = if wanted == offered {
                Some(offered)
            } else if wanted
                .diff(offered)
                .is_ok_and(|diff| diff.compatibility() != Compatibility::Breaking)
            {
                Some(offered)
            } else if offered
                .diff(wanted)
                .is_ok_and(|diff| diff.compatibility() != Compatibility::Breaking)
            {
                Some(wanted)
            } else {
                None
            };
            let Some(tagset) = reading else {
                return ill("the two tagsets are incompatible".to_string());
            };
            match tagset.subsumes(&required.sort, &provided.sort) {
                Ok(true) => PortTyping::WellTyped,
                Ok(false) => ill(format!(
                    "`{}` is not at or below `{}`",
                    provided.sort, required.sort
                )),
                Err(error) => ill(error.to_string()),
            }
        }
        _ if required.sort == provided.sort => PortTyping::WellTyped,
        _ => ill(format!(
            "`{}` is not `{}` and there is no tagset to compare them in",
            provided.sort, required.sort
        )),
    }
}

/// The modules that were admitted, in dependency order, and the typed edges among them.
#[derive(Debug, Clone)]
pub struct Logic {
    modules: Vec<LanguageModule>,
    /// `module -> module it takes something from`.
    dag: Graph<String>,
}

/// What admitting a set of modules came to: the Logic they make, and each refusal.
#[derive(Debug, Clone)]
pub struct LogicAdmission {
    pub logic: Logic,
    pub refused: Vec<ModuleRefusal>,
}

impl LogicAdmission {
    /// The refusals as a DataFrame with columns `module`, `reason`, `ground`.
    pub fn refusals_frame(&self) -> PolarsResult<GDSDataFrame> {
        let column = |name: &str, values: Vec<String>| Column::new(name.into(), values);
        Ok(GDSDataFrame::new(DataFrame::new_infer_height(vec![
            column(
                "module",
                self.refused.iter().map(|r| r.module.clone()).collect(),
            ),
            column(
                "reason",
                self.refused
                    .iter()
                    .map(|r| r.reason.as_str().to_string())
                    .collect(),
            ),
            column(
                "ground",
                self.refused.iter().map(|r| r.ground.clone()).collect(),
            ),
        ])?))
    }
}

impl Logic {
    /// Carry an admitted row judgment through one taxonomic subsumption.
    /// A true conclusion requires both a true premise and a witnessed row
    /// value within the specific sort. Other rows remain undetermined.
    pub fn infer_subsort(
        &self,
        premise_id: &str,
        output_id: &str,
        output_feature: &str,
        attribute: &str,
        specific: &str,
        general: &str,
        taxonomy: &Taxonomy,
        witnesses: &BTreeMap<String, Option<String>>,
    ) -> Result<LanguageModule, String> {
        let premise = self
            .module(premise_id)
            .ok_or_else(|| format!("premise module `{premise_id}` is not admitted"))?;
        let judgment = premise
            .feature_judgment()
            .ok_or_else(|| format!("module `{premise_id}` is not a Feature judgment"))?;
        if output_id.is_empty()
            || output_id == premise_id
            || output_feature.is_empty()
            || output_feature == judgment.feature
        {
            return Err("the inferred module and Feature need distinct names".into());
        }
        if judgment.data_type != "bool" && judgment.data_type != "Boolean" {
            return Err(format!("premise `{premise_id}` is not Boolean"));
        }
        if !taxonomy
            .subsumes(general, specific)
            .map_err(|e| e.to_string())?
        {
            return Err(format!("`{specific}` is not at or below `{general}`"));
        }
        if judgment.values.keys().ne(witnesses.keys()) {
            return Err("premise and attribute witnesses cover different documents".into());
        }
        let cases = taxonomy.cases(specific);
        let mut values = BTreeMap::new();
        for (fileid, value) in &judgment.values {
            if !matches!(value.as_deref(), None | Some("true") | Some("false")) {
                return Err(format!("premise at `{fileid}` is not Boolean"));
            }
            let witnessed = witnesses.get(fileid).and_then(Option::as_deref);
            let conclusion = if value.as_deref() == Some("true")
                && witnessed.is_some_and(|sort| cases.contains(sort))
            {
                Some("true".to_string())
            } else {
                None
            };
            values.insert(fileid.clone(), conclusion);
        }
        let derived = FeatureJudgment {
            model: judgment.model.clone(),
            feature: output_feature.to_string(),
            stage_end: judgment.stage_end.clone(),
            data_type: judgment.data_type.clone(),
            values,
            inference: None,
        };
        let fingerprint = taxonomy.fingerprint().map_err(|e| e.to_string())?;
        Ok(LanguageModule::from_inferred_judgment(
            output_id,
            derived,
            premise,
            attribute,
            specific,
            general,
            &fingerprint,
        ))
    }

    /// Admit `modules`, written in this order. If a `corpus` is given, a module whose base is no longer
    /// that Corpus is refused as stale. Refusals are kept, in the order the modules were written.
    pub fn admit_all(
        modules: Vec<LanguageModule>,
        corpus: Option<&Corpus>,
    ) -> Result<LogicAdmission, CorpusError> {
        let mut refusals: BTreeMap<usize, ModuleRefusal> = BTreeMap::new();
        let refuse = |refusals: &mut BTreeMap<usize, ModuleRefusal>,
                      index: usize,
                      module: &LanguageModule,
                      reason: ModuleRefusalReason,
                      ground: String| {
            refusals.entry(index).or_insert(ModuleRefusal {
                module: module.id().to_string(),
                reason,
                ground,
            });
        };

        // Duplicates and staleness: what is wrong with a module on its own.
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        for (index, module) in modules.iter().enumerate() {
            if !seen.insert(module.id()) {
                refuse(
                    &mut refusals,
                    index,
                    module,
                    ModuleRefusalReason::Duplicate,
                    format!("a module `{}` was already given", module.id()),
                );
                continue;
            }
            if let Some(corpus) = corpus {
                let drift = module.drift(corpus)?;
                if !drift.is_current() {
                    refuse(
                        &mut refusals,
                        index,
                        module,
                        ModuleRefusalReason::Stale,
                        format!("the Corpus has drifted from its base: {drift}"),
                    );
                }
            }
        }

        // Typed edges: for each requirement, the providers that meet it.
        let mut providers: BTreeMap<&str, Vec<(usize, &Port)>> = BTreeMap::new();
        for (index, module) in modules.iter().enumerate() {
            for port in module.provides() {
                providers
                    .entry(&port.attribute)
                    .or_default()
                    .push((index, port));
            }
        }
        // For each module, for each requirement: the providers that type, by module index.
        let mut meets: BTreeMap<usize, Vec<(String, Vec<usize>)>> = BTreeMap::new();
        for (index, module) in modules.iter().enumerate() {
            if refusals.contains_key(&index) {
                continue;
            }
            for required in module.requires() {
                let candidates: Vec<(usize, &Port)> = providers
                    .get(required.attribute.as_str())
                    .into_iter()
                    .flatten()
                    .filter(|(provider, _)| *provider != index)
                    .copied()
                    .collect();
                if candidates.is_empty() {
                    refuse(
                        &mut refusals,
                        index,
                        module,
                        ModuleRefusalReason::Unprovided,
                        format!(
                            "requires `{}`, which no module provides",
                            required.attribute
                        ),
                    );
                    break;
                }
                let mut well = Vec::new();
                let mut first_ill = None;
                for (provider, port) in candidates {
                    match type_port(required, port) {
                        PortTyping::WellTyped => well.push(provider),
                        PortTyping::IllTyped(why) => {
                            first_ill.get_or_insert((provider, port, why));
                        }
                    }
                }
                if well.is_empty() {
                    let (provider, port, why) = first_ill.expect("a candidate was ill typed");
                    refuse(
                        &mut refusals,
                        index,
                        module,
                        ModuleRefusalReason::IllTyped,
                        format!(
                            "requires `{}` at `{}`, but `{}` provides `{}`: {why}",
                            required.attribute,
                            required.sort,
                            modules[provider].id(),
                            port.sort
                        ),
                    );
                    break;
                }
                meets
                    .entry(index)
                    .or_default()
                    .push((required.attribute.clone(), well));
            }
        }

        // A ring is refused at the module that would close it.
        let mut dag: Graph<String> = Graph::new();
        for (index, module) in modules.iter().enumerate() {
            if refusals.contains_key(&index) {
                continue;
            }
            dag.add_node(module.id().to_string());
            for (_, providing) in meets.get(&index).into_iter().flatten() {
                for &provider in providing {
                    if refusals.contains_key(&provider) {
                        continue;
                    }
                    if let Err(error) =
                        dag.add_edge(module.id().to_string(), modules[provider].id().to_string())
                    {
                        let path = match error {
                            DagError::Cycle(path) => path,
                            DagError::SelfLoop(id) => vec![id.clone(), id],
                        };
                        refuse(
                            &mut refusals,
                            index,
                            module,
                            ModuleRefusalReason::Cyclic,
                            format!(
                                "modules require each other in a ring: {}",
                                path.join(" -> ")
                            ),
                        );
                    }
                }
            }
        }

        // Refusal propagates: a requirement whose every provider was refused cannot be met.
        loop {
            let mut changed = false;
            for (index, module) in modules.iter().enumerate() {
                if refusals.contains_key(&index) {
                    continue;
                }
                for (attribute, providing) in meets.get(&index).into_iter().flatten() {
                    if providing
                        .iter()
                        .all(|provider| refusals.contains_key(provider))
                    {
                        let names: Vec<&str> = providing.iter().map(|p| modules[*p].id()).collect();
                        refuse(
                            &mut refusals,
                            index,
                            module,
                            ModuleRefusalReason::DependsOnRefused,
                            format!("requires `{attribute}`, but {names:?} (all that provide it) were refused"),
                        );
                        changed = true;
                        break;
                    }
                }
            }
            if !changed {
                break;
            }
        }

        // The admitted modules and their edges, in dependency order (written order where free).
        let mut admitted_dag: Graph<String> = Graph::new();
        let mut rank: BTreeMap<String, usize> = BTreeMap::new();
        for (index, module) in modules.iter().enumerate() {
            if refusals.contains_key(&index) {
                continue;
            }
            admitted_dag.add_node(module.id().to_string());
            rank.insert(module.id().to_string(), index);
        }
        for (index, module) in modules.iter().enumerate() {
            if refusals.contains_key(&index) {
                continue;
            }
            for (_, providing) in meets.get(&index).into_iter().flatten() {
                for &provider in providing {
                    if !refusals.contains_key(&provider) {
                        // Cannot fail: the refused ring-closers are already out.
                        let _ = admitted_dag
                            .add_edge(module.id().to_string(), modules[provider].id().to_string());
                    }
                }
            }
        }
        let order = admitted_dag.order_by(&rank);
        let mut by_id: BTreeMap<String, LanguageModule> = modules
            .iter()
            .enumerate()
            .filter(|(index, _)| !refusals.contains_key(index))
            .map(|(_, module)| (module.id().to_string(), module.clone()))
            .collect();
        let admitted: Vec<LanguageModule> =
            order.iter().filter_map(|id| by_id.remove(id)).collect();
        Ok(LogicAdmission {
            logic: Logic {
                modules: admitted,
                dag: admitted_dag,
            },
            refused: refusals.into_values().collect(),
        })
    }

    /// The admitted modules, providers before the modules that require them.
    pub fn modules(&self) -> &[LanguageModule] {
        &self.modules
    }

    pub fn module(&self, id: &str) -> Option<&LanguageModule> {
        self.modules.iter().find(|module| module.id() == id)
    }

    /// The modules as a DAG: `module -> a module it takes something from`.
    pub fn dag(&self) -> &Graph<String> {
        &self.dag
    }

    /// Everything `module` takes from, directly or not.
    pub fn upstream(&self, module: &str) -> BTreeSet<String> {
        self.dag.ancestors(&module.to_string())
    }

    /// Every module that takes from `module`, directly or not: what is lost if it goes.
    pub fn downstream(&self, module: &str) -> BTreeSet<String> {
        self.dag.descendants(&module.to_string())
    }

    /// The content hash of the Logic: each module's fingerprint in order, and the edges. It changes
    /// when any module, or the way they depend on one another, does.
    pub fn fingerprint(&self) -> String {
        let mut hasher = Sha256::new();
        for module in &self.modules {
            hasher.update(format!("module {} {}\n", module.id(), module.fingerprint()).as_bytes());
        }
        for (from, to) in self.dag.edges() {
            hasher.update(format!("edge {from} {to}\n").as_bytes());
        }
        hasher
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }
}

impl fmt::Display for ModuleRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} refused as {}: {}",
            self.module,
            self.reason.as_str(),
            self.ground
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataset::core::taxonomy::Taxonomy;
    use crate::collections::dataset::language::module::{
        CorpusSelection, ModuleKind, ModuleProvenance,
    };

    fn s(text: &str) -> String {
        text.to_string()
    }

    fn tagset(extra: &[(&str, &str)]) -> Taxonomy {
        Taxonomy::from_edges(
            [
                ("N", "word"),
                ("V", "word"),
                ("NN", "N"),
                ("NNS", "N"),
                ("VBZ", "V"),
            ]
            .iter()
            .chain(extra.iter())
            .map(|(a, b)| (s(a), s(b))),
        )
        .unwrap()
    }

    fn provenance(step: &str) -> ModuleProvenance {
        ModuleProvenance::new(CorpusSelection::default(), step, "test")
    }

    fn module(id: &str, kind: ModuleKind) -> LanguageModule {
        LanguageModule::opaque(id, kind, format!("content-{id}"), provenance(id))
    }

    fn tagger(provides: &str) -> LanguageModule {
        module("tagger", ModuleKind::Tagger)
            .providing(Port::new("pos", provides).in_tagset(tagset(&[])))
    }

    fn parser(requires: &str) -> LanguageModule {
        module("parser", ModuleKind::Parser)
            .requiring(Port::new("pos", requires).in_tagset(tagset(&[])))
    }

    fn admit(modules: Vec<LanguageModule>) -> LogicAdmission {
        Logic::admit_all(modules, None).unwrap()
    }

    #[test]
    fn a_module_is_admitted_when_what_it_requires_is_provided_at_or_below_the_sort_it_asks() {
        let admission = admit(vec![parser("N"), tagger("NN")]);

        assert!(admission.refused.is_empty());
        // Written parser first, but the tagger runs first: providers before readers.
        let order: Vec<&str> = admission.logic.modules().iter().map(|m| m.id()).collect();
        assert_eq!(order, ["tagger", "parser"]);
        assert_eq!(admission.logic.dag().edges(), [(s("parser"), s("tagger"))]);
        assert_eq!(
            admission.logic.downstream("tagger"),
            BTreeSet::from([s("parser")])
        );
    }

    #[test]
    fn a_parser_is_refused_for_a_mistyped_tagger_edge_with_its_ground() {
        // The tagger promises any word; the parser requires a noun.
        let admission = admit(vec![tagger("word"), parser("N")]);

        assert_eq!(admission.logic.modules().len(), 1);
        assert_eq!(admission.refused.len(), 1);
        let refusal = &admission.refused[0];
        assert_eq!(
            (refusal.module.as_str(), refusal.reason),
            ("parser", ModuleRefusalReason::IllTyped)
        );
        assert_eq!(
            refusal.ground,
            "requires `pos` at `N`, but `tagger` provides `word`: `word` is not at or below `N`"
        );
    }

    #[test]
    fn a_requirement_nobody_provides_is_refused() {
        let admission = admit(vec![parser("N")]);

        assert_eq!(admission.refused[0].reason, ModuleRefusalReason::Unprovided);
        assert!(admission.logic.modules().is_empty());
    }

    #[test]
    fn a_ring_of_modules_is_refused_at_the_module_that_closes_it() {
        let a = module("a", ModuleKind::Custom(s("x")))
            .requiring(Port::new("y", "t"))
            .providing(Port::new("x", "t"));
        let b = module("b", ModuleKind::Custom(s("x")))
            .requiring(Port::new("x", "t"))
            .providing(Port::new("y", "t"));

        let admission = admit(vec![a, b]);

        let cyclic: Vec<&ModuleRefusal> = admission
            .refused
            .iter()
            .filter(|r| r.reason == ModuleRefusalReason::Cyclic)
            .collect();
        assert_eq!(cyclic.len(), 1);
        assert!(cyclic[0].ground.contains("->"));
    }

    #[test]
    fn refusal_propagates_to_what_depends_on_it() {
        // The tagger is stale; the parser needs it; the chunker needs the parser.
        let provenance_stale = ModuleProvenance::new(
            CorpusSelection::default().with_layer("pos", "pos@old"),
            "fit",
            "test",
        );
        let stale_tagger =
            LanguageModule::opaque("tagger", ModuleKind::Tagger, "c", provenance_stale)
                .providing(Port::new("pos", "NN").in_tagset(tagset(&[])));
        let chunker = module("chunker", ModuleKind::Custom(s("chunker")))
            .requiring(Port::new("parse", "tree"));
        let parser = parser("N").providing(Port::new("parse", "tree"));
        let corpus = Corpus::from_texts(&["a b"]).unwrap();

        let admission =
            Logic::admit_all(vec![stale_tagger, parser, chunker], Some(&corpus)).unwrap();

        let reasons: Vec<(&str, ModuleRefusalReason)> = admission
            .refused
            .iter()
            .map(|r| (r.module.as_str(), r.reason))
            .collect();
        assert_eq!(
            reasons,
            [
                ("tagger", ModuleRefusalReason::Stale),
                ("parser", ModuleRefusalReason::DependsOnRefused),
                ("chunker", ModuleRefusalReason::DependsOnRefused),
            ]
        );
        assert!(admission.logic.modules().is_empty());
        assert_eq!(admission.refusals_frame().unwrap().shape(), (3, 3));
    }

    #[test]
    fn another_provider_keeps_a_requirement_met() {
        // Two taggers provide `pos`; one is stale, the other is not: the parser stands.
        let stale = LanguageModule::opaque(
            "old-tagger",
            ModuleKind::Tagger,
            "c",
            ModuleProvenance::new(
                CorpusSelection::default().with_layer("pos", "pos@old"),
                "fit",
                "t",
            ),
        )
        .providing(Port::new("pos", "NN").in_tagset(tagset(&[])));
        let corpus = Corpus::from_texts(&["a b"]).unwrap();

        let admission =
            Logic::admit_all(vec![stale, tagger("NN"), parser("N")], Some(&corpus)).unwrap();

        assert_eq!(admission.refused.len(), 1);
        assert_eq!(admission.refused[0].module, "old-tagger");
        let order: Vec<&str> = admission.logic.modules().iter().map(|m| m.id()).collect();
        assert_eq!(order, ["tagger", "parser"]);
    }

    #[test]
    fn two_tagset_versions_are_typed_by_compatibility() {
        // The parser was written against an older tagset; the tagger provides in a newer one that only
        // adds a sort: conservative, so the edge types.
        let newer = tagset(&[("JJ", "word")]);
        let tagger = module("tagger", ModuleKind::Tagger)
            .providing(Port::new("pos", "NNS").in_tagset(newer.clone()));
        let admitted = admit(vec![tagger.clone(), parser("N")]);
        assert!(admitted.refused.is_empty(), "{:?}", admitted.refused);

        // A newer tagset that moves NNS out from under N breaks the old reading: the edge is ill typed.
        let breaking = Taxonomy::from_edges(
            [
                ("N", "word"),
                ("V", "word"),
                ("NN", "N"),
                ("NNS", "V"),
                ("VBZ", "V"),
            ]
            .map(|(a, b)| (s(a), s(b))),
        )
        .unwrap();
        let moved = module("tagger", ModuleKind::Tagger)
            .providing(Port::new("pos", "NNS").in_tagset(breaking));
        let refused = admit(vec![moved, parser("N")]);
        assert_eq!(refused.refused[0].reason, ModuleRefusalReason::IllTyped);
        assert!(refused.refused[0].ground.contains("incompatible"));
    }

    #[test]
    fn without_a_tagset_the_sorts_must_be_the_same() {
        let provider = module("p", ModuleKind::Custom(s("p"))).providing(Port::new("x", "a"));
        let same = module("c1", ModuleKind::Custom(s("c"))).requiring(Port::new("x", "a"));
        let other = module("c2", ModuleKind::Custom(s("c"))).requiring(Port::new("x", "b"));

        let admission = admit(vec![provider, same, other]);

        assert_eq!(admission.refused.len(), 1);
        assert_eq!(admission.refused[0].module, "c2");
    }

    #[test]
    fn a_module_given_twice_is_refused_and_the_fingerprint_tracks_the_modules_and_edges() {
        let once = admit(vec![tagger("NN"), parser("N")]);
        let twice = admit(vec![tagger("NN"), tagger("NN"), parser("N")]);
        assert_eq!(twice.refused[0].reason, ModuleRefusalReason::Duplicate);
        assert_eq!(once.logic.fingerprint(), twice.logic.fingerprint());

        // A different module, or a module that no longer depends, is a different Logic.
        let other = admit(vec![tagger("NN"), module("parser", ModuleKind::Parser)]);
        assert_ne!(once.logic.fingerprint(), other.logic.fingerprint());
    }
}
