# Meaning and Form in the Oculus Pipeline

Status: architectural posit and study guide, not an implementation contract or a completed philosophical derivation.

Layer: Kernel and Logic, with Agent mediation. Target: conceptual validity and rationale coherence, grounded in empirical adequacy. This document concerns the Dataset/Oculus Components and the Frames that hold them; it does not replace the alignment charter or the existing Frame protocols.

## Central posit

The Oculus pipeline advances Meaning. Every Component participates in its determination, and an advance requires a Rule: a ground for what the Component may do and how its result is judged. The pipeline serves Form by carrying it into further determination. This is a design claim to develop and test, not a claim that every existing operation already achieves a dialectical advance.

The earlier proposal distinguished two children of Model Form.

```text
Form
├── Meaning
└── Rule
```

Meaning concerns what is disclosed and determined; Rule concerns how determinations are related, constrained, judged, or advanced. These are working distinctions, not yet exhaustive definitions. A Rule must be made determinate in its Component and operation; it is not automatically a formal inference rule, an executable program, or a Kantian judgment form. The proposed two-child Form is a Kośa-oriented posit; its exact textual grounding remains to be studied.

## The Model Component in the Kernel

Schema and Meaning are two sides of one Form. In MetaFrame, the Model Component
expresses that Form through one [`MeaningSchema`](../src/collections/dataset/model/concept.rs).
Concept declares what a path can mean. [Judgment](../src/collections/dataset/model/judgment.rs)
determines whether a Feature's mark is admissible under those declarations.
[Syllogism](../src/collections/dataset/model/syllogism.rs) draws out what follows
when the Form requires paths to agree.

For example, suppose two paths describe the same noun. One says *proper*
and the other says *plural*. The agreement requires one value for both.
If the declared hierarchy supplies *proper plural noun* as their common
subsort, the Model can determine both paths while retaining the original
mark. The [three Form tables](../src/collections/dataset/model/frames.rs)
store the declarations needed to repeat that determination.

## Components advance; Frames know

A Component performs the determinate work of advancing Meaning under Rule. A Frame, as the project's Idea-oriented enclosure, holds and relates its Components and knows their advancement: it supplies their context, retains their determinations and grounds, and exposes the resulting relation. In this architectural posit the Frame does not itself advance Meaning; an apparent Frame operation must be understood through the Component that performs its substantive act.

This is an ownership principle, not a claim that existing Frame methods already respect it. Frame APIs currently construct, coordinate, invoke, and retain results, and some contain substantive bridge logic. Their acting Component and any unresolved ownership must be examined case by case. “Know” names the Frame's project role; it does not imply consciousness or a completed implementation of knowledge.

| Frame | Held members | Role in the movement |
| --- | --- | --- |
| BaseFrame | `<Node, Link, Path>` | Holds and relates the Components of the data-facing base. Their learning-view objects are respectively the DataFrame appearance, deferred computation, and lowered plan. A KG-grounded beginning of Meaning is a question for study, not an established genesis. |
| MetaFrame | `<Model, Feature, Plan>` | Holds and relates Model Form, Feature determination, and Plan mediation; knows the stage through its materialization and grounds. |
| LogicFrame | `<Corpus, Language, Logic>` | Holds and relates evidentiary, linguistic, and logical determinations; knows their relation to the MetaFrame and BaseFrame. |

The Frames are levels, not extra Components that independently perform the movement. Node, Link, and Path each have a BaseFrame Component and graph-facing objects; those representations should not be conflated.

## The Components

These descriptions state their intended participation in evolving Meaning. They do not imply that each relation below is already implemented as a complete dialectic.

