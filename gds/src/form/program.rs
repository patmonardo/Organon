//! Minimal Form program types.
//!
//! This module exists to carry a small, stable “program shape” into the Form evaluator.
//! At runtime, the only required field today is `Morph.patterns`, which drives the
//! `FormOperator` chain.
//!
//! Dialectical convention (semantic mapping; not enforced by the kernel):
//! - `Shape`   → Essence (the program's essential envelope / what is “there” as form)
//! - `Context` → Determination of Essence / Reflection (how the form is determined)
//! - `Morph`   → Ground as **Active Ground** (the operator chain that actualizes the determination)

use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::fmt;

/// Form program payload passed into the Form evaluator.
///
/// `FormShape` is the being-manifestation of a `PureFormPrinciple`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FormShape {
    pub shape: Shape,
    pub context: Context,
    pub morph: Morph,
}

impl FormShape {
    pub fn new(shape: Shape, context: Context, morph: Morph) -> Self {
        Self {
            shape,
            context,
            morph,
        }
    }

    pub fn from_principle(principle: PureFormPrinciple) -> Self {
        principle.into()
    }

    pub fn as_principle(&self) -> PureFormPrinciple {
        PureFormPrinciple::new(self.shape.clone(), self.context.clone(), self.morph.clone())
    }
}

/// Pure Form Principle: Shape/Context/Morph as principled triad.
///
/// Semantic mapping:
/// - `shape`   = first-seen form/appearance envelope
/// - `context` = reflective determination
/// - `morph`   = grounding operation (kriya of realization)
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PureFormPrinciple {
    pub shape: Shape,
    pub context: Context,
    pub morph: Morph,
}

impl PureFormPrinciple {
    pub fn new(shape: Shape, context: Context, morph: Morph) -> Self {
        Self {
            shape,
            context,
            morph,
        }
    }
}

impl From<PureFormPrinciple> for FormShape {
    fn from(principle: PureFormPrinciple) -> Self {
        Self {
            shape: principle.shape,
            context: principle.context,
            morph: principle.morph,
        }
    }
}

impl From<FormShape> for PureFormPrinciple {
    fn from(shape: FormShape) -> Self {
        Self {
            shape: shape.shape,
            context: shape.context,
            morph: shape.morph,
        }
    }
}

/// Optional structural metadata about the program.
///
/// Semantic convention: this is the program's *Essence* envelope.
///
/// Currently unused by the evaluator, but retained as a small, non-opinionated envelope
/// for schema-first expansion.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Shape {
    pub required_fields: Vec<String>,
    pub optional_fields: Vec<String>,
    pub type_constraints: HashMap<String, String>,
    pub validation_rules: HashMap<String, String>,
}

impl Shape {
    pub fn new(
        required_fields: Vec<String>,
        optional_fields: Vec<String>,
        type_constraints: HashMap<String, String>,
        validation_rules: HashMap<String, String>,
    ) -> Self {
        Self {
            required_fields,
            optional_fields,
            type_constraints,
            validation_rules,
        }
    }
}

/// Execution context metadata.
///
/// Semantic convention: this carries *Determination of Essence / Reflection* inputs.
///
/// Currently unused by the evaluator; kept lightweight.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Context {
    pub dependencies: Vec<String>,
    pub execution_order: Vec<String>,
    pub runtime_strategy: String,
    pub conditions: Vec<String>,
}

impl Context {
    pub fn new(
        dependencies: Vec<String>,
        execution_order: Vec<String>,
        runtime_strategy: String,
        conditions: Vec<String>,
    ) -> Self {
        Self {
            dependencies,
            execution_order,
            runtime_strategy,
            conditions,
        }
    }
}

/// The only part of the program required by the current Form ISA.
///
/// Semantic convention: `Morph` is **Active Ground** — the effective ground that
/// realizes the program through the selected operator chain.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Morph {
    /// Names of Form operators to run, in order.
    pub patterns: Vec<String>,
}

impl Morph {
    pub fn new(patterns: Vec<String>) -> Self {
        Self { patterns }
    }
}

/// Domain specification envelope used for GDSL/SDSL representations in-kernel.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Specification {
    pub name: String,
    pub version: Option<String>,
    pub attributes: HashMap<String, String>,
}

impl Specification {
    pub fn new(name: String, version: Option<String>, attributes: HashMap<String, String>) -> Self {
        Self {
            name,
            version,
            attributes,
        }
    }

    /// Attach structured embedding metadata into namespaced specification attributes.
    ///
    /// This keeps current struct shape stable while allowing progressive FormDB/GDSL/SDSL
    /// modeling in-kernel.
    pub fn with_embedding(mut self, embedding: &SpecificationEmbedding) -> Self {
        embedding.write_to_attributes(&mut self.attributes);
        self
    }

    /// Read structured embedding metadata from namespaced attributes.
    pub fn embedding(&self) -> SpecificationEmbedding {
        SpecificationEmbedding::from_attributes(&self.attributes)
    }
}

const ATTR_KIND: &str = "formdb.kind";
const ATTR_LOGIC: &str = "form.logic";
const ATTR_SCHEMA_REF: &str = "formdb.schema_ref";
const ATTR_CYPHER_FACT_GRAPH: &str = "formdb.cypher.fact_graph";
const ATTR_CYPHER_KNOWLEDGE_GRAPH: &str = "formdb.cypher.knowledge_graph";
const ATTR_CYPHER_LABELS: &str = "formdb.cypher.labels";
const ATTR_CYPHER_REL_TYPES: &str = "formdb.cypher.relationship_types";
const ATTR_ENGINE: &str = "formdb.engine";
const ATTR_CLIENT_SDK: &str = "formdb.client_sdk";
const ATTR_INTEROP_SURFACE: &str = "formdb.interop_surface";
const ATTR_HUMAN_LOOP: &str = "formdb.human_in_loop";

/// Classification for FormDB specification role in the GDSL/SDSL pathway.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpecificationKind {
    Gdsl,
    Sdsl,
    Unknown,
}

impl Default for SpecificationKind {
    fn default() -> Self {
        Self::Unknown
    }
}

impl SpecificationKind {
    fn as_attr(&self) -> &'static str {
        match self {
            Self::Gdsl => "gdsl",
            Self::Sdsl => "sdsl",
            Self::Unknown => "unknown",
        }
    }

    fn from_attr(value: Option<&str>) -> Self {
        match value {
            Some("gdsl") => Self::Gdsl,
            Some("sdsl") => Self::Sdsl,
            _ => Self::Unknown,
        }
    }
}

/// Structured metadata that embeds FormDB semantics into a specification.
///
/// This is a Rust-side mock/progressive model that aligns with TS/Zod-first schemas
/// without forcing immediate deep type coupling.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SpecificationEmbedding {
    pub kind: SpecificationKind,
    pub schema_ref: Option<String>,
    pub cypher_fact_graph: Option<String>,
    pub cypher_knowledge_graph: Option<String>,
    pub cypher_labels: Vec<String>,
    pub cypher_relationship_types: Vec<String>,
    pub engine: Option<String>,
    pub client_sdk: Option<String>,
    pub interop_surface: Option<String>,
    pub human_in_loop: bool,
}

impl SpecificationEmbedding {
    pub fn write_to_attributes(&self, attributes: &mut HashMap<String, String>) {
        attributes.insert(ATTR_KIND.to_string(), self.kind.as_attr().to_string());

        write_opt_attr(attributes, ATTR_SCHEMA_REF, self.schema_ref.as_deref());
        write_opt_attr(
            attributes,
            ATTR_CYPHER_FACT_GRAPH,
            self.cypher_fact_graph.as_deref(),
        );
        write_opt_attr(
            attributes,
            ATTR_CYPHER_KNOWLEDGE_GRAPH,
            self.cypher_knowledge_graph.as_deref(),
        );
        write_opt_attr(attributes, ATTR_ENGINE, self.engine.as_deref());
        write_vec_attr(attributes, ATTR_CYPHER_LABELS, &self.cypher_labels);
        write_vec_attr(
            attributes,
            ATTR_CYPHER_REL_TYPES,
            &self.cypher_relationship_types,
        );
        write_opt_attr(attributes, ATTR_CLIENT_SDK, self.client_sdk.as_deref());
        write_opt_attr(
            attributes,
            ATTR_INTEROP_SURFACE,
            self.interop_surface.as_deref(),
        );
        attributes.insert(ATTR_HUMAN_LOOP.to_string(), self.human_in_loop.to_string());
    }

