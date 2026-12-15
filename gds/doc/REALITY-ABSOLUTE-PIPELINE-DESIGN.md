# Reality and the Two Truth Pipeline

Date: 2026-11-18. Status: near-term scope is two 3 × 3 Relative Dialectical Squares. Reality protocol implementation is deferred; no mocks are needed at this stage.

Layer: Logic rationale spanning the Kernel and Agent, with Reality naming the common architectural whole. Targets: conceptual validity and rationale coherence, with empirical adequacy required of any implementation.

## The insight to retain

**Kernel–Reality–Agent is the Two Truth Pipeline. Kernel and Agent are its two extremes; Reality is their mediation. The Absolute Pipeline belongs to Reality as the architectural whole. Logic articulates Being–Essence–Concept, the root spheres through which judgment becomes intelligible.**

The Kernel exercises Determinative judgment; the Agent exercises Reflective judgment. The working relation is **Determinative : Reflective :: Judgment**: two species of one Power of Judgment. This is the project's philosophical architecture. The correspondence is to be developed and demonstrated through concrete judgments.

**Kernel and Agent attach to Reality as species of Truth.** Their respective activities are Determinative and Reflective judgment. Species of Truth states the architectural standing of the extremes; species of Judgment states their activity. The relation between those formulations remains to be developed. Being–Essence–Concept is a shared logical movement present within both Truths. The `reality` package is intended to implement their Two Truth Pipeline.

Two triads must remain distinct:

| Articulation | Meaning |
| --- | --- |
| Kernel – Reality – Agent | The Two Truth Pipeline: the two extremes and their mediation. Reality has a responsibility beyond forwarding bytes. |
| Being – Essence – Concept | The root spheres of Logic, articulating Judgment itself. These are shared across the two powers. |

There is no established assignment of Being to Kernel, Essence to Reality, and Concept to Agent. The two triads have different roles. Likewise, **Concept** can name the third sphere, which sublates Being and Essence, or the concrete unity of the whole movement; that double use must be made explicit.

## Naming: Reality, the crate, and the existing pipe

**Reality** is the architectural name of the mediation in Kernel–Reality–Agent. It also names the encompassing whole to which this relation belongs. Those uses must be distinguished by context. **Two Truth Pipeline** names the reciprocal relation of the Determinative and Reflective powers through Reality.

| Name | Scope |
| --- | --- |
| **Reality** | The architectural mediation and, in the encompassing sense, the whole Absolute Pipeline. |
| Rust **`reality`** crate | A concrete package that currently contains proc-macro placeholders. Its intended implementation remains future work. |
| TypeScript **`RealityPipe`** | An existing in-process event-pipe API. Its source name remains unchanged by this design terminology. |

The architecture uses **Reality** in the middle position, replacing the earlier architectural label RealityPipe. The existing pipe may participate in its realization; the crate name and API name do not determine the architectural namespace. This document changes terminology, not Rust or TypeScript public symbols.

## Shared Frame definition: the latest working shape

The proposed correspondence is **Kernel–Reality–Agent :: BF–MF–LF**:

| Two Truth Pipeline position | Corresponding Frame position |
| --- | --- |
| Kernel | BF |
| Reality | MF |
| Agent | LF |

This is an architectural correspondence to develop, not an identification of the existing Rust types. What the Frames of the Two Truths represent remains an open question.

Kernel, Reality, and Agent are to share a common **`reality/frame.rs`** definition. That name records the proposed shared module responsibility; it is not an existing source path or a decision about how a proc-macro crate exports runtime types. The common Frame definition should express the shared organization rather than give each side an independently invented Frame protocol.

**Reality is intended to generate virtual Being–Essence–Concept protocols shared by both cubes.** What these protocols are remains undefined. They are subtle virtual protocols of Hegel's Logic in the project's proposed realization; no assumption about their size or simplicity is made. Their relation to the existing Kernel Component triads and the precise coordinates of the cubes remains open. Their status as virtual protocols does not yet determine their Rust types, persistence, or runtime organization.

**Existing Agent precedent:** the Reflection Engine already engages Hegel-derived logical content through Dialectic IR, command payloads, and resulting Dialectical Events. “Consults Hegel” names an existing architectural pattern whose extension into shared Reality protocols remains design work. The precise mechanics are documented below; a shared Kernel–Reality–Agent implementation and the philosophical adequacy of the representation remain open.

## The Agent mechanism already present

The proposal builds on the existing Agent Reflection Engine:

1. [`DialecticIR`](../../logic/src/schema/dialectic.ts) represents dialectical states with moments, invariants, forces, transitions, and provenance.
2. The [registry generator](../../logic/src/tools/codegen-dialectic-registry.ts) discovers and validates IR exports. Its [generated registry](../../logic/src/relative/form/dialectic/generated/registry.ts) indexes Hegel-derived Being, Essence, and Concept materials for the active form layer.
3. [`dialecticIRToCommands`](../../logic/src/relative/form/dialectic/materialize.ts) places states and determinations in command payloads such as `dialectic.evaluate`, `dialectic.invariant.check`, and `dialectic.state.transition`.
4. [`ShapeEngine`](../../logic/src/relative/form/shape/shape-engine.ts) handles those commands. For example, `dialectic.evaluate` stores the state in a FormShape, derives its moments signature, persists the shape, and emits `dialectic.evaluated`.
5. [`runEssenceInferences`](../../logic/src/relative/form/dialectic/essence.ts) composes the existing reflection, foundation, and grounding passes. Force application remains optional and off by default while trigger/effect evaluation is unfinished.

The code distinction matters: a full state is carried in a **command payload**; its handler emits **result events**. “Hegel becomes payload in Reality Events” is the proposed common architectural formulation of this established command/event pattern. The next design question is how Reality shares and generates that machinery for both powers of Judgment. Existing handlers do not by themselves establish a complete execution of Hegel's Logic.

## Logos and compiler-compiler generators

The intended Reality package has both a shared Frame responsibility and a **Logos** responsibility:

| Area | Intended responsibility |
| --- | --- |
| `reality/frame.rs` | The shared Frame definition for Kernel–Reality–Agent. The concrete module remains to be implemented. |
| `reality/src/logos/` | Source-grounded logical definitions and the proposed compiler-compiler generators: the means of defining and generating the language machinery used by the two sides. |

This places generative language machinery alongside the common Frame organization. A compiler-compiler generator is intended to generate compiler machinery from an explicit definition; it is a different responsibility from persisting Component objects or transmitting a Pulse. How those generated compilers attach to the shared Frame contract remains open.

The [current Logos directory](../../reality/src/logos/) already contains source corpora, text-processing scripts, and TypeScript logical analyses, including `logos.ts` and `ys/` schemas. Its contents also include Open Logic, Hegel, Kośa, and other textual work. These are existing materials; this design assigns the compiler-compiler-generator role without claiming that a complete generator toolchain is already implemented there. The precise definitions of the virtual Being–Essence–Concept protocols remain deferred.

## The cube expressed as virtual knowledge payloads

**Latest architectural direction:** Hegel-derived determinations become **payload micro-events**. Being–Essence–Concept is to be expressed as virtual knowledge payloads through which the dialectical cube operates across the two existing squares. This locates the proposed cube in the logical content and its event-mediated movement, without adding another implemented Frame containment level.

**Reality Codegen** is intended to generate the shared payload/event protocol when it generates the GDSL compilers for **both Kernel and Agent**. The protocol and the two compiler realizations must therefore be defined together. The two species of Judgment retain their respective activities while engaging the common logical articulation.

The proposed processing relation is **CPU:GPU — Concept Processing Unit : Graph Processing Unity**, using the author's project terminology. Virtual knowledge payloads are the logical content of this processing relation. The architecture must explain how conceptual determinations become active in graph processing and how its results return as judgments with grounds. Hardware placement remains open.

The two Relative Dialectical Squares remain the practical scope. The event granularity, payload definitions, valid transitions, generated compiler interfaces, and precise CPU:GPU execution relation are deferred design work. “Micro-event” makes no present claim about payload size or performance. The existing Agent IR/command/event path is the precedent from which to develop these definitions.

## Frames, Components, and Objects

The Kernel's current architecture supplies a 3 × 3 plane:

| Root Pipeline Frame | Three Components |
| --- | --- |
| BaseFrame (`bf`) | `<GDSDataFrame, GDSLazyFrame, GDSPlan>` |
| MetaFrame (`mf`) | `<Model, Feature, Plan>` |
| LogicFrame (`lf`) | `<Corpus, Language, Logic>` |

**Design issue to revisit:** BaseFrame currently exposes the concrete `GDSDataFrame`, `GDSLazyFrame`, and `GDSPlan` objects. Its direct coupling to the Polars client representation is an acknowledged wart, not a requirement of the Two Truth Pipeline. Keep the current implementation visible while leaving a more suitable Base abstraction open. This document does not refactor those hooks.

A Pipeline Frame holds and relates its Components through a stage. A Component owns its domain operations, judgments, and object system. Its `frames.rs` declares the Persisted Object Frames: named Polars tables used to reconstruct that state. The number of tables is Component-defined and independent of the three-Component rule. Objects and tables need not correspond one to one.

