# ADR: Frame Components as Object Containers

- Date: 2026-11-17
- Status: Adopted ownership boundary. The two Relative Dialectical Squares and developing Reality architecture are consolidated in [Reality and the Two Truth Pipeline](REALITY-ABSOLUTE-PIPELINE-DESIGN.md), 2026-11-18; implementation is deferred.
- Layer: Kernel persistence protocol; Logic supplies conceptual criteria. The encompassing Absolute Pipeline is a Reality-level architectural posit.
- Target: conceptual validity and rationale coherence, subject to empirical adequacy in saved Frame stages.
- Related: [current Frame schema map](FRAME-SCHEMA-MAP.md), [Frame levels and Feature algebra](ADR-2026-11-12-FRAME-LEVELS-AND-FEATURE-ALGEBRA.md), and [Concept Bus](ADR-2026-11-16-IN-FOR-INFORM-CONCEPT-BUS.md).

## Decision

A Frame is the Begin:End container of a triad. Each member of that triad is a **Pipeline Component**: it has a determinate role in the pipeline and contains or governs the objects handled at that position. "Component" below always means Pipeline Component. The three Components define the Frame. Together, the root Frame system is the **object execution environment**: a pipeline takes up objects through Components, applies their domain operations and judgments, and carries the resulting state into the next Frame stage. The Component is the unit the Frame saves and reconstructs. Its objects may have their own identities, relations, and rules; the Frame protocol does not prescribe one universal object representation.

Each Component has responsibility for the **Concept** determining its object system and the Object Frames representing it. The working philosophical articulation is Being–Essence–Concept: Concept as the third moment sublates Being and Essence, while the concrete Concept names the whole movement. This does not yet establish a third platform containment level beneath each Component. The Component's `frames.rs` implements `ConceptDriver` for its persisted representation. The driver declares table schemas, converts the Component's state to named frames, reconstructs it, and refuses malformed or contradictory state with a ground. Architecturally, `ConceptDriver` is the driver of that Component's Concept, with responsibility for preserving its determinations at the persistence boundary. The current Rust trait exposes schemas, conversion, validation, and fingerprints. It does not implement the shared Being–Essence–Concept dimension or require a separate Rust `Concept` value.

The established triads remain `<DataFrame, LazyFrame, Plan>`, `<Model, Feature, Plan>`, and `<Corpus, Language, Logic>`. Their members are Components in this architectural sense, even where an existing Rust type is a wrapper or a collection rather than a type named `Component`. `Language` contains a `Vec<LanguageModule>`, the target of language compilation; it retains proposed modules, including those Logic later refuses. `Logic` contains admitted modules and their dependency relations. `Feature` is an executable value of operations; Plan controls its admission and lowering. These distinctions prevent a container's name from silently granting validity to everything it holds.

`component.rs` is the preferred home for a Component value when it needs a distinct module. Its admission, inference, or execution rules may live in `system.rs` or another domain module; `frames.rs` remains the authority for persisted schemas. File placement expresses ownership but is not itself a new runtime trait or storage format. `feature/component.rs`, `plan/component.rs`, `corpus/component.rs`, `language/component.rs`, and `logic/component.rs` define their respective values; `logic/system.rs` defines Logic admission and its grounds.

The six MetaFrame and LogicFrame members are Model, Feature, Plan, Corpus,
Language, and Logic. The concrete [Model Component](../src/collections/dataset/model/component.rs)
holds the Model state carried forward from a stage and defines its Form
subgraph. `ModelFrames` persists and reconstructs that state with the stage's
seed evidence. `ModelSpec` describes the Model, `ModelEssence` holds prepared
Feature judgments, and `model::Model` names the concrete Component.
[LanguageModule](../src/collections/dataset/language/module.rs) records language
products and their provenance.
See the [Model Component cleanup plan](MODEL-COMPONENT-CLEANUP-PLAN.md).

In the working Dataset design, each Component determines a subgraph as its
Mark. The Universal Graph supplies Node, Link, and Path objects. A Component
determines how those objects are held together in its Mark. The Model's Form
view is a concrete place to study this relation. Its current IDs are scoped
to one Model view.

## Pipeline Frames and Persisted Object Frames

The word **Frame** has two distinct uses in this architecture:

| Term | Responsibility |
| --- | --- |
| **Pipeline Frame** | A root Begin:End container, such as MetaFrame or LogicFrame, that manages and relates its three Pipeline Components through a stage. |
| **Pipeline Component** | One member of the root triad. It owns domain operations and judgments, together with the representation of its objects in a Component-defined collection of persisted tables. |
| **Concept** | Determines the Component's object system, including meaning, relations, and valid reconstruction. Its Being–Essence–Concept articulation remains architectural work, rather than an additional implemented container. |
| **Persisted Object Frame** | A named Polars table representing Component state. It participates in object persistence and reconstruction; it has no independent pipeline stage lifecycle. |