    pub fn from_attributes(attributes: &HashMap<String, String>) -> Self {
        let kind = SpecificationKind::from_attr(attributes.get(ATTR_KIND).map(String::as_str));

        Self {
            kind,
            schema_ref: attributes.get(ATTR_SCHEMA_REF).cloned(),
            cypher_fact_graph: attributes.get(ATTR_CYPHER_FACT_GRAPH).cloned(),
            cypher_knowledge_graph: attributes.get(ATTR_CYPHER_KNOWLEDGE_GRAPH).cloned(),
            cypher_labels: read_vec_attr(attributes, ATTR_CYPHER_LABELS),
            cypher_relationship_types: read_vec_attr(attributes, ATTR_CYPHER_REL_TYPES),
            engine: attributes.get(ATTR_ENGINE).cloned(),
            client_sdk: attributes.get(ATTR_CLIENT_SDK).cloned(),
            interop_surface: attributes.get(ATTR_INTEROP_SURFACE).cloned(),
            human_in_loop: attributes
                .get(ATTR_HUMAN_LOOP)
                .map(|value| value == "true")
                .unwrap_or(false),
        }
    }
}

fn write_opt_attr(attributes: &mut HashMap<String, String>, key: &str, value: Option<&str>) {
    if let Some(value) = value {
        attributes.insert(key.to_string(), value.to_string());
    } else {
        attributes.remove(key);
    }
}

fn write_vec_attr(attributes: &mut HashMap<String, String>, key: &str, values: &[String]) {
    if values.is_empty() {
        attributes.remove(key);
    } else {
        attributes.insert(key.to_string(), values.join(","));
    }
}

fn read_vec_attr(attributes: &HashMap<String, String>, key: &str) -> Vec<String> {
    attributes
        .get(key)
        .map(|value| {
            value
                .split(',')
                .map(str::trim)
                .filter(|part| !part.is_empty())
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// A named application-level Form module.
///
/// Each form contributes feature descriptors and one or more operator patterns
/// that can be compiled into `Morph.patterns` for execution.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ApplicationForm {
    pub name: String,
    pub domain: String,
    pub features: Vec<String>,
    pub patterns: Vec<String>,
    pub specifications: HashMap<String, String>,
}

/// Principled-effect: the contained applied moment of a Given Form.
///
/// This is the Application Form as applied-to-appearance (typically dataset-facing SDSL).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PrincipledEffect {
    pub application_form: ApplicationForm,
    pub appearance: Option<String>,
}

impl PrincipledEffect {
    pub fn new(application_form: ApplicationForm, appearance: Option<String>) -> Self {
        Self {
            application_form,
            appearance,
        }
    }
}

/// Ordered Given Form moments for evaluation staging.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GivenFormStage {
    /// Principle container (PureForm/GDSL moment)
    GdslPrinciple,
    /// Principled-effect contained in appearance (SDSL moment)
    SdslPrincipledEffect,
    /// Evaluation moment that unifies principle and effect
    Eval,
}

/// The explicit seven-layer perfected Given Form decomposition:
/// 3 Principle + 3 Principled-Effect + 1 Evaluation (monadic).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PerfectedGivenFormLayer {
    PrincipleShape,
    PrincipleContext,
    PrincipleMorph,
    EffectEntity,
    EffectProperty,
    EffectAspect,
    EvaluationMonadic,
}

/// Applied projection of the already-given program form used prior to evaluation.
///
/// `ProgramSpec` is the GivenForm proper: the full `program ... end` object,
/// whether authored externally as textual specification or internally as Rust-side
/// structured data. `GivenFormEnvelope` is the staged applied moment derived from
/// that given program when the PureForm principle is projected through a selected
/// Application Form and optional appearance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GivenFormEnvelope {
    pub principle: PureFormPrinciple,
    pub principled_effect: PrincipledEffect,
}

impl GivenFormEnvelope {
    pub fn new(principle: PureFormPrinciple, principled_effect: PrincipledEffect) -> Self {
        Self {
            principle,
            principled_effect,
        }
    }

    pub fn stage_order() -> [GivenFormStage; 3] {
        [
            GivenFormStage::GdslPrinciple,
            GivenFormStage::SdslPrincipledEffect,
            GivenFormStage::Eval,
        ]
    }

    pub fn into_perfected(self) -> PerfectedGivenForm {
        PerfectedGivenForm::from_envelope(self)
    }
}

/// Explicit decomposition of a Given Form into seven layers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PerfectedGivenForm {
    pub envelope: GivenFormEnvelope,
    pub entity: String,
    pub property: String,
    pub aspect: String,
}

impl PerfectedGivenForm {
    pub fn from_envelope(envelope: GivenFormEnvelope) -> Self {
        let effect = &envelope.principled_effect;
        let app = &effect.application_form;
        // FormDB names its own effect. An appearance is only a fallback
        // for programs without a declaration from Logic.
        let entity = app
            .specifications
            .get("effect.entity")
            .cloned()
            .unwrap_or_else(|| format!("entity::{}", app.name));
        let property = app
            .specifications
            .get("effect.property")
            .cloned()
            .unwrap_or_else(|| format!("property::{}", app.name));
        let aspect = app
            .specifications
            .get("effect.aspect")
            .cloned()
            .unwrap_or_else(|| {
                format!(
                    "aspect::{}",
                    effect.appearance.as_ref().unwrap_or(&app.name)
                )
            });

        Self {
            envelope,
            entity,
            property,
            aspect,
        }
    }

    pub fn layers() -> [PerfectedGivenFormLayer; 7] {
        [
            PerfectedGivenFormLayer::PrincipleShape,
            PerfectedGivenFormLayer::PrincipleContext,
            PerfectedGivenFormLayer::PrincipleMorph,
            PerfectedGivenFormLayer::EffectEntity,
            PerfectedGivenFormLayer::EffectProperty,
            PerfectedGivenFormLayer::EffectAspect,
            PerfectedGivenFormLayer::EvaluationMonadic,
        ]
    }
}

impl ApplicationForm {
    pub(crate) const FORM_DB_PILLARS: [&'static str; 6] = [
        "principle.shape",
        "principle.context",
        "principle.morph",
        "effect.entity",
        "effect.property",
        "effect.aspect",
    ];

    pub(crate) fn has_form_db_refs(&self) -> bool {
        Self::FORM_DB_PILLARS
            .iter()
            .any(|key| self.specifications.contains_key(*key))
    }

    /// Canonical applied Form for Organon platform mediation.
    ///
    /// The descriptor names capability lanes only. Their concrete GraphFrame,
    /// TaskFrame, Dataset, and return bindings remain owned by downstream
    /// execution frames rather than Form core.
    pub fn organon() -> Self {
        Self::new(
            "organon".to_string(),
            "organon-platform".to_string(),
            vec!["program".to_string()],
            vec![
                "graphframe.determine".to_string(),
                "taskframe.constitute".to_string(),
                "dataset.evidence".to_string(),
                "form.return".to_string(),
            ],
            HashMap::from([
                (
                    "graphframe".to_string(),
                    "graphframe.execution-intent".to_string(),
                ),
                (
                    "taskframe".to_string(),
                    "taskframe.workflow-constitution".to_string(),
                ),
                ("dataset".to_string(), "dataset.evidence-return".to_string()),
                ("return".to_string(), "eval-form.organic-unity".to_string()),
            ]),
        )
    }

    pub fn new(
        name: String,
        domain: String,
        features: Vec<String>,
        patterns: Vec<String>,
        specifications: HashMap<String, String>,
    ) -> Self {
        Self {
            name,
            domain,
            features,
            patterns,
            specifications,
        }
    }
}

