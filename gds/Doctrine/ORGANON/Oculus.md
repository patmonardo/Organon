# Oculus

## The Eye of Determination and Reflection

Read [The Idea of Oculus](IDEA-OF-OCULUS.md) for a first deduction of the
three Frames from the question of Meaning, Purpose and Method. The account
below describes their Components and the development of the architecture.

## Status

This document preserves the governing ideas of Oculus and the earlier plan that brought them into the Organon. Its philosophical formulas describe the project's rationale and direction; they are not, by themselves, claims that the full movement is implemented. The later phases and questions are retained as a historical design agenda, to be read alongside the current orientation below.

The principal layer of this account is **Logic**, with the Kernel mediating the empirical field and the Agent receiving the Oculus result and undertaking reflective orchestration. Its target is **rationale coherence** together with conceptual validity. Empirical adequacy, reflexive consistency, and dialectical mediation remain joint obligations: evidence must be testable, the return to grounds intelligible, and contradictions available for mediation.

### Current orientation

The MetaFrame holds `<Model, Feature, Plan>`; the LogicFrame holds `<Corpus, Language, Logic>` in relation to the BaseFrame and MetaFrame. BaseFrame and MetaFrame are co-processes: Path and Plan belong to the reciprocal formation and realization of the determination. `Language Module` remains a meaningful object within Language; it should not replace Language as the name of the LogicFrame Component.

The current `OculusHandle` mediates a determinate request through a Dataset and returns a Concept receipt. Its DataFrame mediation also returns the Dataset and output DataFrame. The source-grounded `dataset_dsl_oculus` example produces and saves a learning stage. MetaFrame and LogicFrame stage inspection expose graph sources; the LogicFrame view includes Corpus, Language, and Logic evidence. GQL over these sources and Polars results provide the working route for inspection. These capabilities are beginnings of the account below, not evidence that the entire reciprocal movement or Absolute Reflection is automated.

Presentation of an Oculus Result is seeing; the Agent receiving that Result is the Seer. Reflection in the project concerns Marks and Paths and their Essential Relations: it asks after the grounds and relations of a determination, including its Beginning and Middle, not only its End. An inference or a classification alone does not establish that this reconsideration has occurred.

The original document proposed a name for this capability:

> **An Organon Dataset is a Dataset equipped with an Oculus Feature.**

`OrganonDataset` is a conceptual name in this document, not the name of a current Rust type. `OculusHandle` currently mediates requests through `DatasetOrb`; DatasetOrb itself is a speculative architectural posit, not the established foundation of Oculus. Whether the conceptual name should become a type or remain a description is an open design question.

Practically, this begins from familiar computational objects: tabular datasets, graph datasets, statistical learners, corpora, language models, and logical constraints. Architecturally, however, the Organon Dataset is not reducible to any one of those species. It is a Dataset capable of sensing its empirical field through Features, relating those Features to a Model, forming a Plan, and enclosing the resulting Concept within a MetaFrame that preserves its Principle and rationale.

The shortest formula is:

$$
\boxed{
\text{OrganonDataset}
=
\text{Dataset}
+
\text{OculusFeature}
}
$$

## 1. The Oculus Principle

The Oculus is a living aperture between a Principle and its determinate field. It is not merely a viewer, query API, metrics dashboard, or observation hook. It provides a Dataset with the capacity to:

1. receive or select a field;
2. articulate what is sensed as Features;
3. recognize the Model expressed through those Features;
4. generate a Plan from the same Feature Grammar;
5. observe the result of execution;
6. return the result to the Model as evidence, correction, or confirmation;
7. preserve the grounds and conditions of this movement as a Reasoned Concept.

The Oculus therefore enacts a reciprocal movement:

$$
\text{Model}
\overset{\text{Feature Grammar}}{\longleftrightarrow}
\text{Field}.
$$

The **determinative** direction (earlier called generative) proceeds from a Principle through a Model and Features to a Plan and its Result:

$$
\text{Principle}
\rightarrow
\text{Model}
\rightarrow
\text{Feature}
\rightarrow
\text{Plan}
\rightarrow
\text{Result}.
$$

The **reflective** direction (earlier called recognitive) returns from the Result through Evidence and Features to the Model and the standing of its Principle:

$$
\text{Result}
\rightarrow
\text{Evidence}
\rightarrow
\text{Features}
\rightarrow
\text{Model}
\rightarrow
\text{Principle standing}.
$$

This bidirectionality is essential. Without it, the system is either an abstract ontology that never reaches the field or an empirical learner that cannot state the Principle of what it has learned.

In the project's Kantian framing, determinative judgment proceeds from the universal toward the particular; reflective judgment proceeds from the particular toward the universal. The two directions are moments of one Power of Judgment, not two independent systems. The return may confirm, qualify, contest, or leave the standing of a Principle open; a Result does not establish necessity merely by agreeing with a Plan.

The **Absolute** is the fine line between these directions. **Absolute Reflection** is the discernment of that line: whether and how the determination proceeding from Principle and the recognition returning through evidence meet in the certainty of necessity. This is the project's guiding philosophical determination, not a claim that a receipt, provenance record, or successful test already proves such certainty. The line must be discerned in the concrete relation of a determination to its grounds and evidence.

## 2. Frame, DataFrame, and the Three Frames

### 2.1 Frame

A Frame encloses and relates determinations. The three Frames below each hold a distinct triad of Components; they are related moments, not interchangeable names for one table or a sequence of nine operations.

### 2.2 DataFrame

[DataFrame](../REFERENCES/dataframe/dataframe.md) is the root DSL.
Its Components are Frame, LazyFrame and Plan. Frame presents named Series,
LazyFrame composes expressions, and Plan exposes the computation for inspection
and replay. `GDSDataFrame` wraps the Polars table. A standalone program can
begin and end with this Object. Dataset takes up these powers in its own
Components.

### 2.3 BaseFrame

BaseFrame holds `<Node, Link, Path>`. In the current Learning view, Node holds the DataFrame appearance, Link holds deferred Feature computation, and Path holds the lowered execution plan. A DataFrame supplies addressable rows, columns, values, and transformations within this architecture; it is not the whole BaseFrame.

BaseFrame asks:

> What determinations appear, what relations articulate them, and what Path realizes their traversal or computation?

The empirical field can be presented through tables and graph sources. Path and Plan meet in the work of forming and realizing a determination: a MetaFrame Plan can explicitly continue a BaseFrame Path.

The [BaseFrame reference](../REFERENCES/dataset/baseframe.md) follows Node, Link and Path from graph matching into Polars execution. [Exemplar 034](../EXEMPLARS/dataset/034-baseframe-gql.md) asks what counts as an observation when a single Token has several analyses, and why the answer matters for statistical language modeling.

BaseFrame and MetaFrame are co-processes: BaseFrame articulates the field and its paths; MetaFrame articulates the Model, Features, and Plan through which the field is determined. Their reciprocity is a governing direction, not a claim that every return has already been automated.

### 2.4 MetaFrame

A MetaFrame does not mean a DataFrame containing metadata. It is the Principle-processing enclosure of a Concept.

The elementary Rational Concept is:

$$
\boxed{
\text{Concept}
=
\langle
\text{Model},
\text{Feature},
\text{Plan}
\rangle.
}
$$

The MetaFrame encloses this triad together with the Principle that generates and justifies it:

$$
\boxed{
\text{MetaFrame}
=
\operatorname{Enclosure}
\left(
\Pi,
\langle M,F,P\rangle
\right).
}
$$

Its output is a Reasoned Concept:

$$
\boxed{
\operatorname{MetaFrame}
(\text{Principle},\text{Concept})
=
\text{ReasonedConcept}.
}
$$

A Concept states that a Model, Feature Grammar, and Plan belong together. A Reasoned Concept preserves why they belong together, what Grounds and conditions mediate them, what evidence supports them, and how execution returns to the Principle.

The MetaFrame answers:

> What Principle generates and justifies this articulation?

In this direction MetaFrame is becoming a **Science of Principles**: not merely the assertion of a first principle, but the inquiry into how a Principle generates determinations, how their grounds are mediated, and what standing the Principle has in their return. This is a philosophical direction for the project, not a claim that the present MetaFrame has completed that science.

### 2.5 LogicFrame

