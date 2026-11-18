# ADR: Frame Components as Object Containers

- Date: 2026-11-17
- Status: Adopted as an ownership boundary; a general object language and multiple inheritance remain design work.
- Layer: Kernel, with Logic giving the criteria for valid relations among objects.
- Target: conceptual validity and rationale coherence, subject to empirical adequacy in saved Frame stages.
- Related: [current Frame schema map](FRAME-SCHEMA-MAP.md), [Frame levels and Feature algebra](ADR-2026-11-12-FRAME-LEVELS-AND-FEATURE-ALGEBRA.md), and [Concept Bus](ADR-2026-11-16-IN-FOR-INFORM-CONCEPT-BUS.md).

## Decision

A Frame is the Begin:End container of a triad. Each member of that triad is a **Pipeline Component**: it has a determinate role in the pipeline and contains or governs the objects handled at that position. "Component" below always means Pipeline Component. The three Components define the Frame. Together, the root Frame system is the **object execution environment**: a pipeline takes up objects through Components, applies their domain operations and judgments, and carries the resulting state into the next Frame stage. The Component is the unit the Frame saves and reconstructs. Its objects may have their own identities, relations, and rules; the Frame protocol does not prescribe one universal object representation.

The Component's `frames.rs` implements `ConceptDriver` for its persisted representation. The driver declares table schemas, converts the Component's state to named frames, reconstructs it, and refuses malformed or contradictory state with a ground. `ConceptDriver` is therefore the Component's Frame boundary. The pipeline does not build the Concepts that define objects; it executes determinate objects under Component rules. The name *Concept* designates a role in the Frame protocol, not a separate Rust `Concept` type between Component and object.

The established triads remain `<DataFrame, LazyFrame, Plan>`, `<Model, Feature, Plan>`, and `<Corpus, Language, Logic>`. Their members are Components in this architectural sense, even where an existing Rust type is a wrapper or a collection rather than a type named `Component`. `Language` contains a `Vec<LanguageModule>`, the target of language compilation; it retains proposed modules, including those Logic later refuses. `Logic` contains admitted modules and their dependency relations. `Feature` is an executable value of operations; Plan controls its admission and lowering. These distinctions prevent a container's name from silently granting validity to everything it holds.

`component.rs` is the preferred home for a Component value when it needs a distinct module. Its admission, inference, or execution rules may live in `system.rs` or another domain module; `frames.rs` remains the authority for persisted schemas. File placement expresses ownership but is not itself a new runtime trait or storage format. `feature/component.rs`, `plan/component.rs`, `corpus/component.rs`, `language/component.rs`, and `logic/component.rs` define their respective values; `logic/system.rs` defines Logic admission and its grounds.

The six MetaFrame and LogicFrame members are the immediate Pipeline Component set: Model, Feature, Plan, Corpus, Language, and Logic. Five currently have `component.rs` modules. Model has no single concrete Component value yet: `model/core.rs` defines `ModelSpec`, `model/runtime.rs` defines the executable `Model` trait, `plan/prep.rs` defines prepared `ModelEssence`, and `meta_frame/frame.rs` defines `PersistentModel` for stage return. `model/frames.rs` persists the Model stage through `ModelFrames`. Renaming `model/core.rs` alone would not resolve this split; see the [Model Component cleanup plan](MODEL-COMPONENT-CLEANUP-PLAN.md). The BaseFrame's present DataFrame-facing role remains a separate question for the planned KnowledgeBase work.

## Object language direction

This layering gives a place to develop an object language with more than one source of inherited determination: a Component can hold objects and their relations, while its domain rules decide which inherited properties or operations are valid. A C++-style multiple inheritance mechanism is **not** implied by the Frame hierarchy. Before implementing one, specify object identity, inheritance edges, lookup precedence, ambiguity, conflict resolution, and how a rejected or revised determination remains inspectable. Different Components may need different answers. The existing `core::graph::Graph`, taxonomy, and `FeatStruct` are authorities to examine before adding another graph or feature-structure engine.

## Invariants

- **Empirical adequacy:** a persisted Component must round-trip through its declared `ConceptDriver` frames, and data-facing object claims must cite inspectable evidence.
- **Reflexive consistency:** the Component's admitted objects, refusals, and grounds must agree with what its driver reconstructs; an object proposal is not already a valid judgment.
- **Dialectical mediation:** conflicting inherited determinations require an explicit rule and a recorded ground. Revision can change the next Frame stage without erasing the prior determination.

This decision makes the ownership boundary official. It does not assert that every triad member already has a `component.rs`, that every domain object is serialized independently, or that multiple inheritance is implemented.