/// Program-level FormDB projection used by the Rust kernel.
///
/// This program object is itself the GivenForm: the complete `program ... end`
/// specification as accepted by the compiler boundary, whether it arrived from
/// external text, Rust functional macros, or JSON-backed structured construction.
/// The TypeScript agent/service layer can eventually carry a corresponding
/// GivenForm representation, but that cross-layer identity does not require the
/// Rust kernel and TS layer to share one concrete in-memory type.
///
/// `form` is the stable evaluator payload.
/// `gdsl` and `sdsl` carry canonical/specification metadata.
/// `application_forms` and `selected_forms` model the feature suite projected into execution.
///
/// Design note:
/// - Compiler concern: accept the GivenForm and produce a stable Program Compile-IR.
/// - Evaluator concern: execute/interpret that IR inside a projection world.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProgramSpec {
    pub form: FormShape,
    pub gdsl: Specification,
    pub sdsl: Vec<Specification>,
    pub application_forms: Vec<ApplicationForm>,
    pub selected_forms: Vec<String>,
}

impl ProgramSpec {
    pub fn new(
        form: FormShape,
        gdsl: Specification,
        sdsl: Vec<Specification>,
        application_forms: Vec<ApplicationForm>,
        selected_forms: Vec<String>,
    ) -> Self {
        Self {
            form,
            gdsl,
            sdsl,
            application_forms,
            selected_forms,
        }
    }

    /// Name the SDSL that governs this whole Form, across all its ApplicationForms.
    pub fn with_logic(mut self, name: impl Into<String>) -> Self {
        self.gdsl.attributes.insert(ATTR_LOGIC.into(), name.into());
        self
    }

    /// Resolve the GDSL selector to exactly one declared SDSL. Merely listing
    /// an SDSL (even a single one) does not give it authority over a Form.
    pub fn logic_binding(&self) -> Result<Option<LogicBinding>, ProgramSpecError> {
        let Some(name) = self.gdsl.attributes.get(ATTR_LOGIC) else {
            return Ok(None);
        };
        if name.trim().is_empty() {
            return Err(ProgramSpecError::EmptyLogicTarget);
        }
        let mut candidates = self
            .sdsl
            .iter()
            .enumerate()
            .filter(|(_, spec)| &spec.name == name);
        let Some((index, spec)) = candidates.next() else {
            return Err(ProgramSpecError::UnknownLogicTarget(name.clone()));
        };
        if candidates.next().is_some() {
            return Err(ProgramSpecError::AmbiguousLogicTarget(name.clone()));
        }
        Ok(Some(LogicBinding {
            name: spec.name.clone(),
            version: spec.version.clone(),
            source_feature: ProgramFeatureId::Sdsl { index },
        }))
    }

    /// Compiles a deterministic execution plan by resolving selected application forms
    /// and appending their patterns after the base `form.morph.patterns` chain.
    pub fn compile_execution_plan(&self) -> Result<ProgramExecutionPlan, ProgramSpecError> {
        self.logic_binding()?;
        let registry = ApplicationFormRegistry::new(self.application_forms.clone())?;
        registry.compile(&self.form.morph, &self.selected_forms)
    }

    /// Compile into an explicit IR artifact.
    ///
    /// This is the compiler-facing boundary used by Dataset/SDSL and codegen work.
    pub fn compile(&self) -> Result<ProgramCompileIr, ProgramSpecError> {
        let features = self.define_features()?;
        Ok(ProgramCompileIr::from_features(features))
    }

    /// Compile the kernel-facing dataset mediation surface for agents.
    ///
    /// This API treats datasets as semantic objects and provides deterministic
    /// bindings into FactStore and KnowledgeStore facilities.
    pub fn compile_kernel_dataset_api(&self) -> Result<KernelDatasetApi, ProgramSpecError> {
        let features = self.define_features()?;
        Ok(KernelDatasetApi::from_features(features))
    }

    /// Compile a shell-level mediation plan from Program semantics.
    ///
    /// Shell remains the top-level mediator: dataset semantics first,
    /// store construction second, execution opcodes last.
    pub fn compile_shell_execution_plan(&self) -> Result<ShellExecutionPlan, ProgramSpecError> {
        let features = self.define_features()?;
        let ir = ProgramCompileIr::from_features(features.clone());
        let dataset_api = KernelDatasetApi::from_features(features.clone());
        let soul = ProgramFeatureSoul::from_features(features);
        Ok(ShellExecutionPlan::from_kernel_surfaces(
            dataset_api,
            soul,
            ir,
        ))
    }

    /// Compile the ProgramFeature soul projection that bridges:
    /// - DataFrame UML-like semantics
    /// - Shell procedure/pipeline execution routes
    /// - Agent workflow and reflective features
    pub fn compile_feature_soul(&self) -> Result<ProgramFeatureSoul, ProgramSpecError> {
        let features = self.define_features()?;
        Ok(ProgramFeatureSoul::from_features(features))
    }

    /// Define canonical Program Features unfolded from the GivenForm before compiler
    /// artifacts are constructed.
    ///
    /// This feature surface is the intended composition boundary for Dataset/DataFrame
    /// systems and acts as the semantic contract that compiler outputs must conform to.
    /// The program itself remains the GivenForm; these features are its articulated
    /// determinations for downstream compilation and mediation.
    pub fn define_features(&self) -> Result<ProgramFeatures, ProgramSpecError> {
        let registry = ApplicationFormRegistry::new(self.application_forms.clone())?;
        let selected = registry.select(&self.selected_forms)?;
        let mut features = Vec::new();

        for app in &selected {
            features.push(ProgramFeature::declared(
                ProgramFeatureId::ApplicationForm {
                    name: app.name.clone(),
                },
                &app.name,
            ));
        }

        for (id, pattern) in declared_patterns(&self.form.morph, &selected) {
            features.push(ProgramFeature::declared(id, pattern));
        }

        for (index, dependency) in self.form.context.dependencies.iter().enumerate() {
            features.push(ProgramFeature::declared(
                ProgramFeatureId::ContextDependency { index },
                dependency,
            ));
        }

        for (index, condition) in self.form.context.conditions.iter().enumerate() {
            features.push(ProgramFeature::declared(
                ProgramFeatureId::ContextCondition { index },
                condition,
            ));
        }

        features.push(ProgramFeature::declared(
            ProgramFeatureId::Gdsl,
            &self.gdsl.name,
        ));
        // These are declarations only. Selecting a governing logic is a separate decision.
        for (index, spec) in self.sdsl.iter().enumerate() {
            features.push(ProgramFeature::declared(
                ProgramFeatureId::Sdsl { index },
                &spec.name,
            ));
        }

        Ok(ProgramFeatures {
            program_name: self.gdsl.name.clone(),
            selected_forms: selected.iter().map(|app| app.name.clone()).collect(),
            features,
            logic_binding: self.logic_binding()?,
        })
    }

    /// Resolve a specification declaration against its owning GivenForm, retaining
    /// the version and attributes even when two specifications have the same name.
    pub fn specification_binding(&self, id: &ProgramFeatureId) -> Option<&Specification> {
        match id {
            ProgramFeatureId::Gdsl => Some(&self.gdsl),
            ProgramFeatureId::Sdsl { index } => self.sdsl.get(*index),
            _ => None,
        }
    }

    /// Project the already-given program form into applied staging envelopes for each
    /// selected Application Form.
    ///
    /// This does not create the GivenForm itself. The `ProgramSpec` is already that
    /// GivenForm. This method derives per-application projections that model the
    /// pre-eval bridge:
    /// 1) PureForm principle (GDSL moment)
    /// 2) Principled-effect in appearance (SDSL moment)
    /// 3) Eval unification moment
    pub fn given_forms(
        &self,
        appearance: Option<String>,
    ) -> Result<Vec<GivenFormEnvelope>, ProgramSpecError> {
        let registry = ApplicationFormRegistry::new(self.application_forms.clone())?;
        let principle = self.form.as_principle();
        Ok(registry
            .select(&self.selected_forms)?
            .into_iter()
            .map(|app| {
                GivenFormEnvelope::new(
                    principle.clone(),
                    PrincipledEffect::new(app.clone(), appearance.clone()),
                )
            })
            .collect())
    }
}

impl From<FormShape> for ProgramSpec {
    fn from(form: FormShape) -> Self {
        Self {
            form,
            gdsl: Specification::default(),
            sdsl: Vec::new(),
            application_forms: Vec::new(),
            selected_forms: Vec::new(),
        }
    }
}