The established containment hierarchy is **Pipeline Frame → three Components → each Component's Object Frames**. The Concept determines the object system; it is not yet a separate containment level. A Component's collection of persisted tables can have an arbitrary size. The actual names, schemas, and required tables are declared by that Component's driver.

The root Pipeline Frames and their Components are:

| Pipeline Frame | Three Components |
| --- | --- |
| BaseFrame (`bf`) | `<GDSDataFrame, GDSLazyFrame, GDSPlan>` |
| MetaFrame (`mf`) | `<Model, Feature, Plan>` |
| LogicFrame (`lf`) | `<Corpus, Language, Logic>` |

In this persistence vocabulary, **Persisted Objects** are the Component state represented by those Polars tables. There is no required one-object-to-one-table correspondence: an object can span several tables, and a table can contain rows for many objects. A Component's `frames.rs` is its **object persistence adapter**: it declares and constructs the tables, then reconstructs and validates state from them. The root Pipeline Frame retains the stage relationship; `FrameFolder` performs the physical writes and reads.

For example, Language belongs to LogicFrame, while Language's `modules`, `selection`, `ports`, `sorts`, `counts`, and `lexicon` are Persisted Object Frames. These tables preserve Language state, including its Corpus grounding in `selection`. They do not run a Language pipeline. `LanguageFrames` names the persistence adapter and its reconstructable state, rather than another root Pipeline Frame. The same distinction applies to `ModelFrames`, `FeatureFrames`, and `LogicFrames`.

Use **Pipeline Frame** when discussing execution stages, **Component** when discussing domain responsibility, **Concept** for the determination of the Component's object system, and **Persisted Object Frame** or **Polars table** when discussing saved object representation. A name ending in `Frame` or `Frames` alone does not establish a pipeline role. This decision extends the architectural account of the existing persistence boundary; it does not introduce another runtime type or change the persistence format.

## Two Dialectical Cubes and the Absolute Pipeline

The current design sketch is [Reality and the Two Truth Pipeline](REALITY-ABSOLUTE-PIPELINE-DESIGN.md). It names Kernel–Reality–Agent the **Two Truth Pipeline**: the two extremes and their mediation. It distinguishes that relation from Being–Essence–Concept, the root spheres of Logic articulating Judgment itself. Kernel and Agent attach as species of Truth, exercised through Determinative and Reflective judgment. The near-term scope is two 3 × 3 Relative Dialectical Squares. Their shared Being–Essence–Concept articulation gives the longer-term image of two 3³ cubes. No mocks are needed at this stage; revisiting Agent TypeScript is the next practical work. The relation between species of Truth and species of Judgment remains design work.

The latest working sketch also proposes Kernel–Reality–Agent :: BF–MF–LF and a common `reality/frame.rs` definition, with Reality generating virtual Being–Essence–Concept protocols shared by both cubes. Their definitions and relation to the existing triads remain open. The Agent already carries Hegel-derived Dialectic IR through command payloads and result events. Extending that mechanism into common Reality protocols remains design work; no claim about protocol size or simplicity is retained.

The current Kernel containment remains Frame → Component → Object Frames. RealityFrame, Absolute Knowing, the Pulse, and the proc-macro direction introduce no additional implemented containment level or persistence schema. The design document records their open realization and the primitive-value and zero-copy requirements.

## Object language direction

This layering gives a place to develop an object language with more than one source of inherited determination: a Component can hold objects and their relations, while its domain rules decide which inherited properties or operations are valid. A C++-style multiple inheritance mechanism is **not** implied by the Frame hierarchy. Before implementing one, specify object identity, inheritance edges, lookup precedence, ambiguity, conflict resolution, and how a rejected or revised determination remains inspectable. Different Components may need different answers. The existing `core::graph::Graph`, taxonomy, and `FeatStruct` are authorities to examine before adding another graph or feature-structure engine.

## Invariants

- **Empirical adequacy:** a persisted Component must round-trip through its declared `ConceptDriver` frames, and data-facing object claims must cite inspectable evidence.
- **Reflexive consistency:** the Component's admitted objects, refusals, and grounds must agree with what its driver reconstructs; an object proposal is not already a valid judgment.
- **Dialectical mediation:** conflicting inherited determinations require an explicit rule and a recorded ground. Revision can change the next Frame stage without erasing the prior determination.

This decision makes the ownership boundary official. It does not assert that every triad member already has a `component.rs`, that every domain object is serialized independently, or that multiple inheritance is implemented.
