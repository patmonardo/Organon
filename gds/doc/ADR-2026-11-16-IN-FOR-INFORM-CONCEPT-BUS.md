# ADR: IN, FOR, INFORM across the Concept bus

- Date: 2026-11-16
- Status: Architectural direction. The `IN` / `FOR` / `INFORM` handoff is proposed; it is not an implemented event or API.
- Layer: Kernel, at its boundary with the reflective Agent; Logic supplies the rationale for that boundary.
- Target: Conceptual validity and rationale coherence, with empirical adequacy required of every realized judgment.
- Related: [Frame levels and Feature algebra](ADR-2026-11-12-FRAME-LEVELS-AND-FEATURE-ALGEBRA.md), [current Frame schema map](FRAME-SCHEMA-MAP.md), and [the parked lifecycle of falsity](ADR-2026-11-13-LIFECYCLE-OF-FALSITY.md).

## Context

The root Frame is one Idea of Knowing. Its developed Concept has three spheres, each with three moments. These are coordinates in one system, not nine interchangeable objects or a sequence of nine execution steps.

| Sphere | Being (`IN`) | Essence (`FOR`) | Concept (`INFORM`) |
|---|---|---|---|
| BaseFrame: Given Form / Being | DataFrame | LazyFrame | Plan |
| MetaFrame: Essence | Model | Feature | Plan |
| LogicFrame: Logic | Corpus | Language | Logic |

The same moment means something different in each sphere. A LazyFrame is Essence in the sphere of Given Form; a Feature is Essence in the sphere of Essence; Language is Essence in the sphere of Logic. Language therefore remains an Essence moment even when LogicFrame gives a conclusion categorical form. The two Plans also retain their different homes: the BaseFrame Plan concerns realization of data, while the MetaFrame Plan informs the Model through Feature.

The movement is **`IN : FOR :: INFORM`**. `IN` presents what is given in that sphere. `FOR` brings its grounds, dependencies, and conditions into play; its result is hypothetical, not already categorical. `INFORM` takes the two together and determines what can be realized or judged. In BaseFrame, the Plan informs the DataFrame; in MetaFrame, the Plan informs the Model through Feature; in LogicFrame, Logic judges with Corpus and Language. **Logic reveals the hidden categorical in every hypothetical**; it must make the grounds of that revelation explicit. The result can become a new `IN` without erasing how it was reached.

Thus the One divides into three Frames; each Frame's three moments return to one act; and the three developed Frames are grasped as one Knowing. Logic is the Concept moment in the sphere of Logic: the Concept conceiving its own determinations. This is the proposed architectural expression of the dialectic of Truth and Knowing, not a claim that a stored table or a successful computation is Truth by itself.

## Decision

1. Use the 3 × 3 table above as the conceptual address of the Kernel Concept bus. Keep both coordinates when assigning a responsibility: *sphere* and *moment*. Do not promote a moment, such as Language, into the name of its whole sphere.
2. Distinguish the Kernel's **determinate judgment** within this 3 × 3 from the Agent's **reflective judgment about that judgment**. Reflection can question the ground, expose a contradiction, and propose a new determination. The Kernel must still judge the proposal against its data and declared conditions.
3. Treat **3³** as a proposed reflective reading of the nine Kernel positions, not another set of Kernel Components. The Agent's Six Pillars suggest two reflective triads: Shape / Context / Morph reflect Model / Feature / Plan; Entity / Property / Aspect reflect Corpus / Language / Logic. Both triads move as `IN : FOR :: INFORM`. The BaseFrame's reflective correspondence and the exact 27-address construction remain open. Do not infer 27 Rust modules, persisted tables, or independent truth values from the arithmetic.
4. Make Kernel acts **receivable** by Agent Logic through `IN`, `FOR`, and `INFORM` events when this contract is implemented. An `INFORM` event is the completed handoff of a determination and its grounds, not the Agent's only possible input. Receipt does not itself perform Agent reflection or convert a hypothetical judgment into a categorical one.