The implemented containment is **Pipeline Frame → Component → Object Frames**. The saved address scopes each table by root level, Component, and stage:

```text
.frame/<level>/<component>/<stage>.<table>.parquet
```

`ConceptDriver` is the existing boundary for schemas, construction, reconstruction, validation, and fingerprints. Its architectural name retains a stronger intention: the Concept determines the object system, and the driver must preserve those determinations. Today the trait has no explicit Being–Essence–Concept representation. Naming it does not complete an implementation of Reflection.

See [Frame Components as Object Containers](ADR-2026-11-17-FRAME-COMPONENT-OBJECT-CONTAINERS.md) and the [schema map](FRAME-SCHEMA-MAP.md).

## Two Relative Dialectical Squares; cubes remain a direction

The working milestone is **two 3 × 3 Relative Dialectical Squares**, one on the Kernel side and one on the Agent side. The Kernel has named Frame–Component positions; the Agent has an existing Reflection Engine, Dialectic IR, and command/event machinery. These provide a concrete basis for revisiting the Agent square. This design review does not establish that its complete nine-position organization or its current TypeScript build is verified.

Being–Essence–Concept gives the longer-term image of two 3³ cubes. Defining that third dimension is deferred; it is not a prerequisite for working on the two squares. Their shared logical articulation remains the direction:

| Extreme attaching to Reality | Plane | Activity of its species of Truth | Shared articulation |
| --- | --- | --- | --- |
| Kernel | Named 3 × 3 Frame–Component arrangement | Determinative judgment | Being–Essence–Concept |
| Agent | Proposed 3 × 3 arrangement; members remain to be specified | Reflective judgment | Being–Essence–Concept |

The proposed shared virtual Being–Essence–Concept protocols require further definition; this image currently introduces no new implemented containment level and prescribes no count of persisted tables. The two squares are the present scope while the shared movement is worked out. The Agent's nine positions must be identified from its actual responsibilities rather than invented to complete the arithmetic.

