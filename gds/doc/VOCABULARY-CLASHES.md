# Vocabulary clashes

One word, more than one meaning, across the Rust Kernel, the TS Agent, NLTK and ALE. Found while building and reading, 2026-11-12 and 13.
Facts only, with where each is defined. Say which meaning you intend when a shared record or a doc uses any of these.

| Word | Meanings |
|---|---|
| **Signature** | (a) ALE / typed feature logic: which features a sort may have, and `cons` constraints (`core/signature.rs`, Rust, shared substrate). (b) TS `Entity.signature`: the entity's operational interface, "for-another" (`logic/src/schema/entity.ts`). (c) TS `SignatureSchema`: a digital signature (issuer, algorithm, `signature`) (`logic/src/schema/signature.ts`). |
| **Model** | (a) Rust Dataset: the Form side, `ModelSpec`, `MeaningSchema`, the Persistent Model. (b) TS: the empirical data layer (Prisma/Postgres), as opposed to Form (`logic/doc/FORMDB-ARCHITECTURE.md`). (c) NLTK: a first-order model, a domain plus a `Valuation` (`ml/nlp/sem/evaluate.rs`). |
| **Form** | (a) The Model's Form: a `MeaningSchema` over a Taxonomy. (b) Rust kernel `form/`: Pure Form, `FormShape`, `ProgramSpec`, the Form VM. (c) TS: `FormShape` / `FormEntity`, Rational structure in FormDB. (d) `LayerForm`: the Form of an annotation layer. |
| **Plan** | (a) `dataset::plan::Plan`: our steps over a source (mf). (b) `GDSPlan`: the lowered Polars plan (bf). (c) `ProgramExecutionPlan`, `ShellExecutionPlan`, `TaskWorkflow`: execution plans of the Form Server and Shell. |
| **Feature** | (a) `dataset::feature::Feature`: an additive named expression (mf). (b) `ProgramFeature`: an epistemic declaration of a Program (Form Server). (c) ALE / `FeatStruct`: an attribute (feature) of a typed feature structure. |
| **Mark** | In the current design discussion, a Term or Name grounded by Reflection and borne by a Dharma. Older Kernel APIs also call a `FeatStruct` a mark; that structural content is only part of what the Term may represent. `ProgramFeatureKind::Mark` is a separate GDSL use. |
| **Entity** | (a) The TS pillar: a manifest thing with a `formId` (a handle; holds no empirical record). (b) An NLP entity mention: an annotation span in a layer such as `ner`. |
| **Frame** | (a) Polars frames (`GDSDataFrame`, `GDSLazyFrame`). (b) Subject Frames `bf`, `mf`, `lf` (the Dataset). (c) Object Frames: GraphFrame, TaskFrame (the Form Server). (d) `.frame/`, the folder. |
| **Valuation** | (a) NLTK `Valuation`: a symbol table of denotations. (b) Our `LayerValuation` / `RealizedMeanings`: what a layer or the data realizes under a Form (Box 3). Related, not identical. |
| **Concept** | (a) `ProgramFeatureKind::Concept`. (b) The Concept of a Frame: the deferred, revisable triad (jnana), against the Idea (vijnana). (c) A Concept frame (`frames.rs`) as a member of a triad. |
| **Proof / Judgment** | `Replay` and `ProofTrace` (consequence), `ConceptJudgment` (Concept Bus: Admitted or Refused), `ProgramFeatureKind::Judgment` (a GDSL statement), the Kernel's verdicts (refusals with grounds). |
| **Kernel** | `gds` as the Rust Determinative Logic; also the Form VM's "kernel" operator set. |

Avoid, at this time: the word "master" for frames (use "root").

## Form, Essence, Schema, Mark: one referent each (open, 2026-11-13)

Not settled; recorded so that each word has one place to point to while the author decides. The 2026-11-15 preparation rename below supersedes the older code names in this table.

| Word | What the code calls it today | The author's statement (own words) | Status |
|---|---|---|---|
| **Essence** | `ModelEssence` (`plan/prep.rs`): the seed and each Feature's mark unified in turn (`accumulated`). | "Essence is the Marks"; "Essence determines what it means to be". "Essence is higher than Form." | Code agrees on the Marks. |
| **Schema** | `MeaningSchema` (`model/appropriateness.rs`): the attributes and the meanings each may hold, over a Taxonomy. Its doc comments call it "the Form". | "what it means to be ... ie Schema", on the Essence side. | **Unresolved: which word names `MeaningSchema`.** |
| **Form determination** | `Modality` (`Necessary`, `Contingent`, `Possible`, `Impossible`) of each Feature, and admission (`admits`, `check`, a refusal with a ground) of rows, tags and Features. | "involved in whether something Comes into Existence or not. It is an Essential Predicate"; "Form is really a carrier of Process which is Necessity". | Code: only the first two modalities execute. |
| **Mark** | `JudgmentInput.structure` is an optional `FeatStruct`; `Feature.name()` is the current Feature address. Other APIs still use `mark` for a `FeatStruct`. | A Mark is a Term of a Dharma; Reflection establishes its representation. | **Open:** the Kernel has not yet modeled that reflective assignment. The structural input is not the complete representation. |

The preparation path now calls its input `JudgmentInput` and its result `PreparedFeature`. These names describe a processing stage; they do not define Dharma or Mark. The previous `FeatureMark.mark` field is now `JudgmentInput.structure` so its type does not claim to be the Mark.

The Form's `Compatibility` verdicts (`Identical`, `Conservative`, `Widening`, `Breaking`) judge a *revision* of a Schema; they are not the existence predicate.