LogicFrame holds `<Corpus, Language, Logic>` and relates the BaseFrame–MetaFrame dyad. Corpus provides the field of sources, Language articulates its formal and linguistic determinations, and Logic admits and relates them under its grounds and constraints. The current LogicFrame also retains formulas, proof attempts, refusals, and stage history. Its work makes determinations available for logical interpretation and judgment; it does not by itself establish the complete reflective return to Principle.

### 2.6 Required distinction

The initial implementation must preserve the following distinction:

| Object | Primary responsibility |
|---|---|
| `Frame` | Enclose a determinate semantic event or relation |
| `DataFrame` | Present and transform tabular determinations within the field |
| `BaseFrame` | Hold Node, Link, and Path as the field's appearance, computation, and plan |
| `MetaFrame` | Enclose the rational genesis of a Concept |
| `LogicFrame` | Relate BaseFrame and MetaFrame while holding Corpus, Language, and Logic |
| `Dataset` | Govern a field of empirical objects and operations |
| `OrganonDataset` | Earlier conceptual name for a Dataset with Oculus sensing and rational return |

The MetaFrame must not become a universal dumping ground for configuration, provenance, metrics, and arbitrary metadata. Every field admitted to it must contribute to Principle-processing, rational justification, practical realization, or empirical return.

## 3. Model–Feature–Plan as Concept

The Rational layer is triadic:

### Model

The Model is the invariant rationale of a Dharma In Itself. It states what is to remain self-identical through varying empirical presentations.

$$
\boxed{
\text{Model}
=
\text{Rationale of the Dharma In Itself}.
}
$$

The Model is not identical with a fitted statistical object. A statistical model may serve as an empirical expression of a Model, but the Organon concept is wider: rules, ontologies, logical theories, semantic frames, learned functions, and hybrid structures may all express Models.

### Feature

A Feature is not merely a property or input column. It is a Mark that encloses a conditional sequence and thereby functions as a Ground of Cognition.

$$
\boxed{
\text{Feature}
=
\text{conditional sequence enclosed as a cognitive Ground}.
}
$$

For example:

$$
C_1\rightarrow C_2\rightarrow C_3
\quad\mapsto\quad
F.
$$

The Feature lifts a distributed chain of conditions into one addressable determination. Its implementation must therefore be capable of retaining more than a value. A Feature may require:

- semantic identity;
- domain and range;
- conditions of applicability;
- constraints and dependencies;
- evidence or observations;
- provenance;
- modal standing when operating in the conditioned field;
- relation to a Model;
- practical consequences for a Plan.

### Plan

The Plan is the singular realization of the Concept. It transforms the Feature Grammar into an executable or evaluable sequence.

The Plan is not an arbitrary task list appended to a Model. It must be generated or constrained by the same Features through which the Model becomes empirically intelligible:

$$
\boxed{
\text{what the Model means}
=
\text{the conditions the Plan must realize}.
}
$$

### Organic unity

The three moments form one Concept:

$$
\boxed{
\text{Model}
\overset{\text{Feature}}{\longleftrightarrow}
\text{Plan}.
}
$$

Model is the theoretical side, Plan the practical side, and Feature the mediating Transcendental Schema. The identity of Theoretical and Practical Reason is therefore executable rather than merely asserted.

## 4. The Transcendental Schema as Feature Grammar

The key theoretical result is:

> **The Transcendental Schema is a Feature Grammar.**

A taxonomy places finished objects under a classificatory genus. A Feature Grammar governs the lawful generation of determinate structures from semantic constraints.

$$
\text{Taxonomy}:
X\in A\lor X\in B.
$$

$$
\text{Feature Grammar}:
F_1+F_2
\overset{\text{constraints}}{\longrightarrow}
F_3.
$$

The Feature Grammar is the Middle that does not appear as one more Feature. It encloses the possibility and valid relations of the Features it generates:

$$
\boxed{
\text{Grammar}\neq F_{n+1};
\qquad
\text{Grammar}
=
\operatorname{Enclosure}(F_1,\ldots,F_n).
}
$$

The resulting Feature Structure is a determinate cognitive enclosure:

$$
\boxed{
\text{FeatStruct}
=
\operatorname{Enclosure}(F_1,F_2,\ldots,F_n).
}
$$

An Oculus does not merely read a Feature Structure. It knows how the structure was generated, what Model it expresses, and what Plan follows from it.

## 5. Primary NLP and the Meaning-Only Pipeline

The first Organon pipeline is NLP-first because its initial objects are articulated meanings rather than presumed physical things. This does not reduce the Organon to text processing. It gives the system a controlled domain in which Names, Marks, Grounds, conditions, and transformations are explicitly available.

The primary movement is:

$$
\boxed{
\text{Name}
\rightarrow
\text{semantic Features}
\rightarrow
\text{constraint propagation}
\rightarrow
\text{Form}
\rightarrow
\text{Meaning Known}.
}
$$

“Meaning-only” means that the first rational generation need not borrow its validity from an already identified external object. Meaning supplies constraints that can be unfolded and tested for consistency, consequence, opposition, and closure.

The empirical field remains indispensable. The return path tests whether a rationally generated Feature Grammar recognizes and transforms actual singulars. The NLP-first pipeline is therefore the beginning of the Organon, not its empirical limit.

## 6. Corpus, Language, and Logic

LogicFrame holds three Components:

```text
LogicFrame = <Corpus, Language, Logic>
```

This triad is a differentiated unity, not a claim that every use follows one fixed sequence. LogicFrame relates these Components to the BaseFrame–MetaFrame dyad: the field and its determination become available for linguistic articulation and logical judgment.

### 6.1 Corpus

Corpus holds the source-grounded field in which determinations can be examined. The current Corpus contains sources, documents, annotations, and a working Dataset. Its tabular presentations make the field addressable without making a source identical to a table. Source identity and provenance matter when a determination is returned to its grounds.

### 6.2 Language

Language holds Language Modules. A Module can collect linguistic analysis and its provenance; a Language Structure supplies a value for Logic's structural operations. Language is the Component; a Module is an object within it. Neither should be confused with a statistical language model, and `LM` is not the name of this Component.

The present LogicFrame has a bridge from an admitted, fully realized Feature to a Language Structure. That bridge requires a completed Fit stage and a Feature that produces the corresponding column. It is a concrete passage from MetaFrame to Language, not a general identity between Feature and Language.

### 6.3 Logic

Logic evaluates submitted Language against Corpus evidence. The current implementation records admitted Modules and their dependency relations; LogicFrame retains the submitted Language and its refusals. Logic also provides structural compatibility operations and supports formulas and proof attempts. These are determinate operations, not a claim that every philosophical question of grounding has already been decided.

### 6.4 The Frames in relation

| Frame | Components | Question |
|---|---|---|
| BaseFrame | Node, Link, Path | What appears, and through what relations and paths? |
| MetaFrame | Model, Feature, Plan | What determination is formed, and by what Principle is it intelligible? |
| LogicFrame | Corpus, Language, Logic | What can be articulated and judged in relation to the Corpus? |

The Components occupy corresponding places in their Frames, but correspondence is not identity. In particular, a Model is not a Corpus, a Feature is not Language, and a Plan is not Logic. The realized Feature-to-Structure bridge is one explicit connection; the broader reciprocity among Frames remains work to articulate and demonstrate.

### 6.5 Seeing and reflective return

Oculus presents a Result; the Agent receiving it is the Seer. GQL views of Component and stage sources, together with Polars results, make evidence and relations inspectable. The reflective question follows the Result through evidence, Features, and Model to the standing of the Principle. It concerns Marks, Paths, and Essential Relations, including the Beginning and Middle of the determination.

Inspection, admission, and proof traces can supply material for that return. They do not automatically establish a reconsideration of Essential Relations or the certainty of necessity. A result may support, qualify, contest, or leave a determination open.

### 6.6 NLP and source-grounded work

NLP remains central because philosophical sources distribute decisive Marks and conditions across terms, propositions, arguments, and commentaries. Tokenization, annotation, parsing, and other linguistic operations help make those materials addressable; source and witness distinctions must remain available to judgment. The object is not fluent text alone, but an inspectable passage from source through determination to evidence.

## 7. The Oculus Feature