impl From<ProgramSpec> for FormShape {
    fn from(program: ProgramSpec) -> Self {
        program.form
    }
}

/// Compiled runtime plan produced from a `ProgramSpec`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProgramExecutionPlan {
    pub selected_forms: Vec<String>,
    pub patterns: Vec<String>,
}

/// Canonical feature kinds that define what a Program means prior to compilation.
///
/// The GDSL-facing variants are the Doctrine taxonomy: Source → Observation →
/// Reflection → Principle → Concept → Judgment → Syllogism → Procedure.
/// `ApplicationForm` and `OperatorPattern` remain as the native PureForm bridge
/// for existing `ProgramSpec` execution-plan opcodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgramFeatureKind {
    Import,
    Source,
    Observation,
    Reflection,
    Logogenesis,
    Subfeature,
    Principle,
    Condition,
    Mark,
    Concept,
    Judgment,
    Syllogism,
    Inference,
    Query,
    Procedure,
    SpecificationBinding,
    ApplicationForm,
    OperatorPattern,
}

impl ProgramFeatureKind {
    /// Every kind, in declaration order.
    pub const ALL: [ProgramFeatureKind; 18] = [
        Self::Import,
        Self::Source,
        Self::Observation,
        Self::Reflection,
        Self::Logogenesis,
        Self::Subfeature,
        Self::Principle,
        Self::Condition,
        Self::Mark,
        Self::Concept,
        Self::Judgment,
        Self::Syllogism,
        Self::Inference,
        Self::Query,
        Self::Procedure,
        Self::SpecificationBinding,
        Self::ApplicationForm,
        Self::OperatorPattern,
    ];

    /// The kind named by `name` (as [`Self::as_str`] writes it).
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.as_str() == name)
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Import => "import",
            Self::Source => "source",
            Self::Observation => "observation",
            Self::Reflection => "reflection",
            Self::Logogenesis => "logogenesis",
            Self::Subfeature => "subfeature",
            Self::Principle => "principle",
            Self::Condition => "condition",
            Self::Mark => "mark",
            Self::Concept => "concept",
            Self::Judgment => "judgment",
            Self::Syllogism => "syllogism",
            Self::Inference => "inference",
            Self::Query => "query",
            Self::Procedure => "procedure",
            Self::SpecificationBinding => "specification-binding",
            Self::ApplicationForm => "application-form",
            Self::OperatorPattern => "operator-pattern",
        }
    }

    pub fn is_operator_pattern(&self) -> bool {
        matches!(self, Self::OperatorPattern)
    }

    pub fn is_fact_store_candidate(&self) -> bool {
        matches!(
            self,
            Self::Source
                | Self::Observation
                | Self::Logogenesis
                | Self::Subfeature
                | Self::Condition
                | Self::Mark
                | Self::Concept
                | Self::ApplicationForm
                | Self::OperatorPattern
        )
    }

    pub fn is_knowledge_store_candidate(&self) -> bool {
        matches!(
            self,
            Self::Import
                | Self::Reflection
                | Self::Principle
                | Self::Judgment
                | Self::Syllogism
                | Self::Inference
                | Self::Query
                | Self::Procedure
                | Self::SpecificationBinding
        )
    }

    pub fn is_dataframe_entity_candidate(&self) -> bool {
        matches!(
            self,
            Self::ApplicationForm | Self::Procedure | Self::SpecificationBinding
        )
    }

    pub fn is_dataframe_attribute_candidate(&self) -> bool {
        matches!(
            self,
            Self::Source
                | Self::Observation
                | Self::Subfeature
                | Self::Condition
                | Self::Mark
                | Self::Concept
        )
    }

    pub fn is_dataframe_relation_candidate(&self) -> bool {
        matches!(
            self,
            Self::Import
                | Self::Reflection
                | Self::Logogenesis
                | Self::Principle
                | Self::Judgment
                | Self::Syllogism
                | Self::Inference
                | Self::Query
                | Self::OperatorPattern
        )
    }

    pub fn is_procedure_binding_candidate(&self) -> bool {
        matches!(
            self,
            Self::Procedure | Self::Principle | Self::Inference | Self::Query
        )
    }

    pub fn is_pipeline_binding_candidate(&self) -> bool {
        matches!(
            self,
            Self::Source
                | Self::Observation
                | Self::Condition
                | Self::Subfeature
                | Self::Mark
                | Self::Concept
                | Self::OperatorPattern
                | Self::ApplicationForm
        )
    }

    pub fn is_workflow_plan_candidate(&self) -> bool {
        matches!(
            self,
            Self::Condition
                | Self::Reflection
                | Self::Logogenesis
                | Self::Principle
                | Self::Judgment
                | Self::Syllogism
                | Self::Inference
                | Self::Query
                | Self::Procedure
        )
    }

    pub fn is_agential_reflection_candidate(&self) -> bool {
        matches!(
            self,
            Self::Reflection
                | Self::Logogenesis
                | Self::Principle
                | Self::Concept
                | Self::Judgment
                | Self::Inference
        )
    }
}

/// Declaration address within one GivenForm. Indices are zero-based within
/// the named list in the source, independent of selection and VM phase order.
/// These are local addresses, not persistent identities across source edits.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(tag = "origin", rename_all = "snake_case")]
pub enum ProgramFeatureId {
    Gdsl,
    Sdsl { index: usize },
    ApplicationForm { name: String },
    BasePattern { index: usize },
    ApplicationPattern { name: String, index: usize },
    ContextDependency { index: usize },
    ContextCondition { index: usize },
}

impl ProgramFeatureId {
    pub fn application(&self) -> Option<&str> {
        match self {
            Self::ApplicationForm { name } | Self::ApplicationPattern { name, .. } => Some(name),
            _ => None,
        }
    }
}

/// Atomic program feature used by Dataset/DataFrame composition and compiler inputs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgramFeature {
    /// Standalone Shell and Dataset features may have no GivenForm address.
    pub id: Option<ProgramFeatureId>,
    pub kind: ProgramFeatureKind,
    pub value: String,
    pub source: String,
}

impl ProgramFeature {
    pub fn new(kind: ProgramFeatureKind, value: String, source: String) -> Self {
        Self {
            id: None,
            kind,
            value,
            source,
        }
    }

    fn declared(id: ProgramFeatureId, value: &str) -> Self {
        let (kind, source) = match &id {
            ProgramFeatureId::Gdsl => (ProgramFeatureKind::SpecificationBinding, "specification"),
            ProgramFeatureId::Sdsl { .. } => (ProgramFeatureKind::SpecificationBinding, "sdsl"),
            ProgramFeatureId::ApplicationForm { .. } => {
                (ProgramFeatureKind::ApplicationForm, "application_form")
            }
            ProgramFeatureId::BasePattern { .. } | ProgramFeatureId::ApplicationPattern { .. } => {
                (ProgramFeatureKind::OperatorPattern, "operator_pattern")
            }
            ProgramFeatureId::ContextDependency { .. } => {
                (ProgramFeatureKind::Import, "context_dependency")
            }
            ProgramFeatureId::ContextCondition { .. } => {
                (ProgramFeatureKind::Condition, "context_condition")
            }
        };
        Self {
            id: Some(id),
            kind,
            value: value.to_owned(),
            source: format!("{source}::{value}"),
        }
    }
}

/// The SDSL specification selected by GDSL's `form.logic` attribute.
/// The address resolves to the full specification in the GivenForm's contract.
/// Binding identifies the target language. It does not install an interpreter.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogicBinding {
    pub name: String,
    pub version: Option<String>,
    pub source_feature: ProgramFeatureId,
}

/// Feature-level definition of a Program; compiler artifacts must conform to this.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProgramFeatures {
    pub program_name: String,
    pub selected_forms: Vec<String>,
    pub features: Vec<ProgramFeature>,
    pub logic_binding: Option<LogicBinding>,
}

impl ProgramFeatures {
    pub fn new(
        program_name: String,
        selected_forms: Vec<String>,
        features: Vec<ProgramFeature>,
    ) -> Self {
        Self {
            program_name,
            selected_forms,
            features,
            logic_binding: None,
        }
    }