| Component | Participation in the advance of Meaning | Rule and present evidence |
| --- | --- | --- |
| **Node** | Gives the base a determinate appearance in which content can be encountered and further determined. | The BaseFrame Node Component owns the stage's DataFrame appearance. How graph-facing nodes initially carry Meaning and Rule remains to be studied. |
| **Link** | Relates determinations and participates in their mediated development. | The BaseFrame Link Component owns deferred Feature computation. The separate graph-facing Link object represents a directed relation; the connection between these roles needs study. |
| **Path** | Carries an ordered movement through determinations toward a result. | The BaseFrame Path Component owns the lowered execution plan. The separate graph-facing Path is a directed walk, not itself an execution plan or proof. |
| **Model** | Determines a Form for what a faculty may disclose. | Concept, Judgment and Syllogism share one `MeaningSchema`. |
| **Feature** | Articulates determinate content and operations under Model Form. | A Feature's structural mark can be judged for appropriateness; its operations are subject to admission and execution. |
| **Plan** | Mediates the admission, ordering, and execution of Features in relation to the Model and their data-facing appearance. | Plan uses the Model's Form in preparation and judgment. The proposal that Plan is the Form in its doing needs further demonstration. |
| **Corpus** | Gives evidentiary body to determinations through Documents and annotations, under forms by which those annotations can be read. | `LayerForm` can derive a licensed sort and taxonomy from Model Form; a layer valuation reads the annotations under it. This is a partial passage, not the whole schema transferred. |
| **Language** | Articulates linguistic determinations and their structural content, grounded in Corpus and capable of judgment by Logic. | A `Structure` wraps a `FeatStruct`; Feature judgments can also be lifted into Language modules with document values. This does not yet make the whole Feature accessible through Structure. |
| **Logic** | Judges Language and articulates consequences under determinate grounds. | It admits modules against Corpus, evaluates Structures under a supplied Model Form, and supports first-order readings from Corpus layers. These paths are not yet one complete interpretation of lifted modules as first-order denotations. |

A Component's Rule must be identified in the concrete operation. We must not assume that a shared name establishes the same rule at each level, or reduce the pipeline to empirical optimization.

## Mediation, advance, and truth

The working correspondences are `Model : Corpus`, `Feature : Language`, and `Plan : Logic`, within their respective Frames. The posit is that these relations advance Form and Meaning, and that their mediation makes their grounds intelligible. They are not established sublations merely because the pairs or their data structures exist.

In Hegel's account of method, further determination is also a return into ground. This is one movement with distinguishable moments, not a forward operation plus an independently appended label. A `TruthOf` relation is a proposed way for Organon to articulate what a movement has established; it must be grounded in the movement, not asserted by naming it. Hegel's argument is a philosophical source for the direction, not proof that a particular software operation realizes it. See [The Absolute Idea](https://www.marxists.org/reference/archive/hegel/works/hl/hlabsolu.htm) and [With What Must Science Begin?](https://www.marxists.org/reference/archive/hegel/works/hl/hlbegin.htm).

For each claimed passage, investigate:

1. What Meaning and Rule enter, and which Component owns them?
2. What does the acting Component determine, preserve, refuse, or transform?
3. What evidence and grounds does the Frame retain and relate?
4. How does the result make the earlier determination intelligible as grounded?
5. What would establish a sublation or a `TruthOf` claim, rather than a copy, wrapper, or asserted correspondence?

In particular, `LayerForm` deriving from `MeaningSchema` and `Structure` wrapping `FeatStruct` are current mechanisms to study, not proofs by themselves that Corpus sublates Model or Structure sublates Feature content. Plan:Logic as mediation of both movements remains a posit.

## Beginning and invariants

The initial appearance of Meaning may be a knowledge graph grounded in BaseFrame. Determine what is given there as Meaning, what is operative as Rule, and how Model Form arises; do not assume a fully articulated Model Form at the beginning. Taxonomy and provenance may be related to this lineage, but their common genesis and ownership remain open.

The pipeline must preserve all three alignment invariants:

- **Empirical adequacy:** determinations and data-facing claims have operational evidence and can be tested.
- **Reflexive consistency:** the acting Component, governing Rule, and grounds of a judgment can be explained.
- **Dialectical mediation:** tensions and refusals are retained for determination and possible revision, rather than suppressed or declared resolved.

Current implementation details and Frame persistence are documented in [Frame levels and Feature algebra](ADR-2026-11-12-FRAME-LEVELS-AND-FEATURE-ALGEBRA.md) and the [alignment charter](../../docs/ALIGNMENT-CHARTER-STATISTICAL-REFLECTION.md). Where a current API and this posit differ, report the difference before changing either.
