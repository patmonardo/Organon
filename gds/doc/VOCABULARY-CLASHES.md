# Vocabulary clashes

One word, more than one meaning, across the Rust Kernel, the TS Agent, NLTK and ALE. Found while building and reading, 2026-11-12 and 13.
Facts only, with where each is defined. Say which meaning you intend when a shared record or a doc uses any of these.

| Word | Meanings |
|---|---|
| **Signature** | (a) ALE / typed feature logic: which features a sort may have, and `cons` constraints (`language/signature.rs`, Rust, Form side). (b) TS `Entity.signature`: the entity's operational interface, "for-another" (`logic/src/schema/entity.ts`). (c) TS `SignatureSchema`: a digital signature (issuer, algorithm, `signature`) (`logic/src/schema/signature.ts`). |
| **Model** | (a) Rust Dataset: the Form side, `ModelSpec`, `MeaningSchema`, the Persistent Model. (b) TS: the empirical data layer (Prisma/Postgres), as opposed to Form (`logic/doc/FORMDB-ARCHITECTURE.md`). (c) NLTK: a first-order model, a domain plus a `Valuation` (`ml/nlp/sem/evaluate.rs`). |
| **Form** | (a) The Model's Form: a `MeaningSchema` over a Taxonomy. (b) Rust kernel `form/`: Pure Form, `FormShape`, `ProgramSpec`, the Form VM. (c) TS: `FormShape` / `FormEntity`, Rational structure in FormDB. (d) `LayerForm`: the Form of an annotation layer. |
| **Plan** | (a) `dataset::plan::Plan`: our steps over a source (mf). (b) `GDSPlan`: the lowered Polars plan (bf). (c) `ProgramExecutionPlan`, `ShellExecutionPlan`, `TaskWorkflow`: execution plans of the Form Server and Shell. |
| **Feature** | (a) `dataset::feature::Feature`: an additive named expression (mf). (b) `ProgramFeature`: an epistemic declaration of a Program (Form Server). (c) ALE / `FeatStruct`: an attribute (feature) of a typed feature structure. |
| **Mark** | (a) A `FeatStruct` carried by a `FeatureMark` (mf). (b) `ProgramFeatureKind::Mark`: a named typed quality in GDSL. |
| **Entity** | (a) The TS pillar: a manifest thing with a `formId` (a handle; holds no empirical record). (b) An NLP entity mention: an annotation span in a layer such as `ner`. |
| **Frame** | (a) Polars frames (`GDSDataFrame`, `GDSLazyFrame`). (b) Subject Frames `bf`, `mf`, `lf` (the Dataset). (c) Object Frames: GraphFrame, TaskFrame (the Form Server). (d) `.frame/`, the folder. |
| **Valuation** | (a) NLTK `Valuation`: a symbol table of denotations. (b) Our `LayerValuation` / `RealizedMeanings`: what a layer or the data realizes under a Form (Box 3). Related, not identical. |
| **Concept** | (a) `ProgramFeatureKind::Concept`. (b) The Concept of a Frame: the deferred, revisable triad (jnana), against the Idea (vijnana). (c) A Concept frame (`frames.rs`) as a member of a triad. |
| **Proof / Judgment** | `Replay` and `ProofTrace` (consequence), `ConceptJudgment` (Concept Bus: Admitted or Refused), `ProgramFeatureKind::Judgment` (a GDSL statement), the Kernel's verdicts (refusals with grounds). |
| **Kernel** | `gds` as the Rust Determinative Logic; also the Form VM's "kernel" operator set. |

Avoid, at this time: the word "master" for frames (use "root").