    pub fn by_id(&self, id: &ProgramFeatureId) -> Option<&ProgramFeature> {
        self.features
            .iter()
            .find(|feature| feature.id.as_ref() == Some(id))
    }

    pub fn operators(&self) -> impl Iterator<Item = &ProgramFeature> {
        self.features
            .iter()
            .filter(|feature| feature.kind.is_operator_pattern())
    }

    pub fn opcodes(&self) -> Vec<String> {
        self.operators()
            .map(|feature| feature.value.clone())
            .collect()
    }
}

/// Compiler artifact for Program Features.
///
/// This is intentionally runtime-agnostic and can be consumed by codegen,
/// Dataset/SDSL infrastructure, or evaluator runtimes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProgramCompileIr {
    pub program_name: String,
    pub selected_forms: Vec<String>,
    pub opcodes: Vec<String>,
}

impl ProgramCompileIr {
    pub fn new(program_name: String, selected_forms: Vec<String>, opcodes: Vec<String>) -> Self {
        Self {
            program_name,
            selected_forms,
            opcodes,
        }
    }

    pub fn into_execution_plan(self) -> ProgramExecutionPlan {
        ProgramExecutionPlan::new(self.selected_forms, self.opcodes)
    }

    pub fn from_features(features: ProgramFeatures) -> Self {
        let opcodes = features.opcodes();
        Self {
            program_name: features.program_name,
            selected_forms: features.selected_forms,
            opcodes,
        }
    }
}

/// Kernel-facing semantic Dataset API for agent execution.
///
/// This keeps agent input shape dataset-first while carrying deterministic
/// projections into FactStore and KnowledgeStore construction.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KernelDatasetApi {
    pub program_name: String,
    pub selected_forms: Vec<String>,
    pub semantic_artifacts: Vec<String>,
    pub fact_store_bindings: Vec<String>,
    pub knowledge_store_bindings: Vec<String>,
}

impl KernelDatasetApi {
    pub fn new(
        program_name: String,
        selected_forms: Vec<String>,
        semantic_artifacts: Vec<String>,
        fact_store_bindings: Vec<String>,
        knowledge_store_bindings: Vec<String>,
    ) -> Self {
        Self {
            program_name,
            selected_forms,
            semantic_artifacts,
            fact_store_bindings,
            knowledge_store_bindings,
        }
    }