The Oculus Feature is the capability by which an ordinary Dataset becomes an Organon Dataset.

### 7.1 Working contract

The first implementation should treat Oculus as a composable capability rather than require immediate inheritance from a new monolithic root class.

Conceptually:

```text
OrganonDataset = Dataset + OculusFeature
```

The Oculus Feature should eventually support the following operations, though exact API names must follow repository inspection:

```text
observe(field)        -> observations
sense(observations)   -> feature evidence
frame(evidence)       -> semantic frames
model(frames)         -> model recognition or proposal
reason(model)         -> reasoned concept / metaframes
plan(concept)         -> plans
act(plan)             -> results
reflect(results)      -> model confirmation, revision, or contradiction
```

This is a rational lifecycle, not a commitment to a single synchronous method chain.

### 7.2 Minimum obligations

An Oculus-equipped Dataset must be able to answer:

1. What field is being observed?
2. What counts as a Feature in that field?
3. What conditions and Grounds does the Feature enclose?
4. Which Model is expressed or proposed?
5. Which Plan follows from that Model–Feature relation?
6. What evidence was produced by execution or observation?
7. How does the evidence return to the Model?
8. What Principle makes the completed Concept rationally intelligible?

If an implementation cannot answer these questions, it may still be a useful Dataset or learner, but it is not yet an Organon Dataset.

### 7.3 Sensing is not passive ingestion

Sense capability does not mean adding input adapters. Sensing is Feature articulation. The Oculus selects, discriminates, frames, and relates an observation to a possible Model.

$$
\text{raw field}
\rightarrow
\text{observation}
\rightarrow
\text{Feature evidence}
\rightarrow
\text{Model recognition}.
$$

The selection itself must be represented where it materially affects the result. An Oculus should be able to distinguish what the field supplied from what its own Feature Grammar made visible.

## 8. Species of Organon Dataset

The root abstraction should permit multiple empirical species.

### GML Dataset

A GML Dataset emphasizes graph structure, relational Features, paths, neighborhoods, topology, message passing, and graph-level learning. GraphFrames and property-graph stores can become empirical extensions of the root Dataset rather than redefine it.

An Oculus-equipped GML Dataset must see not only nodes and edges but the Feature Grammar by which a graph expresses a Model and supports a Plan.

### Statistical Learner Dataset

A statistical learner emphasizes distributions, estimators, fitted functions, loss, uncertainty, prediction, and evaluation. It is one empirical species of Model expression.

The Oculus must prevent the fitted function from being silently equated with the rational Model. It should preserve:

- the empirical function learned;
- the Feature Grammar under which it is interpretable;
- the Model proposed or supported;
- the conditions limiting that recognition;
- the Plan generated from the recognized structure.

### NLP Dataset

The NLP Dataset is the initial privileged species because it directly exposes Names, expressions, semantic Frames, Features, and constraint-bearing relations. It is the primary route for bootstrapping the Organon’s own rational vocabulary.

### Hybrid Dataset

The long-term Organon Dataset should support hybrid fields in which text, tables, graphs, logical constraints, and learned functions coexist. Hybridization must occur through explicit Feature mappings and MetaFrame relations, not through an untyped bag of artifacts.

## 9. Existing Tier Alignment

The working Organon tiers remain useful:

| Tier | Components | Oculus interpretation |
|---|---|---|
| Frames | `Frame`, `Series`, `Expr` | Articulated semantic and computational appearances |
| Rational | `Model`, `Feature`, `Plan` | The Concept proper |
| LogicFrame | `Corpus`, `Language`, `Logic` | Sources, linguistic articulation, and logical judgment |

The MetaFrame does not simply become a fourth row. It encloses the Rational triad through its Principle and relates that triad to the Frames and Empirical tiers.

$$
\boxed{
\text{MetaFrame}
=
\text{Principled enclosure of Rational Concept and empirical return}.
}
$$

The Oculus Feature is the operational capability by which a Dataset participates in this enclosure.

## 10. Principle Processing

Ordinary data processing transforms values:

$$
X\rightarrow Y.
$$

Statistical learning attempts to learn a function:

$$
F(X)=Y.
$$

Principle processing makes the complete relation visible:

$$
\langle X,F,Y\rangle,
$$

