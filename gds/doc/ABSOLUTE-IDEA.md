# The Absolute Idea

*Organon · The Ocular Idea*

**The One articulates itself as Three before it appears as Many. In knowing
the Many it comes to know its own articulation.**

We call this the Pattern of All Patterns. OM is one. We can attend to the
whole syllable, or articulate A, U, M. In the second act we have made
audible a distinction within the very unity we heard in the first.

The same question arises in a Science of Experience. How can we recognize
one object through a change in its appearance? And how can an experience
of that object oblige us to change the way we understand it?

## Idea and Concept

**The Frame is the Idea. The triad of Components is its Concept. Each
Component has a different ConceptDriver. The Concept is the same.**

| Order | Determination | Oculus |
| --- | --- | --- |
| One | The Idea gives the whole its purpose and form. | Frame |
| Three | The Concept articulates the relations through which that purpose can be realized. | Three Components acting through their respective Drivers |
| Many | The determinations acquire particular identities, histories and relations. | Objects |

The Three are one Concept. This is the synthetic a priori moment in
Organon's design. *Before* expresses priority in intelligibility. We may
encounter a handful of records long before we recognize the system to
which they belong. The number of records gives us no principle by which
to distinguish a proposed determination, its ground and its realization.

A Graph lets us follow relations. A named subgraph lets us single out a
particular system of relations. What makes a subgraph the Form of a Model?
The answer involves what a Feature may assert under that Form and what
the Plan may do with the assertion. Each becomes intelligible through the
others. This is what we ask a Component API to preserve.

## The Concept as API

**The API is the explicit existence of the Concept.** This is our design
principle for the passage from the Idea to Objectivity.

```text
Frame  →  Frame : Component  →  Concept as API  →  Object
```

The Frame gives the whole its purpose. In the relation **Frame : Component**
we ask what part a particular Component plays in realizing that purpose.
The unity of the three Components is the Concept in itself. That same
Concept becomes explicit when the API lets us act through any one
Component and understand how the other two condition the act.

| Logical determination | Architectural expression |
| --- | --- |
| Idea | The Frame as a whole |
| Concept in itself | The triad of Components in their reciprocal determination |
| Concept made explicit | The operations of the Component APIs, their conditions and the grounds of their results |
| Objectivity | The particular Objects through which those operations take effect |

For MetaFrame, consider the question **Under what conditions may this
Plan use this Feature?** The Model supplies the Form under which the
Feature makes its proposal. The Plan determines whether it can admit and
use that proposal on the given BaseFrame. A ConceptDriver expresses its
Component's part in this judgment through the Objects it governs.