The existing [Two Powers of Judgment](ADR-2026-11-13-LIFECYCLE-OF-FALSITY.md#4-two-powers-of-judgment) and [GDSL definition design](GDSL-DEFINITION-DESIGN.md#1-position) provide the earlier Kernel/Agent orientation. The cube is an architectural proposal, not evidence that either complete 3³ structure is implemented.

## RealityFrame, Absolute Knowing, and the Pulse

**RealityFrame** is the proposed name for the organization of the whole. **Absolute Knowing** names the unity and reciprocal mediation of the two powers; its proposed standing as a triadic Component of RealityFrame remains to be specified. Being–Essence–Concept supplies the logical articulation, without yet fixing three new Rust fields or persistent Components.

Absence of persistence does not decide whether a responsibility is a Component. RealityFrame has no settled persistence requirement or implemented Component layout. Its role is to organize reciprocal judgment through a **virtual Pulse**.

```mermaid
flowchart LR
    K["Kernel · Determinative judgment"] <-->|"determinations and grounds"| R["Reality · reciprocal Pulse"]
    R <-->|"proposals and responses"| A["Agent · Reflective judgment"]
    L["Logic · Being–Essence–Concept"] -.-> K
    L -.-> R
    L -.-> A
```

The Pulse is a proposed unit of reciprocal exchange, not yet a scheduler, clock, message schema, or runtime type. It must preserve the identities, grounds, and revisions relevant to the judgment passing between the extremes. Reciprocity needs an operational account: a response must remain connected to the determination it answers.

**Reality Functor** names the intended transformation through this mediation. A categorical specification would need to identify objects and arrows and establish preservation of identities and composition. For now it is an architectural name with that obligation open.

## Proc macros and the runtime boundary

Reality Codegen is intended to generate the shared virtual-payload protocol alongside both GDSL compilers. A Rust proc macro is a promising way to generate the shared declarations and adapters from one definition. It could generate type identities, conversion rules, and bindings that would otherwise drift between Kernel and Agent. Macro expansion occurs during compilation; runtime exchange and shared-memory ownership still require runtime support.

The current `reality` crate is a proc-macro crate. Its `projection_form`, `eval_form`, and `reality_fabric` macros pass their input through with TODO implementations. `EmpiricalForm` generates an empty `generate` body. These are starting points, not an implemented RealityFrame or zero-copy exchange. No mocks are needed for the present work on the existing two squares.

## GDSL Primitive Values and zero-copy exchange

The immediate engineering foundation is a **shared definition of fundamental GDSL Primitive Values**. Both engines must agree on a value's type, identity, admissible operations, and representation. The definition must settle integer widths and ranges, floating-point behavior, strings and encoding, null and unknown, and the boundary between scalar values, collections, and references to shared data.

Start with the existing authorities:

- [`ValueType`](../src/types/value_type.rs) contains scalar, temporal, null, unknown, array, and map variants.
- [`value_type_table!`](../src/projection/codegen/values/value_type_table.rs) generates Rust mappings for a subset, including signed integers, floating-point values, Boolean, Char, String, and arrays. Its coverage is narrower than the enum.

Their reconciliation must precede a claim of one complete generated value system. Rust `String`, `Vec`, enum layouts, and machine-sized integers do not by themselves define a portable Agent representation.

**Zero copy is a concrete transport goal.** For bulk data, the Pulse should be able to carry a typed reference to shared backing storage instead of serializing and rebuilding the payload. The contract must define the runtime topology, buffer layout, ownership, lifetime, mutability, and release behavior. A handle alone does not establish shared storage. Scalar metadata can be copied without invalidating a precisely scoped claim about bulk-buffer reuse.

Successful validation must show both engines using the same backing storage across a stated boundary, preserving value meaning, and releasing it correctly. The macro can generate parts of that contract; it cannot supply the runtime memory behavior merely by existing.

## Current implementation and the next bounded step

| Current authority | What is present |
| --- | --- |
| [`core/frame.rs`](../src/collections/dataset/core/frame.rs) and Component `frames.rs` modules | Named tables, schemas, validation, reconstruction, and fingerprints. |
| [`core/folder.rs`](../src/collections/dataset/core/folder.rs) | Stage storage, Component namespaces, and read-back lifecycle. |
| [`RealityPipe`](../../model/src/sdsl/reality-pipe.ts) | A TypeScript in-process publish/subscribe pipe with correlation, provenance fields, and history. |
| [`KernelPort`](../../logic/src/absolute/core/kernel-port.ts) | A JSON-first request/result boundary whose interface leaves adapters open. |
| [`reality`](../../reality/src/lib.rs) | Proc-macro placeholders described above. |

The [RealityFabric.Pipeline design](../../reality/doc/REALITYFABRIC-PIPELINE.md) proposes one bounded experiment. The Agent inspects a pinned Int32 column of Contact email counts and submits a revised judgment over the same evidence. The design specifies the ownership, lifetime and measurement contract. Native implementation and proof of buffer reuse remain open.

The Corpus:Language dyad remains a concrete place to exercise the architecture: Corpus supplies evidence; Language articulates it into determinate forms; Logic judges admissibility and supports inference. The Corpus selection and provenance must survive that movement. The FOL `Model` in `ml/nlp/sem` supplies a particular semantic interpretation; it remains distinct from the Pipeline Model Component and from Reality as the architectural whole.

## Next session: revisit Agent Logic

Get the Agent TypeScript machinery alive again: inspect its present build and tests, trace the existing reflective command/event path, and recover its actual Frame–Component organization. Preserve Component:Object ownership and scoped persistence addresses while bringing the two squares into a clear relationship. The existing platform is the basis for that work; no speculative Reality runtime or mock is required first.

## Deferred Reality design questions

- Return to the shared `reality/frame.rs` responsibility and the Kernel–Reality–Agent :: BF–MF–LF correspondence. Define what those Frames represent and what Reality generates as virtual Being–Essence–Concept protocols. Identify their relation to the existing Kernel triads and the Agent plane; leave their size and structure open.
- Start from the Agent's existing IR → command payload → handler → event path. Specify its extension into shared Reality protocols, including the grounds of judgment, while retaining existing unfinished force and transition semantics as explicit limits.
- Define a reciprocal Pulse on one concrete determination: what passes, what ground returns, and how revision retains identity and provenance.
- Reconcile existing primitive-value authorities, then select a first Rust/Agent representation pair with explicit range and absence semantics.
- Choose the shared-memory runtime topology and lifetime contract before generating bindings or claiming zero copy.
- Revisit BaseFrame's direct Polars coupling without changing the established persistence ownership merely to complete a cube.

The proc-macro route is an implementation direction. No new runtime, generated binding, primitive-value contract, or public API rename is introduced by this design pass.

## Acceptance invariants

- **Empirical adequacy:** every implementation claim has an observable check. Persistence round trips, value preservation, reciprocal correlation, and backing-storage identity are separate checks.
- **Reflexive consistency:** a determination retains its grounds and the conditions under which it was admitted or refused. Source doctrine, project interpretation, and verified code remain distinguishable.
- **Dialectical mediation:** a response can revise a determination while preserving its connection to the prior judgment. Reciprocation must be demonstrated, not inferred from the diagram.

Reality implementation and the full cube remain on the backburner. The next practical work is to revisit the Agent TypeScript square on the existing Component:Object platform.