and then asks what invariant Model makes (F) intelligible as a Feature-bearing function rather than an accidental mapping.

$$
\boxed{
\text{Principle Processing}
=
\text{recognition of the Model through the known function and its field}.
}
$$

The MetaFrame must therefore retain the distinction among:

- observed input;
- observed or generated output;
- inferred or known function;
- semantic Features making the function intelligible;
- Model proposed as invariant;
- Plan justified by the Model;
- Principle enclosing the completed relation.

This is more than statistical learning. A learner may discover (F). The Oculus must determine how (F) becomes a moment of a Reasoned Concept.

## 11. Modality and the Conditioned Field

The empirical Dataset necessarily operates through modal standings:

- possible Feature configurations;
- actual observations;
- necessary constraints;
- contingent outcomes.

The MetaFrame must represent modality where it is required by the field without confusing a modal determination with the Principle itself.

The Principle is not another modal value. It is the Ground from which modal alternatives become intelligible. The Oculus should therefore be able to preserve the distinction between:

```text
principial determination
modal projection
empirical actuality
```

This prevents a possible model, an actual fitted artifact, or a necessary constraint from independently claiming the standing of the Principle.

## 12. Original Implementation Agenda

The phases below preserve the original agenda. They are not a current implementation checklist; consult the current orientation and code before taking a phase as unfinished work or an existing contract.

### Phase 0 — Repository reconnaissance

Before editing code:

1. locate the current `Dataset`, `DataFrame`, `Frame`, `Model`, `Feature`, `Plan`, `Corpus`, `Language`, and `Logic` implementations;
2. identify protocols, abstract bases, mixins, registries, and extension points already in use;
3. trace how Dataset wraps or delegates to Polars/DataFrame operations;
4. identify the present graph and statistical-learning extensions;
5. locate tests defining public behavior;
6. record naming conflicts, especially any existing `MetaFrame`, `Oculus`, or `Feature` concepts;
7. make no architectural rename until the dependency surface is known.

Deliverable: a short architecture map and a minimal insertion point for Oculus capability.

### Phase 1 — Formalize the contracts

Define the smallest stable contracts for:

- `ReasonedConcept`;
- `MetaFrame`;
- `OculusFeature`;
- Feature evidence;
- the Model–Feature–Plan relation;
- empirical return or reflection.

Prefer protocols or interfaces where multiple implementations are expected. Do not force every Dataset species into one storage representation.

Deliverable: types plus contract tests, without broad behavioral implementation.

### Phase 2 — NLP-first reference path

Implement one complete meaning-only path using existing NLP/Frame machinery:

```text
expression
-> semantic frame
-> features and constraints
-> model recognition
-> plan
-> result
-> reflection
-> metaframes / reasoned concept
```

Choose a compact example whose semantic constraints genuinely generate consequences. Avoid a toy that merely copies labels between structures.

Deliverable: one end-to-end executable Oculus cycle.

### Phase 3 — Dataset capability composition

Equip a Dataset with Oculus capability through the least invasive composition mechanism supported by the repository. Candidate forms include:

- protocol implementation;
- mixin;
- delegated component;
- registered capability;
- typed feature bundle.

Do not decide among these before Phase 0. The governing requirement is behavioral:

```text
Dataset + OculusFeature -> OrganonDataset
```

Deliverable: an existing Dataset species gaining Oculus behavior without losing ordinary Dataset semantics.

### Phase 4 — GML species

Apply the same contract to a graph field:

- map graph observations to Feature evidence;
- preserve relational and topological Grounds;
- relate graph-level learned functions to rational Models;
- generate or evaluate a Plan;
- return evidence into the MetaFrame.

Deliverable: a GML Dataset that demonstrates why Oculus is more than a statistical learner.

### Phase 5 — Statistical learner species

Integrate a fitted statistical function while preserving the distinction among learner, Model, Features, and Principle.

Deliverable: a statistical learner whose predictions can be enclosed in a Reasoned Concept with explicit limitations and Grounds.

### Phase 6 — Hybrid Organon Dataset

Allow NLP, tabular, graph, logical, and learned evidence to participate in one MetaFrame through explicit mappings.

