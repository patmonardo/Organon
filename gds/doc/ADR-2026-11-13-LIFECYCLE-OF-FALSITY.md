# ADR 2026-11-13: The lifecycle of Falsity, the TruthStep, and the two Powers of Judgment

Status: **parked (2026-11-13).** The author judged the project not ready for this; it does not guide the Frame
framework, which is built first without a TruthStep or ledger. Kept as notes to return to. Draft for the author to correct. Layer: Kernel (and its boundary with the Agent). Target: conceptual
validity first. Invariants: empirical adequacy, reflexive consistency, dialectical mediation.

Statements marked **(author)** are the author's own words or positions, recorded as given. Statements marked
**(reading)** are the implementer's interpretation and are hypotheses until confirmed. Nothing here is built.
Where the philosophy decides a design, this ADR asks instead of assuming (see section 7).

## 1. Context

The Frame chain (`bf`, `mf`, `lf`) is a chain of Begin:End Frames. Each stage has a Beginning and an End, both
fingerprints, and the End of one stage is the Beginning of the next. Each Frame holds a triad of Concept
sub-frames: `bf` = `<GDSDataFrame, GDSLazyFrame, GDSPlan>`, `mf` = `<Model, Feature, Plan>`,
`lf` = `<Corpus, Language, Logic>`.

**(author)** The End is the Truth; the Beginning is a new Falsity to consume. The **TruthStep** is "the Idea of the
True and the Good", the End we seek. It is crucial for Self Knowledge: Nature knows nothing of the TruthStep; it is
knowledge known only to a Self. In the Fichtean sense Consciousness does not present the Truth, which is why it is
ignorant of the TruthStep. To reach the Truth the Falsity must be consumed ("my absolute metabolism").

**(author)** The Speculative is more "IDE": crafting a new Concept. PreScience to Science is a major transition;
graph and ML artifacts are PreScience candidates, and Science is the kernel's grounding or refusal of them.

`TruthStep` is named in `logic/src/relative/form/README.md` and `logic/doc/eval/` but is not a type in `gds/src` or
`logic/src` today.

## 2. Decision: one lifecycle, entered through the candidate

**(reading)** The lifecycle of Falsity is chosen as the primary one, and Truth is a state in it, not a separate
lifecycle, because (a) every Beginning is a candidate, (b) the code already has a vocabulary of states for
falsity and none of its own for truth, and (c) a Truth can return to Falsity: an admitted module goes stale when its
Corpus changes, and a proof stops replaying.

A **candidate** is anything posited for judgment: a Feature mark, a Language module, a Formula, a Form proposal, an
Agent's proposal. Its lifecycle:

| # | State | Meaning | Where it lives today |
|---|---|---|---|
| 1 | **Posited** | authored, not judged | `MetaFrame` (deferred), `LanguageModule` before admission, `Formula` parsed or not |
| 2 | **Judged** | a verdict: `admitted`, `refused(reason, ground)`, or `deferred` | `Admission` (`meta_frame`), `Logic::admit_all` (`logic/system.rs`), `FirstOrder::prove` (`logic/consequence.rs`) |
| 3 | **Grounded** | the verdict is recorded with its ground and the fingerprints it rests on | `mf/admission`, `StageRecord`, `ProofTrace` (premise fingerprint, calculus) |
| 4 | **Consumed** | a refused candidate leaves no seed, or becomes a proposal, or is taken up by an Agent | `propose_form`, `Compatibility` (`language/taxonomy.rs`, `corpus/layer.rs`, `meta_frame`) |
| 5 | **Re-judged** | the base changed, so the verdict is `stale` or `differs` and the candidate returns to 2 | `Replay::{Stale, Differs}`, `Drift`, `ModuleRefusalReason::Stale` |

**Truth** is the `admitted` verdict at an End, with its grounds. It is provisional: state 5 can return it to 2.

Refusal vocabulary in use today: Feature (`RefusalReason`): `inappropriate`, `contradicts-essence`,
`unrealizable`, `deferred`, `depends-on-refused`, `ill-typed-dependency`. Module (`ModuleRefusalReason`):
`duplicate`, `stale`, `unprovided`, `ill-typed`, `cyclic`, `depends-on-refused`. Proof (`Replay`): `Holds`,
`Stale`, `Differs`; a failed attempt is "not proved", which is not "refuted".

## 3. The TruthStep

**(reading)** A TruthStep is the recorded judgment that makes an End a Truth. Its content:

- the **candidate**: its identity and its Beginning fingerprint;
- the **grounds**: admission rows, valuation, proofs with their premise fingerprints, tool and version;
- the **verdict**: `admitted`, `refused(reason)`, `deferred`;
- the **End** fingerprint it produced, for an admitted step.

The stage record already written by `FrameFolder::write_stage` is most of this; it is not yet named as one, and the
refused candidates are not rows of one table.

**Self Knowledge rule (author's principle, implementer's rule).** The TruthStep belongs to the Subject system only.
Data tables and the GraphStore carry no verdict: no `verified` or `proved` columns, no truth flags. Fingerprints
over the data are the Subject's knowledge about it. The Subject and Object systems stay separate.

## 4. Two Powers of Judgment