The Kernel already [declares the triad](../src/collections/dataset/core/idea.rs#L33).
The design task for the Agent is to make these relations explicit in the
Component APIs. Their test of conceptual validity is whether a Designer
can make a determination, examine its grounds and revise it in light of
what actually appeared.

## The Chakra

In the [Studio MetaFrame workspace](../../model/examples/studio/app/graphics/metaframe/workspace.tsx#L67),
the Designer changes the tagger from `noun` to `verb` and
[collects again](../../model/examples/studio/app/controller/metaframe.ts#L20).
The previously refused `verb_flag` is now admitted. The
[Plan](../../model/src/sdsl/metaframe/script.ts#L14) selects on `is_long`,
so exactly the same rows appear on both occasions.

**What changed?** The appearance alone cannot answer. We have to recover
the proposal, the Form under which it was judged, the ground of the
judgment and the use the Plan made of it. A refusal can teach us something
even when it contributes no column to the result.

This is the return through Experience. A determination goes out into the
world of Objects. What happens there becomes evidence about the
determination itself. The Designer may revise the Model, the Feature or
the Plan, or call into question the purpose under which they were united.
A new Beginning can take up the preceding End.

We call the unity of these two movements **the Absolute Idea**. Knowing
can make its own way of knowing an Object of investigation. That is the
Ocular Idea. It is also why Organon needs an Experiential Logic.

## The Oculus Bus reflects itself into the Directory

**The synthesis a priori is the unity of address and recognition.** We
give the system the power to address a Component and, in the same act,
the power to recognize what it has addressed. In the Directory, Oculus can
take its own power of acting as an Object of knowledge.

Before anyone presses **Tokenize**, the Directory can already say what the
action addresses. Whether anyone pressed it, what text they submitted,
and whether the returned spans fit that text are questions of Experience.

Take the Token Inspector. Going out, the Studio method `logicframe.tokenize`
addresses the Language Component as `language.tokenize`. Coming back, the
Kernel returns that same operation name with the token spans. From the
recorded model `gds.collections.language.tokenize`, [the Directory](../../model/examples/studio/app/data/directory/runtime-contract.ts)
can recover the Studio method through the same [declaration](../../logic/src/schema/collections.ts)
that generated the route. To learn *which Widget acted*, we also need
the activity that occasioned the call. Many Widgets can use one method.

The TypeScript model of the Oculus Bus starts with this relation. The
[Agent](../../logic/src/absolute/core/kernel-port.ts) addresses an application
and an operation. The Directory relates each such address to the Studio methods
that can use it. The same relation can be read in either direction.

| Studio method | Direct API | Application | Operation |
| --- | --- | --- | --- |
| `algorithms.degreeCentrality` | Direct Compute | `algorithms` | `degree_centrality` |
| `logicframe.tokenize` | Direct Collect | `collections` | `language.tokenize` |
| `catalog.preview` | Direct Form | `form_eval` | `preview` |
| `analytics.query` | Direct Form | `form_eval` | `preview`, then `evaluate` if preparation succeeds |

The last two rows show why recognition requires judgment. From a single
`preview` we can recover several possible callers. Only the history of
the act can tell us which one called. The [round-trip test](../../model/test/studio-operations.test.ts)
exercises the registered methods against a mock Kernel. It checks both
directions of the relation while leaving the Kernel free to realize the
Bus in its own way.

In this architectural reading, **Bhavāgra** names the point at which the
system can take the whole order of its own determinations as its Object.
The Directory currently covers the registered Studio API. The full Oculus Bus remains a design project.

## The textual grounds

The following readings use the Śṛṅgeri Sanskrit witnesses held in this
repository. The arguments above and the assignments below are Organon's.
The links identify Śaṅkara's commentary blocks. The mantra and kārikā
texts have separate records.

### Order of emergence

In [Muṇḍaka 1.1.8, MD_C01_S01_V08_B01](../../reality/src/logos/sankara/derived/Mundaka/MD_C01_S01.json#L247)
Śaṅkara contrasts *krameṇa* (in succession) with *yugapat* (all at once).
His image is *badara-muṣṭi-prakṣepa*, casting down a handful of jujubes.
The compound *krama-niyama-vivakṣā* expresses the intention to specify a
determinate order. This gives us a question about order. The number three
comes from a different inquiry.

### By what common characteristic?

[Māṇḍūkya 2, MK_C01_V02_B01](../../reality/src/logos/sankara/derived/Mandukya/MK_C01.json#L1033)
turns from OM to the Self. Śaṅkara reads this change of emphasis as a way
of recognizing the unity (*ekatva*) of designation and designated. The
Self has four quarters. Why, then, do we articulate three sounds?

In [Māṇḍūkya 8, MK_C01_V08_B01](../../reality/src/logos/sankara/derived/Mandukya/MK_C01.json#L1303)
Śaṅkara changes the emphasis from *abhidheya* (what is designated) to
*abhidhāna* (its designation). The *pāda* is a quarter of the Self and
the *mātrā* a measure of the syllable. The mantra reads in both directions,
*pādā mātrā mātrāś ca pādāḥ*, the quarters are the measures and the measures
are the quarters. In the next three comments he asks
**केन सामान्येन, kena sāmānyena** — by what shared characteristic?

| Measure and quarter | Terms in the mantra | Śaṅkara's explanation | Question for Oculus |
| --- | --- | --- | --- |
| [A · Vaiśvānara · waking](../../reality/src/logos/sankara/derived/Mandukya/MK_C01.json#L1333) | *āpti*, *ādimattva* | *āptir vyāptiḥ*, pervasion. Also being first. | What is presupposed throughout the whole? |
| [U · Taijasa · dream](../../reality/src/logos/sankara/derived/Mandukya/MK_C01.json#L1372) | *utkarṣa*, *ubhayatva* | Elevation, and standing between the two (*madhyastha*), sharing in both (*ubhayabhāktva*). | What can relate the two sides because it participates in both? |
| [M · Prājña · deep sleep](../../reality/src/logos/sankara/derived/Mandukya/MK_C01.json#L1402) | *miti*, *apīti* | *mitir mānam*, measure. *Apīti* is explained by *apyaya* and *ekībhāva*, dissolution and becoming one. | What gathers the distinctions, and in what sense can they issue forth again? |

The last question matters. Śaṅkara speaks of *praveśa* and *nirgama*,
entry and emergence, like barley going into and out of a measure. In his
[comment on Gauḍapāda I.21](../../reality/src/logos/sankara/derived/Mandukya/MK_C01.json#L690)
he pairs *miti* with *laya*. A third member that merely terminates a
sequence would miss this point.

### The Fourth

[Mantra 12 and its bhāṣya, MK_C01_V12_B01](../../reality/src/logos/sankara/derived/Mandukya/MK_C01.json#L1432)
speak of *amātra*, without measures, *avyavahārya*, beyond ordinary
dealings, *prapañcopaśama*, the subsiding of multiplicity, and *advaita*,
nonduality. Śaṅkara distinguishes the third's *bījabhāva*, condition of
being a seed, from the Fourth's *abījatva*, absence of seedhood.

This limits the analogy. A stored Plan that can generate another result
still belongs to the articulated order. So does every executable rule in
Oculus.

### Amātra and the meaning of Core

**The Core is what cannot be measured out to any one Frame.** In Organon
this is the criterion for belonging to [`core/`](../src/collections/dataset/core/mod.rs).
It applies to the whole directory. Each module can still have a precise
responsibility. `idea` declares the articulation, `frame` gives the Drivers
a common protocol, and `folder` preserves the continuity of their work.

For example, MetaFrame can determine what a Feature refusal means.
Which Frame could own the rule that a saved stage must begin where the
preceding stage ended? Assigning that rule to MetaFrame alone would lose
its force for the other Frames. The rule belongs to Core. It has no
fourth population of Objects to persist.

### The measure belongs to a system

There is a lesser, relative sense of *immeasurable*. Something can fall
outside every division of Oculus because it belongs to another system.
That system supplies its measure. A Polars execution plan, for example,
has a type and laws of its own. What belongs to BaseFrame is the part
that plan plays in a Path. The inability to assign something to one Frame
alone gives us no reason to put it in Core.

Outside Core, each top-level division declares a **Typed Set**. Its name
commits us to an account of membership. What belongs here? By what
determination does it belong here? What belongs elsewhere? Adding a file
or folder at that level changes the declared divisions of the system.
The first question is therefore which existing division already owns
the work, including the possibility that its owner lies outside Oculus.

## The architectural reading

Read down the first column for the Idea of Oculus. Read across any row
for the Concept of a Frame. Each reading is a proposal about the same
three relations, pervasion, mediation and measure.

| Oculus | A | U | M |
| --- | --- | --- | --- |
| A · BaseFrame | Node | Link | Path |
| U · MetaFrame | Model | Feature | Plan |
| M · LogicFrame | Corpus | Language | Logic |

**Across the Frames.** A [BaseFrame](../src/collections/dataset/base_frame/base.rs)
carries even the named Object Frames of other Drivers. A
[MetaFrame](../src/collections/dataset/meta_frame/meta.rs) can learn from
a BaseFrame in Fit and determine a BaseFrame in Predict. A
[LogicFrame](../src/collections/dataset/logic_frame/logic.rs) retains the
dyad of appearance and determination alongside judgments and their grounds.
Each Frame also has work of its own.

**Within a Frame.** A Node supplies an appearance, a Link carries a
deferred computation and a Path holds the lowered plan by which work can
be repeated. A Model supplies Form, a Feature relates a proposal to what
can appear, and a Plan orders their realization. A Corpus supplies
witnesses, Language articulates them, and Logic judges what can be admitted
and what follows. A supported replay must preserve the distinctions on
which the judgment depended. Fit, warranted application and formal
entailment remain distinct.

We can declare this unity now. Deriving the necessity of each assignment
remains open. In particular, a Path that supports replay and a Logic that
retains a proof exhibit different senses of return. Their common position
alone proves nothing about their equivalence.

### PlanLogic and the Turning of the Two Wheels

Read down the last column of the Oculus table. The Hubs of the Two
Wheels share a middle term.

```text
Path : Plan
       Plan : Logic
```

**Plan completes the first relation and begins the second.** This is why
we call Oculus **PlanLogic** in the Agent's Model of the Kernel.

Distinguish the Wheel from its Turning. Node and Link are the two
semicircles of the first Wheel. Its Turning brings four quadrants into
view. We call these relations the objective moment and the activity of
the Hub the subjective moment.

| Wheel | Turning · objective moment | Hub · subjective moment |
| --- | --- | --- |
| Bhava Chakra | DataFrame : LazyFrame :: Node : Link | Path : Plan |
| Dharma Chakra | Model : Feature :: Corpus : Language | Plan : Logic |

**The Return requires Realization.** A Node can supply a DataFrame for a
lazy computation. To return to a Node, [Path must collect the result](../src/collections/dataset/path/component.rs#L56).
Path retains the executable `GDSPlan`. The shared term **Plan** in the
diagram is the MetaFrame Component. [`Plan::from_base`](../src/collections/dataset/plan/component.rs#L144)
can take up that Path and preserve the query that produced the appearance.

The same Plan orders the realization of Features. What does that
realization warrant us in saying about a particular document? Language
expresses the judgment and Logic examines its grounds in the Corpus.
In [one executable return](FRAME-FOLDER-GQL-GUIDE.md#from-model-form-through-language-and-back),
an admitted Module supplies a Boolean attribute to the next Model's Form.
The next turn can now ask a question the previous Form could not express.

## The Principle of the One and the Many

The Principle of the One asks what makes these determinations a System.
The Principle of the Many asks what each determination contributes that
would be lost if we exchanged it for another. **The Principle of the One
and the Many asks how the System can make those differences knowable.**

The triad is only the beginning of the Many. Take a single claim about a
document. A row, a path to a witness, a Feature judgment and a logical
consequence can concern the same document. They answer different questions.
What would let us move among them without losing either the identity of
the document or the grounds of the claim?

### Fivefold synthesis into GraphFrame

```text
[DataFrame : BaseFrame    MetaFrame : LogicFrame]  →  GraphFrame
```

The brackets hold two relations together. The arrow names the act of
synthesis. GraphFrame is the fifth because it gives those relations a
common form in which we can investigate how they bear on one another.

We call this a **Second Order Synthesis**. In the [1804 lectures](fichte-prolegomena.md#L1872)
Fichte describes a movement between two reciprocal movements. In
[Lecture 28](https://github.com/patmonardo/Organon/blob/c4779d4ef0654673cb9b2c8efe0d0e601bdac96a/gds/doc/yoga-kaivalya-fichte-1804-lecture-28.md#L472) he counts four
factors and, counting their unifying principle, five. Our architectural
reading connects the two counts. Consider the two dyads as wholes and
their synthesis is threefold. Distinguish the two terms within each dyad
and the same synthesis is fivefold.

The decisive word here is *principle*. In the [Fourth Lecture](fichte-prolegomena.md#L1357)
Fichte calls the two principles oneness and separation. He describes
[their synthesis a priori](fichte-prolegomena.md#L1380) as bringing both
forth together. Organon takes a further step. **The Principle of Knowing
is a Principle of two Principles, each a Principle of Unity and Difference.**
Each dyad must give an account of what it holds together and what it
distinguishes. The fifth is already at work in how the four are distinguished.

One reading of **DataFrame : BaseFrame** asks how a value belongs to an
identifiable witness. **MetaFrame : LogicFrame** asks how a determination
made under a Model can enter a judgment and on what grounds. In GraphFrame
we want to follow that judgment back to *this very witness* and, if the
witness is corrected, to ask which judgments need reconsideration. Even a single
document can pose the whole problem. The size of the GraphStore is incidental.

| Frame | Question about the claim |
| --- | --- |
| DataFrame | Which values were given for this document? |
| BaseFrame | Which identities and relations lead to the witness? |
| MetaFrame | Under which Model did the Plan admit or refuse the Feature? |
| LogicFrame | What can be asserted in this Language on the evidence of this Corpus? |
| GraphFrame | How do these four determinations belong together, and how can we follow any one back to its ground? |

The fivefold synthesis preserves the threefold articulation of the
Dataset. DataFrame supplies the tables
throughout that articulation. GraphFrame can present the resulting system
of relations as a GraphStore. Neither requires another Pipeline Frame
directory in `.frame/`.

We can already ask [the saved GraphFrame](../src/collections/graphframe/dataset_stage.rs)
which Component owns a proof evidence table. To ask which passage supports
a particular judgment we use [a different view of the same stage](OCULUS-CONTROL-FLOW.md#a-question-about-a-component-or-stage).
The practical test of the fivefold synthesis is whether we can start with
that judgment, recover its particular witnesses and determinations across
the four Frames, then return to the judgment with their identities intact.
The present containment graph answers the ownership question. The complete
return remains an architectural objective.

## What the Kernel commits to

[The declaration in core/idea.rs](../src/collections/dataset/core/idea.rs)
gives both orders the same Rust form, `Triad<T>`. The three Drivers of a
Frame lead back to the same `FrameIdea`. Their stable Component names
address their several contributions. The declaration governs the catalog,
folder layout, driver ownership, verification and saved graph projection.
It prescribes no order of execution.

The Rust API replaces `ConceptDriver::CONCEPT` with `COMPONENT`. A Driver
has a static type identity within the running Kernel. The folder accepts
the nine declared Drivers in their proper Frames and the image under
history. A type that merely reuses a name has no standing there.

The [saved MetaFrame study](../examples.old/dataset_mf_gql_saved.rs) starts
from the Feature Driver, recovers its Idea, reopens all three contributions
and asks GQL questions of them. It then makes the first Model's evidenced
Essence the Seed of the next. This is one concrete way an End becomes a
Beginning. Run it from the repository root.

```sh
cargo run -p gds --example dataset_mf_gql_saved
```

[FrameFolder](../src/collections/dataset/core/folder.rs) preserves the
version 3 layout. Its historical column `concept` names a Component.
`history/image` records a stage. A stage may lack a LogicFrame. Reading
the triad checks each Driver's reconstruction. Verifying the folder also
checks the recorded fingerprints and stage continuity. Neither test
establishes the philosophical correspondence.

**The question for every future Component API** is whether, starting
from one determination of an Object, we can recover the whole Concept
under which it was made and bring the evidence back to bear on it.