Deliverable: a small hybrid demonstration, not an immediate attempt at a universal platform.

## 13. Testing Requirements

Every implementation phase should test both directions.

### Determinative direction (generative)

```text
Principle -> Model -> Features -> Plan -> Result
```

Tests should establish that the Plan is constrained by the Model’s Feature Grammar rather than manually attached.

### Reflective direction (recognitive)

```text
Result -> Evidence -> Features -> Model -> Principle standing
```

Tests should establish that empirical return can confirm, contradict, qualify, or revise a Model.

### Negative tests

Include cases where:

- observations underdetermine the Model;
- Features conflict;
- a Plan violates a constraint;
- a fitted function lacks a rational interpretation;
- multiple Models explain the same evidence;
- modality is confused with Principle;
- a MetaFrame lacks sufficient Grounds to call its output a Reasoned Concept.

### Invariant

The core invariant is:

> No Reasoned Concept without an explicit path from Principle through Model–Feature–Plan and an explicit empirical return appropriate to its claims.

## 14. Non-Goals for the First Return

Do not begin by:

- creating a universal metaphysical superclass;
- renaming the entire existing platform;
- forcing all datasets into graphs;
- equating statistical models with rational Models;
- treating metadata as MetaFrame content;
- building a GUI before the contracts work;
- implementing every modality;
- encoding the complete philosophical system before one end-to-end cycle succeeds;
- claiming that architectural analogy proves the philosophical Principle.

The first success criterion is modest but decisive: one Dataset should acquire an Oculus Feature and complete a traceable cycle from Meaning through Feature Grammar to Plan, result, reflection, and Reasoned Concept.

## 15. Decision Log

The following record the original design decisions. Read implementation claims, especially item 5, as design aims subject to code inspection:

1. `MetaFrame` means Principle-processing enclosure, not metadata frame.
2. `Concept = <Model, Feature, Plan>`.
3. `ReasonedConcept = MetaFrame(Principle, Concept, Grounds, evidence, return)`.
4. Feature is a conditional Ground of Cognition, not merely an attribute.
5. The Transcendental Schema is implemented as a Feature Grammar.
6. Theoretical and Practical Reason share one Feature Grammar.
7. The primary reference implementation is NLP-first and meaning-only.
8. Empirical singulars return through Feature evidence to Model recognition or revision.
9. GML and statistical learning are species of Organon Dataset behavior, not the root definition.
10. An Organon Dataset is a Dataset equipped with an Oculus Feature.
11. The earlier proposed `LM` overloading is retired: Language is the LogicFrame Component, and Language Modules are objects within it.
12. Source-grounded linguistic analysis remains important to the Oculus.
13. Agents and statistical language models do not replace explicit, inspectable linguistic and logical determination.

## 16. Original Questions for Code Inspection

These questions record the starting point of the earlier investigation; several now have partial answers in the current orientation above.

1. Does `MetaFrame` already exist, and if so, can its semantics be raised without breaking callers?
2. Is Oculus best represented as a protocol, capability, component, or Feature species?
3. Does the existing `Feature` object retain conditions and Grounds, or only values and labels?
4. Where should Feature Grammar constraints live?
5. Is `Plan` currently descriptive, executable, or both?
6. What object should own empirical return and revision?
7. Can a Dataset expose multiple Oculus views over the same field?
8. How should competing Models and underdetermination be represented?
9. Which existing Frame/Series/Expr operations already implement part of the schema?
10. What is the smallest genuine end-to-end semantic example already supported by the repository?
11. How should Language Modules preserve their distributed Corpus conditions without duplicating source data?

## 17. Governing Formula

The Oculus Project begins from one architectural formula:

$$
\boxed{
\operatorname{OculusDataset}
=
\operatorname{Dataset}
\left[
\operatorname{MetaFrame}_{\Pi}
\left(
\langle
\operatorname{Model},
\operatorname{FeatureGrammar},
\operatorname{Plan}
\rangle
\right)
\right].
}
$$

In words:

> **An Organon Dataset is a Dataset equipped with an Oculus Feature through which a Principle generates, observes, and recognizes a Model–Feature–Plan Concept as a Reasoned Concept.**

This is the implementation target for the return to the Organon.