**(author)** There are two Powers of Judgment, the Reflective and the Determinative. The Kernel is Dialectical in
the negative sense. The Agent is Dialectical in the positive sense: the Dialectic consuming Contradictions. The Agent
Logic responds to the Judgments of the Kernel ("your proof is completely wrong"). Kernel and Agent logic are the same
idea and opposites.

**(reading, textbook)** In Kant's Critique of Judgment, determinative judgment subsumes a given particular under a
given universal, and reflective judgment seeks a universal for a given particular. Taken so:

| | Kernel (Rust, `gds`) | Agent (TS, `logic/`, `model/`) |
|---|---|---|
| Power | Determinative | Reflective |
| Dialectic | negative: refuses, finds contradiction, marks stale | positive: consumes contradictions |
| Acts on the lifecycle | states 2, 3, 5 (judge, ground, re-judge) | states 1, 4 (posit, consume) |
| Emits | verdicts with grounds (rows) | candidates (proposals) |
| Never | invents a Mark | issues a verdict |

The exchange (from `logic/src/relative/form/README.md`: `PreScienceArtifact`, `PromotionRequest`,
`PromotionResult`, `TruthStep`): the Agent posits; the Kernel judges; the Agent responds to the judgment by positing
again. A proposal from the Agent re-enters at state 1 and is checked like any other candidate (this is already how a
`Compatibility` check treats a proposed Form).

**Uniform Judgment row.** The Kernel already emits judgments as data in several shapes. Proposed: one row shape
for all of them, the Agent's input (section 5).

**Countermodel.** A failed proof is most useful to the Agent as a concrete model in which the premises hold and the
claim fails. NLTK's `ModelBuilder` returns a `Valuation`; Mace4 is installed (and Prover9 2026-4H). A countermodel
is a Valuation, the same kind of object as the layer model in `FirstOrder`, so it can be shown and checked the same
way. Lean is not installed and is a proof checker, not a prover; it is a separate slice.

## 5. One over Many: the outer Frame persists the inner Frames

**(author)** The OuterFrame persists the InnerFrames: one over many. Nothing under `.frame/` is JSON or TXT; only
DataFrames. The root Frame layer is rigid and precise; the Concept Frames are more general. Only the Idea root
frames (`base_frame`, `meta_frame`, `logic_frame`, each with a single `frame.rs`) link to `core/frame.rs`; Concept
frames keep plural `frames.rs`.

**(reading)** The outer Frame persists one DataFrame, a **ledger** of TruthSteps, one row per candidate per stage:

| column | meaning |
|---|---|
| `stage` | the stage number |
| `concept` | which inner Concept frame the candidate belongs to (`model`, `feature`, `plan`, `corpus`, `language`, `logic`, ...) |
| `candidate` | its identity within that Concept frame |
| `state` | `posited`, `judged`, `grounded`, `consumed`, `stale` |
| `verdict` | `admitted`, `refused`, `deferred` |
| `reason` | the refusal reason, from the vocabulary above |
| `ground` | the ground, as text |
| `beginning`, `end` | fingerprints |

The inner Concept frames keep their own tables; the ledger indexes into them. The ledger is the one rigid table of the
root; each inner table is the Concept's own, judged for change by `Compatibility`. This is the two-truth split of
the Frame protocol.

## 6. Consequences

- `core/frame.rs` defines the Idea-root protocol around the ledger and the End:Beginning chain; `core/folder.rs` is
  demoted to a util beneath it.
- Each Concept `frames.rs` says which candidates it contributes and how its grounds are rows.
- Refusal reasons and replay results converge on one Judgment row shape.
- `meta_frame/mod.rs` and `logic_frame/mod.rs` move their bodies into `frame.rs`.
- No back-compatibility with the current JSON layout.

## 7. Open questions (for the author)

1. **Automatic or explicit consumption?** Should one stage's refusals feed the next Beginning automatically (the
   chain carries its own falsity forward), or only when the Agent or the user takes them up (the Kernel only
   judges, the Agent decides what to metabolize)?
2. **How the Speculative fits.** The author says the speculative differs subtly from the reading in section 2 and is
   more "IDE", crafting a new Concept; the Absolute Idea is the absolute End:Beginning. Where does it enter the
   lifecycle: as state 1 (a new Concept posited by the Agent), or as a sixth state?
3. **Is a root Frame a TruthStep?** Does the root Frame persist exactly the ledger, or the ledger plus the
   stage's appearance?
4. **The Good.** The TruthStep is the Idea of the True and the Good. The True is read above as the admitted verdict
   with grounds. No reading of the Good is proposed.
5. **The reflection table.** `Doctrine/REFERENCES/form/seven-moments.md` defines `(entity_id, moment, stage_name,
   essence_mark, value)`. Is it the same Frame as the ledger, or another that the root `frame.rs` must also express?
6. **The two `Plan`s.** `bf` has `GDSPlan` and `mf` has `Plan`; one ledger `concept` value each, or merged?
7. **Kant and Hegel.** Section 4's determinative/reflective reading is textbook Kant. The author separates Kant and
   Fichte ("Pure Reason") from Hegel ("Science of Reason and Understanding"). Whether the Kernel/Agent split should
   be stated in Kantian or Hegelian terms is the author's to decide.