    pub fn from_features(features: ProgramFeatures) -> Self {
        let mut semantic_artifacts = Vec::with_capacity(features.features.len());
        let mut fact_store_bindings = Vec::new();
        let mut knowledge_store_bindings = Vec::new();

        for feature in &features.features {
            let binding = format!(
                "{}:{}@{}",
                feature.kind.as_str(),
                feature.value,
                feature.source
            );
            semantic_artifacts.push(binding.clone());

            if feature.kind.is_fact_store_candidate() {
                fact_store_bindings.push(binding.clone());
            }

            if feature.kind.is_knowledge_store_candidate() {
                knowledge_store_bindings.push(binding);
            }
        }

        Self {
            program_name: features.program_name,
            selected_forms: features.selected_forms,
            semantic_artifacts,
            fact_store_bindings,
            knowledge_store_bindings,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DataFrameUmlProjection {
    pub entities: Vec<String>,
    pub attributes: Vec<String>,
    pub relations: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProgramWorkflowPlan {
    pub planning_steps: Vec<String>,
    pub feature_steps: Vec<String>,
    pub reflection_steps: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProgramFeatureSoul {
    pub program_name: String,
    pub selected_forms: Vec<String>,
    pub dataframe: DataFrameUmlProjection,
    pub workflow: ProgramWorkflowPlan,
    pub procedure_bindings: Vec<String>,
    pub pipeline_bindings: Vec<String>,
    pub agential_reflection_bindings: Vec<String>,
}

impl ProgramFeatureSoul {
    pub fn from_features(features: ProgramFeatures) -> Self {
        let mut dataframe_entities = Vec::new();
        let mut dataframe_attributes = Vec::new();
        let mut dataframe_relations = Vec::new();

        let mut workflow_planning = Vec::new();
        let mut workflow_features = Vec::new();
        let mut workflow_reflections = Vec::new();

        let mut procedure_bindings = Vec::new();
        let mut pipeline_bindings = Vec::new();
        let mut agential_reflection_bindings = Vec::new();

        for feature in &features.features {
            let binding = format!(
                "{}:{}@{}",
                feature.kind.as_str(),
                feature.value,
                feature.source
            );

            if feature.kind.is_dataframe_entity_candidate() {
                dataframe_entities.push(binding.clone());
            }

            if feature.kind.is_dataframe_attribute_candidate() {
                dataframe_attributes.push(binding.clone());
                workflow_features.push(binding.clone());
            }

            if feature.kind.is_dataframe_relation_candidate() {
                dataframe_relations.push(binding.clone());
            }

            if feature.kind.is_workflow_plan_candidate() {
                workflow_planning.push(binding.clone());
            }

            if feature.kind.is_procedure_binding_candidate() {
                procedure_bindings.push(binding.clone());
            }

            if feature.kind.is_pipeline_binding_candidate() {
                pipeline_bindings.push(binding.clone());
            }

            if feature.kind.is_agential_reflection_candidate() {
                workflow_reflections.push(binding.clone());
                agential_reflection_bindings.push(binding);
            }
        }

        Self {
            program_name: features.program_name,
            selected_forms: features.selected_forms,
            dataframe: DataFrameUmlProjection {
                entities: dataframe_entities,
                attributes: dataframe_attributes,
                relations: dataframe_relations,
            },
            workflow: ProgramWorkflowPlan {
                planning_steps: workflow_planning,
                feature_steps: workflow_features,
                reflection_steps: workflow_reflections,
            },
            procedure_bindings,
            pipeline_bindings,
            agential_reflection_bindings,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShellExecutionStep {
    MaterializeDatasetArtifact(String),
    BuildFactStoreBinding(String),
    BuildKnowledgeStoreBinding(String),
    ExecuteProcedureBinding(String),
    ExecutePipelineBinding(String),
    ExecuteWorkflowStep(String),
    ReflectAgentialFeature(String),
    ExecuteOpcode(String),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShellExecutionPlan {
    pub program_name: String,
    pub selected_forms: Vec<String>,
    pub steps: Vec<ShellExecutionStep>,
}

impl ShellExecutionPlan {
    pub fn new(
        program_name: String,
        selected_forms: Vec<String>,
        steps: Vec<ShellExecutionStep>,
    ) -> Self {
        Self {
            program_name,
            selected_forms,
            steps,
        }
    }

    pub fn from_dataset_api_and_ir(dataset_api: KernelDatasetApi, ir: ProgramCompileIr) -> Self {
        Self::from_kernel_surfaces(dataset_api, ProgramFeatureSoul::default(), ir)
    }

    pub fn from_kernel_surfaces(
        dataset_api: KernelDatasetApi,
        soul: ProgramFeatureSoul,
        ir: ProgramCompileIr,
    ) -> Self {
        let mut steps = Vec::new();

        steps.extend(
            dataset_api
                .semantic_artifacts
                .into_iter()
                .map(ShellExecutionStep::MaterializeDatasetArtifact),
        );

        steps.extend(
            dataset_api
                .fact_store_bindings
                .into_iter()
                .map(ShellExecutionStep::BuildFactStoreBinding),
        );

        steps.extend(
            dataset_api
                .knowledge_store_bindings
                .into_iter()
                .map(ShellExecutionStep::BuildKnowledgeStoreBinding),
        );

        steps.extend(
            soul.procedure_bindings
                .into_iter()
                .map(ShellExecutionStep::ExecuteProcedureBinding),
        );

        steps.extend(
            soul.pipeline_bindings
                .into_iter()
                .map(ShellExecutionStep::ExecutePipelineBinding),
        );

        steps.extend(
            soul.workflow
                .planning_steps
                .into_iter()
                .map(ShellExecutionStep::ExecuteWorkflowStep),
        );

        steps.extend(
            soul.workflow
                .feature_steps
                .into_iter()
                .map(ShellExecutionStep::ExecuteWorkflowStep),
        );

        steps.extend(
            soul.agential_reflection_bindings
                .into_iter()
                .map(ShellExecutionStep::ReflectAgentialFeature),
        );

        steps.extend(
            ir.opcodes
                .into_iter()
                .map(ShellExecutionStep::ExecuteOpcode),
        );

        Self {
            program_name: ir.program_name,
            selected_forms: ir.selected_forms,
            steps,
        }
    }
}

/// Thin compiler facade for ProgramSpec -> ProgramCompileIr.
#[derive(Debug, Clone, Default)]
pub struct ProgramCompiler;

impl ProgramCompiler {
    pub fn new() -> Self {
        Self
    }

    pub fn compile(&self, program: &ProgramSpec) -> Result<ProgramCompileIr, ProgramSpecError> {
        program.compile()
    }

    pub fn define_features(
        &self,
        program: &ProgramSpec,
    ) -> Result<ProgramFeatures, ProgramSpecError> {
        program.define_features()
    }
}

impl ProgramExecutionPlan {
    pub fn new(selected_forms: Vec<String>, patterns: Vec<String>) -> Self {
        Self {
            selected_forms,
            patterns,
        }
    }
}

/// Registry/executor for application forms.
#[derive(Debug, Clone, Default)]
pub struct ApplicationFormRegistry {
    forms: HashMap<String, ApplicationForm>,
    ordered_names: Vec<String>,
}

impl ApplicationFormRegistry {
    pub fn new(forms: Vec<ApplicationForm>) -> Result<Self, ProgramSpecError> {
        let mut registry = HashMap::with_capacity(forms.len());
        let mut ordered_names = Vec::with_capacity(forms.len());

        for form in forms {
            if form.has_form_db_refs() {
                for key in ApplicationForm::FORM_DB_PILLARS {
                    if !form
                        .specifications
                        .get(key)
                        .is_some_and(|id| !id.is_empty() && id.trim() == id)
                    {
                        return Err(ProgramSpecError::InvalidPillar(form.name, key));
                    }
                }
            }
            if registry.contains_key(&form.name) {
                return Err(ProgramSpecError::DuplicateApplicationForm(form.name));
            }
            ordered_names.push(form.name.clone());
            registry.insert(form.name.clone(), form);
        }

        Ok(Self {
            forms: registry,
            ordered_names,
        })
    }

    pub fn compile(
        &self,
        base_morph: &Morph,
        selected_forms: &[String],
    ) -> Result<ProgramExecutionPlan, ProgramSpecError> {
        let selected = self.select(selected_forms)?;
        let patterns = declared_patterns(base_morph, &selected)
            .map(|(_, pattern)| pattern.to_owned())
            .collect();
        Ok(ProgramExecutionPlan::new(
            selected.iter().map(|app| app.name.clone()).collect(),
            patterns,
        ))
    }

    fn select(&self, names: &[String]) -> Result<Vec<&ApplicationForm>, ProgramSpecError> {
        let names = if names.is_empty() {
            &self.ordered_names
        } else {
            names
        };
        let mut seen = HashSet::with_capacity(names.len());
        let mut selected = Vec::with_capacity(names.len());
        for name in names {
            if !seen.insert(name) {
                return Err(ProgramSpecError::DuplicateFormSelection(name.clone()));
            }
            selected.push(
                self.forms
                    .get(name)
                    .ok_or_else(|| ProgramSpecError::UnknownApplicationForm(name.clone()))?,
            );
        }
        Ok(selected)
    }
}

/// Keep the declaring Form and its local position until the caller explicitly
/// projects the flat opcode list.
fn declared_patterns<'a>(
    base: &'a Morph,
    selected: &'a [&'a ApplicationForm],
) -> impl Iterator<Item = (ProgramFeatureId, &'a str)> {
    let base_patterns = base
        .patterns
        .iter()
        .enumerate()
        .map(|(index, pattern)| (ProgramFeatureId::BasePattern { index }, pattern.as_str()));
    let app_patterns = selected.iter().flat_map(|app| {
        app.patterns
            .iter()
            .enumerate()
            .map(move |(index, pattern)| {
                (
                    ProgramFeatureId::ApplicationPattern {
                        name: app.name.clone(),
                        index,
                    },
                    pattern.as_str(),
                )
            })
    });
    base_patterns.chain(app_patterns)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProgramSpecError {
    EmptyLogicTarget,
    UnknownLogicTarget(String),
    AmbiguousLogicTarget(String),
    InvalidPillar(String, &'static str),
    DuplicateApplicationForm(String),
    UnknownApplicationForm(String),
    DuplicateFormSelection(String),
}

impl fmt::Display for ProgramSpecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyLogicTarget => write!(f, "form.logic must name an SDSL"),
            Self::UnknownLogicTarget(name) => {
                write!(f, "form.logic names an undeclared SDSL: {name}")
            }
            Self::AmbiguousLogicTarget(name) => {
                write!(f, "form.logic matches multiple SDSL declarations: {name}")
            }
            Self::InvalidPillar(name, key) => {
                write!(f, "invalid or missing FormDB reference {key} for {name}")
            }
            Self::DuplicateApplicationForm(name) => {
                write!(f, "duplicate application form registered: {name}")
            }
            Self::UnknownApplicationForm(name) => {
                write!(f, "unknown application form requested: {name}")
            }
            Self::DuplicateFormSelection(name) => {
                write!(f, "duplicate application form selected: {name}")
            }
        }
    }
}

impl Error for ProgramSpecError {}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_shape() -> FormShape {
        FormShape::new(
            Shape::default(),
            Context::new(vec![], vec![], "kernel".to_string(), vec![]),
            Morph::new(vec!["base.normalize".to_string()]),
        )
    }

    fn app_form(name: &str, pattern: &str) -> ApplicationForm {
        ApplicationForm::new(
            name.to_string(),
            "graph-ml".to_string(),
            vec![format!("feature.{name}")],
            vec![pattern.to_string()],
            HashMap::new(),
        )
    }

    #[test]
    fn organon_application_form_preserves_pureform_reciprocity() {
        let application_form = ApplicationForm::organon();
        assert_eq!(application_form.name, "organon");
        assert_eq!(application_form.domain, "organon-platform");
        assert_eq!(application_form.features, vec!["program"]);
        assert_eq!(
            application_form.patterns,
            vec![
                "graphframe.determine",
                "taskframe.constitute",
                "dataset.evidence",
                "form.return",
            ]
        );
        assert_eq!(
            application_form
                .specifications
                .get("graphframe")
                .map(String::as_str),
            Some("graphframe.execution-intent")
        );
        assert_eq!(
            application_form
                .specifications
                .get("taskframe")
                .map(String::as_str),
            Some("taskframe.workflow-constitution")
        );
        assert_eq!(
            application_form
                .specifications
                .get("dataset")
                .map(String::as_str),
            Some("dataset.evidence-return")
        );
        assert_eq!(
            application_form
                .specifications
                .get("return")
                .map(String::as_str),
            Some("eval-form.organic-unity")
        );

        let form = sample_shape();
        let principle = form.as_principle();
        let program = ProgramSpec::new(
            form,
            Specification::new("form.organon".to_string(), None, HashMap::new()),
            vec![],
            vec![application_form],
            vec!["organon".to_string()],
        );

        let plan = program
            .compile_execution_plan()
            .expect("Organon application plan should compile");
        assert_eq!(plan.selected_forms, vec!["organon"]);
        assert_eq!(
            plan.patterns,
            vec![
                "base.normalize",
                "graphframe.determine",
                "taskframe.constitute",
                "dataset.evidence",
                "form.return",
            ]
        );

        let envelope = program
            .given_forms(Some("graph://organon".to_string()))
            .expect("Organon GivenForm should compile")
            .into_iter()
            .next()
            .expect("Organon GivenForm should exist");
        assert_eq!(envelope.principle, principle);
        assert_eq!(envelope.principled_effect.application_form.name, "organon");
        assert_eq!(
            envelope.principled_effect.appearance.as_deref(),
            Some("graph://organon")
        );
    }

    #[test]
    fn compiles_selected_forms_in_order() {
        let program = ProgramSpec::new(
            sample_shape(),
            Specification::default(),
            vec![],
            vec![
                app_form("centrality", "algo.pagerank"),
                app_form("community", "algo.leiden"),
            ],
            vec!["community".to_string(), "centrality".to_string()],
        );

        let plan = program
            .compile_execution_plan()
            .expect("plan should compile");

        assert_eq!(plan.selected_forms, vec!["community", "centrality"]);
        assert_eq!(
            plan.patterns,
            vec!["base.normalize", "algo.leiden", "algo.pagerank"]
        );
    }

    #[test]
    fn compiles_all_forms_when_selection_empty() {
        let program = ProgramSpec::new(
            sample_shape(),
            Specification::default(),
            vec![],
            vec![app_form("a", "op.a"), app_form("b", "op.b")],
            vec![],
        );

        let plan = program
            .compile_execution_plan()
            .expect("plan should compile");
        assert_eq!(plan.selected_forms, vec!["a", "b"]);
        assert_eq!(plan.patterns, vec!["base.normalize", "op.a", "op.b"]);
    }

    #[test]
    fn errors_on_unknown_selected_form() {
        let program = ProgramSpec::new(
            sample_shape(),
            Specification::default(),
            vec![],
            vec![app_form("a", "op.a")],
            vec!["missing".to_string()],
        );

        let error = program
            .compile_execution_plan()
            .expect_err("missing form should fail");
        assert_eq!(
            error,
            ProgramSpecError::UnknownApplicationForm("missing".to_string())
        );
    }

    #[test]
    fn compiles_program_ir_for_compiler_boundary() {
        let program = ProgramSpec::new(
            sample_shape(),
            Specification::new("gdsl.analytics".to_string(), None, HashMap::new()),
            vec![],
            vec![app_form("centrality", "algo.pagerank")],
            vec!["centrality".to_string()],
        );

        let compiler = ProgramCompiler::new();
        let ir = compiler
            .compile(&program)
            .expect("compile ir should succeed");

        assert_eq!(ir.program_name, "gdsl.analytics");
        assert_eq!(ir.selected_forms, vec!["centrality"]);
        assert_eq!(ir.opcodes, vec!["base.normalize", "algo.pagerank"]);

        let plan = ir.into_execution_plan();
        assert_eq!(plan.patterns, vec!["base.normalize", "algo.pagerank"]);
    }

    #[test]
    fn defines_program_features_before_compiler_ir() {
        let program = ProgramSpec::new(
            sample_shape(),
            Specification::new("gdsl.analytics".to_string(), None, HashMap::new()),
            vec![],
            vec![app_form("centrality", "algo.pagerank")],
            vec!["centrality".to_string()],
        );

        let features = program
            .define_features()
            .expect("program features should be defined");

        assert_eq!(features.program_name, "gdsl.analytics");
        assert_eq!(features.selected_forms, vec!["centrality"]);
        assert_eq!(features.opcodes(), vec!["base.normalize", "algo.pagerank"]);
        assert!(features.features.iter().any(|feature| {
            feature.kind == ProgramFeatureKind::ApplicationForm && feature.value == "centrality"
        }));
        assert!(features.features.iter().any(|feature| {
            feature.kind == ProgramFeatureKind::SpecificationBinding
                && feature.value == "gdsl.analytics"
        }));
    }

    #[test]
    fn declarations_have_local_identities_and_bind_each_specification_in_order() {
        let mut program = ProgramSpec::from(sample_shape());
        program.form.context.dependencies = vec!["shared".into(), "shared".into()];
        program.form.context.conditions = vec!["shared".into()];
        program.application_forms = vec![
            app_form("first", "base.normalize"),
            app_form("second", "base.normalize"),
        ];
        program.gdsl.name = "shared".into();
        program.sdsl = vec![
            Specification::new("shared".into(), Some("1".into()), HashMap::new()),
            Specification::new("shared".into(), Some("2".into()), HashMap::new()),
        ];

        let features = program.define_features().unwrap();
        let ids = features
            .features
            .iter()
            .map(|feature| feature.id.as_ref().unwrap())
            .collect::<HashSet<_>>();
        assert_eq!(ids.len(), features.features.len());
        assert_eq!(features, program.define_features().unwrap());
        let bindings = features
            .features
            .iter()
            .filter_map(|feature| program.specification_binding(feature.id.as_ref().unwrap()))
            .collect::<Vec<_>>();
        assert_eq!(
            bindings,
            [&program.gdsl, &program.sdsl[0], &program.sdsl[1]]
        );
        assert_eq!(features.opcodes(), vec!["base.normalize"; 3]);
        assert_eq!(
            program.compile().unwrap().into_execution_plan(),
            program.compile_execution_plan().unwrap()
        );

        let mut reordered = program.clone();
        reordered.selected_forms = vec!["second".into()];
        reordered.application_forms[1].patterns[0] = "algo.wcc".into();
        let changed = reordered.define_features().unwrap();
        assert_eq!(
            features.operators().last().unwrap().id,
            changed.operators().last().unwrap().id
        );
    }

    #[test]
    fn compiler_ir_conforms_to_program_features() {
        let program = ProgramSpec::new(
            sample_shape(),
            Specification::new("gdsl.analytics".to_string(), None, HashMap::new()),
            vec![],
            vec![app_form("centrality", "algo.pagerank")],
            vec!["centrality".to_string()],
        );

        let compiler = ProgramCompiler::new();
        let features = compiler
            .define_features(&program)
            .expect("feature definition should succeed");
        let ir = ProgramCompileIr::from_features(features.clone());

        assert_eq!(ir.program_name, features.program_name);
        assert_eq!(ir.selected_forms, features.selected_forms);
        assert_eq!(ir.opcodes, features.opcodes());
    }

    #[test]
    fn compiles_kernel_dataset_api_for_agent_mediation() {
        let program = ProgramSpec::new(
            FormShape::new(
                Shape::default(),
                Context::new(
                    vec!["crate::dataset::nlp".to_string()],
                    vec![],
                    "kernel".to_string(),
                    vec!["dataset.semantic".to_string()],
                ),
                Morph::new(vec!["base.normalize".to_string()]),
            ),
            Specification::new("gdsl.analytics".to_string(), None, HashMap::new()),
            vec![],
            vec![app_form("centrality", "algo.pagerank")],
            vec!["centrality".to_string()],
        );

        let dataset_api = program
            .compile_kernel_dataset_api()
            .expect("kernel dataset api should compile");

        assert_eq!(dataset_api.program_name, "gdsl.analytics");
        assert_eq!(dataset_api.selected_forms, vec!["centrality"]);
        assert!(dataset_api
            .semantic_artifacts
            .iter()
            .any(|binding| binding.contains("application-form:centrality")));
        assert!(dataset_api
            .semantic_artifacts
            .iter()
            .any(|binding| binding.contains("operator-pattern:algo.pagerank")));
        assert!(dataset_api
            .fact_store_bindings
            .iter()
            .any(|binding| binding.contains("application-form:centrality")));
        assert!(dataset_api
            .knowledge_store_bindings
            .iter()
            .any(|binding| binding.contains("import:crate::dataset::nlp")));
        assert!(dataset_api
            .knowledge_store_bindings
            .iter()
            .any(|binding| binding.contains("specification-binding:gdsl.analytics")));
    }

    #[test]
    fn compiles_shell_execution_plan_with_dataset_and_store_staging() {
        let program = ProgramSpec::new(
            FormShape::new(
                Shape::default(),
                Context::new(
                    vec!["crate::dataset::nlp".to_string()],
                    vec![],
                    "kernel".to_string(),
                    vec!["dataset.semantic".to_string()],
                ),
                Morph::new(vec!["base.normalize".to_string()]),
            ),
            Specification::new("gdsl.analytics".to_string(), None, HashMap::new()),
            vec![],
            vec![app_form("centrality", "algo.pagerank")],
            vec!["centrality".to_string()],
        );

        let shell_plan = program
            .compile_shell_execution_plan()
            .expect("shell execution plan should compile");

        assert_eq!(shell_plan.program_name, "gdsl.analytics");
        assert_eq!(shell_plan.selected_forms, vec!["centrality"]);
        assert!(matches!(
            shell_plan.steps.first(),
            Some(ShellExecutionStep::MaterializeDatasetArtifact(_))
        ));
        assert!(shell_plan
            .steps
            .iter()
            .any(|step| matches!(step, ShellExecutionStep::BuildFactStoreBinding(_))));
        assert!(shell_plan
            .steps
            .iter()
            .any(|step| matches!(step, ShellExecutionStep::BuildKnowledgeStoreBinding(_))));
        assert!(shell_plan
            .steps
            .iter()
            .any(|step| matches!(step, ShellExecutionStep::ExecutePipelineBinding(_))));
        assert!(shell_plan
            .steps
            .iter()
            .any(|step| matches!(step, ShellExecutionStep::ExecuteWorkflowStep(_))));
        assert!(matches!(
            shell_plan.steps.last(),
            Some(ShellExecutionStep::ExecuteOpcode(opcode)) if opcode == "algo.pagerank"
        ));
    }

    #[test]
    fn compiles_feature_soul_for_dataframe_workflow_and_reflection() {
        let program = ProgramSpec::new(
            FormShape::new(
                Shape::default(),
                Context::new(
                    vec!["crate::dataset::nlp".to_string()],
                    vec![],
                    "kernel".to_string(),
                    vec!["dataset.semantic".to_string()],
                ),
                Morph::new(vec!["base.normalize".to_string()]),
            ),
            Specification::new("gdsl.analytics".to_string(), None, HashMap::new()),
            vec![],
            vec![app_form("centrality", "algo.pagerank")],
            vec!["centrality".to_string()],
        );

        let soul = program
            .compile_feature_soul()
            .expect("feature soul should compile");

        assert_eq!(soul.program_name, "gdsl.analytics");
        assert!(soul
            .dataframe
            .entities
            .iter()
            .any(|binding| binding.contains("application-form:centrality")));
        assert!(soul
            .dataframe
            .attributes
            .iter()
            .any(|binding| binding.contains("condition:dataset.semantic")));
        assert!(soul
            .dataframe
            .relations
            .iter()
            .any(|binding| binding.contains("operator-pattern:algo.pagerank")));
        assert!(soul
            .pipeline_bindings
            .iter()
            .any(|binding| binding.contains("operator-pattern:base.normalize")));
        assert!(soul
            .workflow
            .planning_steps
            .iter()
            .any(|binding| binding.contains("condition:dataset.semantic")));
    }

    #[test]
    fn specification_embedding_round_trips_through_attributes() {
        let mut attributes = HashMap::new();
        attributes.insert("other".to_string(), "keep".to_string());

        let spec = Specification::new(
            "logic.core".to_string(),
            Some("0.1.0".to_string()),
            attributes,
        )
        .with_embedding(&SpecificationEmbedding {
            kind: SpecificationKind::Gdsl,
            schema_ref: Some("@organon/logic/src/schema/index.ts".to_string()),
            cypher_fact_graph: Some("fact_store".to_string()),
            cypher_knowledge_graph: Some("knowledge_store".to_string()),
            cypher_labels: vec!["FormNode".to_string(), "DatasetNode".to_string()],
            cypher_relationship_types: vec!["MAPS_TO".to_string(), "SPEC_OF".to_string()],
            engine: Some("formdb".to_string()),
            client_sdk: Some("rustscript-polars-client-sdk".to_string()),
            interop_surface: Some("ts-json/mcp".to_string()),
            human_in_loop: true,
        });

        let embedding = spec.embedding();
        assert_eq!(embedding.kind, SpecificationKind::Gdsl);
        assert_eq!(
            embedding.schema_ref,
            Some("@organon/logic/src/schema/index.ts".to_string())
        );
        assert_eq!(embedding.cypher_fact_graph, Some("fact_store".to_string()));
        assert_eq!(
            embedding.cypher_knowledge_graph,
            Some("knowledge_store".to_string())
        );
        assert_eq!(
            embedding.cypher_labels,
            vec!["FormNode".to_string(), "DatasetNode".to_string()]
        );
        assert_eq!(
            embedding.cypher_relationship_types,
            vec!["MAPS_TO".to_string(), "SPEC_OF".to_string()]
        );
        assert_eq!(embedding.engine, Some("formdb".to_string()));
        assert_eq!(
            embedding.client_sdk,
            Some("rustscript-polars-client-sdk".to_string())
        );
        assert_eq!(embedding.interop_surface, Some("ts-json/mcp".to_string()));
        assert!(embedding.human_in_loop);
        assert_eq!(spec.attributes.get("other"), Some(&"keep".to_string()));
    }

    #[test]
    fn given_form_envelope_has_principle_and_principled_effect() {
        let program = ProgramSpec::new(
            sample_shape(),
            Specification::new("gdsl.analytics".to_string(), None, HashMap::new()),
            vec![],
            vec![app_form("centrality", "algo.pagerank")],
            vec!["centrality".to_string()],
        );

        let given_forms = program
            .given_forms(Some("dataset://appearance/main".to_string()))
            .expect("given forms should compile");

        assert_eq!(
            GivenFormEnvelope::stage_order()[0],
            GivenFormStage::GdslPrinciple
        );
        assert_eq!(
            GivenFormEnvelope::stage_order()[1],
            GivenFormStage::SdslPrincipledEffect
        );
        assert_eq!(GivenFormEnvelope::stage_order()[2], GivenFormStage::Eval);

        assert_eq!(given_forms.len(), 1);
        assert_eq!(
            given_forms[0].principled_effect.application_form.name,
            "centrality"
        );
        assert_eq!(
            given_forms[0].principled_effect.appearance,
            Some("dataset://appearance/main".to_string())
        );
        assert_eq!(
            given_forms[0].principle.morph.patterns,
            vec!["base.normalize".to_string()]
        );
    }

    #[test]
    fn perfected_given_form_has_seven_layers() {
        let program = ProgramSpec::new(
            sample_shape(),
            Specification::new("gdsl.analytics".to_string(), None, HashMap::new()),
            vec![],
            vec![app_form("centrality", "algo.pagerank")],
            vec!["centrality".to_string()],
        );

        let envelope = program
            .given_forms(Some("dataset://appearance/main".to_string()))
            .expect("given forms should compile")
            .into_iter()
            .next()
            .expect("at least one given form envelope expected");

        let perfected = envelope.into_perfected();
        let layers = PerfectedGivenForm::layers();

        assert_eq!(layers.len(), 7);
        assert_eq!(layers[0], PerfectedGivenFormLayer::PrincipleShape);
        assert_eq!(layers[1], PerfectedGivenFormLayer::PrincipleContext);
        assert_eq!(layers[2], PerfectedGivenFormLayer::PrincipleMorph);
        assert_eq!(layers[3], PerfectedGivenFormLayer::EffectEntity);
        assert_eq!(layers[4], PerfectedGivenFormLayer::EffectProperty);
        assert_eq!(layers[5], PerfectedGivenFormLayer::EffectAspect);
        assert_eq!(layers[6], PerfectedGivenFormLayer::EvaluationMonadic);

        assert_eq!(perfected.entity, "entity::centrality");
        assert_eq!(perfected.property, "property::centrality");
        assert_eq!(perfected.aspect, "aspect::dataset://appearance/main");
    }

    #[test]
    fn pure_form_principle_round_trips_to_form_shape() {
        let principle = PureFormPrinciple::new(
            Shape::new(
                vec!["a".to_string()],
                vec![],
                HashMap::new(),
                HashMap::new(),
            ),
            Context::new(vec!["dep".to_string()], vec![], "kriya".to_string(), vec![]),
            Morph::new(vec!["op.project".to_string()]),
        );

        let form_shape = FormShape::from_principle(principle.clone());
        let roundtrip = form_shape.as_principle();

        assert_eq!(roundtrip, principle);
    }

    #[test]
    fn pure_form_principle_and_form_shape_from_impls_match() {
        let form_shape = sample_shape();
        let principle: PureFormPrinciple = form_shape.clone().into();
        let remanifested: FormShape = principle.into();

        assert_eq!(remanifested, form_shape);
    }
}