## Proposed Kernel → Agent handoff

The Agent may listen to the Kernel's `IN`, `FOR`, and `INFORM` moments. This means every Kernel act can become available for reflective uptake at the appropriate semantic boundary; it does not require broadcasting each internal instruction or copying every table. An event should identify the act offered to the Agent, its coordinate in the 3 × 3, and the evidence needed to examine it. Its minimal semantic content is:

| Content | Purpose |
|---|---|
| Frame and stage identity | Locate the Begin:End instance and its saved state. |
| Sphere and moment | Locate the determination within the 3 × 3. |
| Event moment | Distinguish what is given (`IN`), its grounds and conditions (`FOR`), and what the Kernel has informed (`INFORM`). |
| Subject and claim | State what was judged, including the scope of that judgment. |
| Outcome | Preserve admitted, refused, deferred, unknown, or other existing results without turning a failed proof into a refutation. |
| Grounds and conditions | Say what licensed, limited, or blocked the determination; retain hypothetical force where it remains hypothetical. |
| Evidence references | Point to the relevant Component frames, input or Corpus, and fingerprints so the Agent can inspect or replay the judgment. |

This table is a **semantic contract**, not a new serialized schema. `core/frame.rs` owns the Frame/Concept protocol, Component `frames.rs` modules own their persisted tables, and `core/folder.rs` owns stage storage and read-back; see `FRAME-SCHEMA-MAP.md`. The TS Form engines already have command and event interfaces, but the present Kernel port is JSON-first and `FormShape` parses its records. Direct shared-memory zero copy is not established. An implementation can carry small event envelopes with handles or fingerprints to Kernel-owned data, avoiding copies of bulk data. It should derive events from the existing Frame authorities and should not create a second judgment ledger merely to send them.

The Agent may respond by accepting the ground provisionally, asking for missing evidence, or proposing a revised Form, Feature, Language, or Plan. A proposal returns to Kernel judgment. Refusal and contradiction remain visible; no event silently repairs them.

## Worked movement

Suppose a Feature is proposed under a Model's Form and the MetaFrame Plan refuses it as inappropriate. At the MetaFrame coordinate **Essence / Essence**, the Kernel's result is the refused Feature judgment. The reflective `IN` receives that result; `FOR` asks which Form condition refused it and whether the input or the principle should change; reflective `INFORM` can formulate a specific revision or leave the refusal standing. The Agent's revision, if any, must be judged in a new Kernel stage. The original refusal and its ground remain available for comparison.

This example describes the intended exchange. It does not assert that the current code emits `IN`, `FOR`, or `INFORM` events or that every possible revision is implemented.

## Consequences and checks

- **Empirical adequacy:** every data-facing event must point to an inspectable input, appearance, Corpus, or saved stage. The Agent must be able to distinguish observed evidence from an authored principle.
- **Reflexive consistency:** the event must carry the actual scope, outcome, and grounds of the Kernel judgment. Reflection must not silently strengthen a hypothetical result into a categorical claim.
- **Dialectical mediation:** contradiction and refusal can initiate revision, but the prior determination remains legible and a revised claim re-enters judgment.
- **FOL boundary:** Corpus, Language, and Logic give first-order interpretation, satisfaction, and derivation a home in LogicFrame. FOL does not exhaust the Concept bus or supply the Agent's reflective power by itself.

## Open implementation questions

1. Which existing Kernel act is the first useful event source: MetaFrame admission, LogicFrame proof or refusal, or the completed Frame stage?
2. Where is the existing Kernel–Agent transport, and how should an event reference saved frames without copying their tables?
3. What is the exact trigger and granularity: one event per judgment, per completed stage, or both with distinct identities?
4. How does an Agent proposal cite the event it answers, so a later stage shows the revision rather than overwriting the earlier ground?

The parked `TruthStep` and ledger proposal in `ADR-2026-11-13-LIFECYCLE-OF-FALSITY.md` remain parked. This ADR does not activate them or prescribe a new persistence format.
