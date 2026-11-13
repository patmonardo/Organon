# Organon as a Science Corpora Curator

Status: architectural determination, 2026-11-13. The named Corpus registration and the complete Scroll-to-Logic operation below are contracts to implement, not claims about the current runtime.

## Thesis

Given a Scroll, the Organon returns its Logic. A Scroll enters as a **Source**: a witness with stable content identity. Its Logic is a source-bound determination, with the mediations and grounds needed to judge what the Scroll says. The return is not a replacement for the witness or an unrestricted claim about it.

The Dataset is the generic point at which Components are registered and related. A project Dataset is named for the inquiry it conducts, not for its input witness. Thus **`KOSA-LOGIC`** names the Dataset of the Kośa logic inquiry. **Kośa** names the source work; it is not, by itself, the Dataset. A Corpus of Kośa witnesses and studies registers as a Component of `KOSA-LOGIC`.

## The two Frame triads

| Frame | Triad | Work |
| --- | --- | --- |
| MetaFrame | `<Model, Feature, Plan>` | Determines how a source can be articulated, marked, and worked through. |
| LogicFrame | `<Corpus, Language, Logic>` | Returns witnessed material through admitted language and explicit logic. |

The LogicFrame roots the Subject Frames and controls the BaseFrame–MetaFrame dyad. The Form Server roots the Object Frames; its FormFrame posits GraphFrame–TaskFrame. The Component System belongs to the mediation between these rooted Ideas and their determinate operations. Its three Component moments still require an explicit contract; the two Frame triads above do not by themselves name that separate triad.

## Scroll to Logic

```text
Scroll (Source, immutable witness)
  → Document (a placed use of that Source)
  → Corpus (Sources, Documents, Annotations, working Dataset)
  → registration as a Component of KOSA-LOGIC
  → MetaFrame <Model, Feature, Plan>
  → LogicFrame <Corpus, Language, Logic>
  → returned Logic with its witness, scope, derivation, and grounds
```

The sequence states the required logical movement, not a claim that every arrow is implemented as one callable pipeline. One Source may ground several Documents. Corpus selection and revision may narrow a working horizon; they do not alter the Source. The returned Logic must remain open to re-judgment when a reading, annotation, model, or proof is refused or revised.

For the Kośa, preserve the distinction among the Sanskrit witness, Bhāṣya translation, Organon determination, and comparative reconstruction. The last two cannot silently become assertions made by the witness. `reality/src/logos/kosa-logic/` is the present research corpus of studies; its directory name anticipates the `KOSA-LOGIC` inquiry but does not itself establish a runtime Dataset registration.

## Authority and acceptance

- **Kernel; empirical adequacy:** Source identity, Corpus membership, annotations, frame contents, and proof results must be inspectable against their witnesses.
- **Agent; conceptual validity:** framing, selection, and revision must preserve the difference between what is given, what is proposed, and what is admitted.
- **Logic; rationale coherence:** a returned determination must disclose its premises, scope, inference, and any refusal; the name `Logic` alone supplies no warrant.

These are one mediated movement. Empirical adequacy prevents an unwitnessed return; reflexive consistency keeps the returned Logic accountable to the Concept that framed it; dialectical mediation carries contradictions and refusals into revision instead of hiding them.

## Implementation boundary

Current Rust code defines content-addressed `Source`, `Document`, `Corpus`, `MetaFrame`, and `LogicFrame` facilities. The registration of a Corpus as a Component of a named `KOSA-LOGIC` Dataset, and a public operation that accepts a Scroll and returns its Logic, remain to be specified and implemented. The Form Server and its Object Frames have their own authority; this note does not move that authority into the Dataset.

See [Frame protocol](FRAME-PROTOCOL-DESIGN-NOTE.md), [Dataset next steps](DATASET-NEXT-STEPS.md), and [the Kośa research corpus](../../reality/src/logos/kosa-logic/README.md).
