# Dataset

Dataset is the part of Organon’s Rust kernel where data becomes evidence for a
judgment. A graph query can select documents, a Feature can compute a value
from their text, and Logic can use a grounded judgment about a document to
derive another. Dataset gives you a way to inspect the source, the computation,
and the grounds for the result.

[The Absolute Idea](../../../doc/ABSOLUTE-IDEA.md) states the Ocular Idea
and traces its sources. In [the Kernel declaration](core/idea.rs), three
Frames form the sphere of Oculus and three Components form the sphere of
each Frame. Concept as such, Judgment and Syllogism together form the
sphere of each Component.

[Explore all nine Components](../../../doc/concept-api/index.html) or
[follow one Feature through its three moments](../../../doc/concept-api/README.md).

## Three Frames

| Frame | Components | What it holds |
| --- | --- | --- |
| **BaseFrame** | Node, Link, Path | The data as it appears, the deferred computation, and the path by which it executes. |
| **MetaFrame** | Model, Feature, Plan | The form of the work, the Features to compute, and the Plan that governs admission and execution. |
| **LogicFrame** | Corpus, Language, Logic | Source evidence, its linguistic articulation, and the judgments and inferences drawn from it. |

An analysis can use one Frame, pass a BaseFrame into a MetaFrame Plan, or
turn a realized LogicFrame into a graph for a new BaseFrame query. The
complete cognitive cycle below is one application of the three levels.
[Oculus as a general Analytics framework](../../../doc/OCULUS-CONTROL-FLOW.md)

A `.frame` folder saves Component state across stages. You can resume from the
latest stage, inspect saved objects, and verify the recorded history.
[Frame schema map](../../../doc/FRAME-SCHEMA-MAP.md)

## The Oculus Frame → Component → Concept driver

[The Idea](core/idea.rs) declares which Components belong together.
[The driver](core/frame/driver.rs) lets a caller enter through any Component.
The call `cell.concept()?` returns the declaration of the whole Component.
The name `Concept` in its first moment means Concept as such. Read the
three moments in any order, for example to trace a conclusion back to its
Judgment.

```rust
let cell = OCULUS.cell("feature").unwrap();
assert_eq!(cell.frame.name, "MetaFrame");
let declaration = cell.concept()?;
let [concept, judgment, syllogism] = &declaration.moments;
assert_eq!(syllogism.coordinate(), "UUM");
assert_eq!(judgment.coordinate(), "UUU");
assert_eq!(concept.coordinate(), "UUA");
```

`OCULUS.cells()` visits all nine cells. For a saved stage,
`cell.read(&folder, stage)?` reconstructs the selected contribution.
`cell.frame.read(&folder, stage)?` reconstructs the whole Frame.
Either reading gives the same evidence for that Component.

The order of inquiry is independent of execution. For example, a caller
may inspect a dependent Feature first. Executing that Feature still needs
its providers. Scheduling the Wheels on threads remains future work.

## Inside each Component

All nine directories begin with the same five modules. The Component
holds the state. Its three moments are operations on that state.
The Frames adapter declares which tables can answer each question.

| Module | Example in Corpus |
| --- | --- |
| [component.rs](corpus/component.rs) | CorpusSpec retains the Principle. CorpusFrames forms the Corpus, expands its rules and returns their grounds. |
| [concept.rs](corpus/concept.rs) | LayerForm declares the licensed sorts |
| [judgment.rs](corpus/judgment.rs) | Layer valuation keeps accepted and refused annotations |
| [syllogism.rs](corpus/syllogism.rs) | Counts roll up through the licensed hierarchy |
| [frames.rs](corpus/frames.rs) | The Corpus driver declares and reconstructs the Object tables |

[Direct Collect](../../applications/collections/README.md#collect-a-component-or-one-of-its-moments)
and the Concept graph read the same declarations.

## Query the Concept graph

The [Kernel graph](core/frame/graph.rs) has three Frames, nine Components
and 27 local moments. A, U and M give the position within each triad.
For instance, `UUM` names MetaFrame's Feature in its Syllogism. A moment
has a question and links to the Object Frames its Driver says to consult.
The same table may serve several moments.

### Three lines through one moment

Read the first coordinate down the Frames, the second across the
Components of one Frame, and the third within one Component. Moving from
Node to Corpus keeps the first line and changes the other two.

| Axis | Through Node at `AAA` | Through Corpus at `MAA` |
| --- | --- | --- |
| `FRAME_AXIS` | **Node** · Model · Corpus | Node · Model · **Corpus** |
| `COMPONENT_AXIS` | **Node** · Link · Path | **Corpus** · Language · Logic |
| `MOMENT_AXIS` | **Concept as such** · Judgment · Syllogism of Node | **Concept as such** · Judgment · Syllogism of Corpus |

Corpus occupies the last position down its column and the first across
its row. A Model can license a mark which a Corpus realizes on a text
span. The same annotated Corpus can supply witnesses for Language.
Within Corpus we can ask which LayerForm licenses the mark, whether the
annotation conforms, and which broader sort it therefore witnesses.

Every cell has this third dimension. The last column below describes a
possible further use of a judgment. Its grounds still need to be checked.

| Cell | Concept as such | Judgment | Syllogism |
| --- | --- | --- | --- |
| AA · Node | Available properties | Values on one row | Other rows matching those values |
| AU · Link | Connection defined by a computation | Endpoints of one Link | Reachable Node through that Link |
| AM · Path | Planned pattern | Recorded walk | Ordered Nodes and Links witnessing the match |
| UA · Model | Meanings licensed by the Form | Appropriate mark | Further marks by agreement or subsumption |
| UU · Feature | Proposed determination | Mark of a subject and its standing | Mark as a premise for another Feature |
| UM · Plan | Authored steps | Selected columns and predicates | Broader sort inferred from a premise |
| MA · Corpus | LayerForm and tagset | Annotation checked against the LayerForm | Accepted marks counted under broader sorts |
| MU · Language | Structures and modules | Values for selected witnesses | Predicate interpreted over those witnesses |
| MM · Logic | Theory and formulas | Module admitted or refused | Proof attempt with assumptions and dependencies |

Each axis connects adjacent positions A to U and U to M. Each of the
27 moments lies on three lines. Holding the third coordinate at U, for
example, lets us compare the Judgments of Link, Feature and Language
(`AUU`, `UUU`, `MUU`). Following the local axis through `UUU` gives
the three moments of Feature.

```mermaid
graph LR
    O[Oculus] -->|HAS_FRAME| F[MetaFrame · U]
    F -->|HAS_COMPONENT| C[Feature · UU]
    C -->|HAS_MOMENT| A[Concept · UUA]
    C -->|HAS_MOMENT| U[Judgment · UUU]
    C -->|HAS_MOMENT| M[Syllogism · UUM]
    A -->|MOMENT_AXIS| U
    U -->|MOMENT_AXIS| M
    C -->|HAS_OBJECT_FRAME| T[features]
    C -->|HAS_OBJECT_FRAME| D[dependencies]
    A -->|CONSULTS| T
    U -->|CONSULTS| T
    M -->|CONSULTS| T
    M -->|CONSULTS| D
```

This slice omits the other two axes and the two FeatStruct tables also consulted by Judgment.
The coordinates express membership. They impose no execution order.

```sh
cargo run --locked -p gds --example dataset_concept_graph
cargo run --locked -p gds --example dataset_concept_graph -- /path/to/dataset 0
```

The [example](../../../examples/dataset_concept_graph.rs) queries the cube with GQL.
`OCULUS.concept_graph()?` shows the declaration, including optional tables.
`folder.concept_graph(stage)?` uses the same questions with the tables
actually saved. A stage with BaseFrame and MetaFrame has 18 moments.
LogicFrame adds nine. History supplies evidence outside the triads.
The questions are current Driver declarations, so reopening an older
stage reads its evidence with the current vocabulary.

### Mediation

The [Copula worksheet](../../../doc/FRAME-SPECIAL-OBJECTS-WORKSHEET.md#hegelian-cubical-copula-principle)
suggests asking how a determination becomes operative. In MetaFrame,
`stage.mediation()` and `folder.read_mediation(stage)?` give the same
recorded relations. Query either through `binding_sources()?`.

We can read Feature as the central Copula. Following the middle position
three times gives MetaFrame (`U`), Feature (`UU`), then its Judgment
(`UUU`). The graph lets us locate this Judgment by coordinate and follow
`CONSULTS` to the proposal, its subject, its structural content and its
standing. The mediation graph then shows which proposals reached Plan.

```text
grammar ──conditions──▶ is_proper  ──projects──▶ classify
grammar ──conditions──▶ is_subject
```

Both proposals belong to the Model. The graph example supplies words
and grammatical tags for “Rose picked a rose.” Plan can test whether a word
is a proper noun. The missing `role` column blocks the proposed test for a
grammatical subject. A completed path records admission. For marked row
judgments, `read_judgments` checks agreement with the saved evidence.

## DataFrame → BaseFrame → MetaFrame

Which shipments exceed the receiving depot's limit for one delivery?
Run the [shipment study](../../../examples/dataset_oculus_shipments.rs) in memory.

```sh
cargo run -p gds --example dataset_oculus_shipments
```

| View | What the caller supplies | What becomes visible |
| --- | --- | --- |
| Relational · DataFrame | Depot and shipment tables | The shipment weights and each depot's limit |
| Network · BaseFrame | Node identities, directed Link endpoints and a GQL pattern | Each shipment alongside the limit at its destination |
| Planning · MetaFrame | A Model, proposed Features and a selection Plan | Which computations depend on others, which are admitted and which shipments need review |

`BaseFrame::of(table)` gives one table a scan and a replayable Path. The
network interpretation in this study begins with `KnowledgeGraph::new`,
which checks identities and endpoints. The query keeps the shipment ID.
Two deliveries between the same depots can receive different decisions.

Use `base.inspect()` to borrow the Node's DataFrame, the Link's LazyFrame
and the Path's Plan before handing the result to `Plan::from_base`.
That handoff retains the graph joins for replay.

Before Fit, `meta.dependency_order()` puts `excess_kg` before its reader
`over_limit`. It also includes the proposed `cost` calculation. After Fit,
`stage.admission()` explains why the missing rate column prevented that
calculation. The example queries `stage.mediation().binding_sources()`
with GQL to see which Features actually reached the Plan.

## Model and Module

The Dataset prelude exports the MetaFrame [Model](model/component.rs).
It carries the specification, Form, evidenced essence and Seed force.
For example, a noun seed lets the Model judge a Feature marked as a verb.
A tagger fitted from a Corpus layer is a [LanguageModule](language/module.rs)
of kind `ModuleKind::Tagger`. Its selection and provenance record where
the tagger came from.

## From a Model to a possible Corpus

Can a directory supply a Corpus of files? Consider one entry, the directory
`judgment/`. Its presence defeats the assertion that every entry is a file.
It leaves us free to study the files. The observation stays the same.
What changes is the force of the Seed.

The [Discriminator](model/discriminator.rs) belongs to Form. It judges
whether the proposed principle is viable over the material in a
[ModelTable](model/table.rs). A malformed Form or Seed prevents judgment.
An admitted counterexample remains in the table, addressable by its key.

| Seed force | Viable | Other judgments |
| --- | --- | --- |
| Axiom | Every row supports the Seed and there is at least one row. | A counterexample refuses it. Otherwise incomplete or empty evidence leaves it open. |
| Focus | At least one row supports the whole Seed. | If every row falls outside the focus it is unwitnessed. Missing evidence leaves it open. |

The [Mediator](feature/mediator.rs) belongs to Feature. It answers a
different question. Which determination of this Seed can serve as a
condition for a Corpus layer, and which subjects support it? A source
file witnesses `File` through its particular sort `RustSource`.
[`LayerForm::from_seed`](corpus/concept.rs) carries that branch of the
hierarchy into a proposed layer. The Mediator retains the judgment on the
whole Seed. The layer alone expresses only the selected sort.

### Model is a system of principles. Corpus is a system of rules.

The type system connects the two. Model judges whether a Principle can
govern the material. Corpus takes that Principle as given and develops
the rules for its layers. This is the direction of lowering.

What makes a collection of rules belong together? The Principle governs
the division and gives it a purpose. Consider the difference between
*every entry must be a file* and *take the files among these entries*.
The rule for recognizing a file stays the same. The presence of
`judgment/` defeats the first proposal and leaves the second intact.

The [RuleSet](corpus/rules.rs) of the `kind` layer tells us how to read
an annotation, which sorts it admits, and what follows from each sort.
If an entry is a `RustSource`, it counts as a `File`. We can read this
rule before observing a single entry.

Now reverse the question. On what ground do we count `judgment.rs` as
a file? The example observes a regular file with a `.rs` extension,
records the name and its classification, and applies the rule.
`LayerValuation::witnesses("File")` returns the supporting occurrences,
including the original marks and their derivation. The directory
`judgment/` remains visible among the refusals.

`CorpusFrames::rules()` collects the rules by layer. Its counterpart,
`CorpusFrames::grounds()`, keeps the valuation under each Form. A rule
can have no witnesses. An annotation can also lack a declared rule.
The GroundSet distinguishes these cases. The Forms and observations
are stored in the existing Corpus frames. Both sets are derived on demand.

This is the limit of the example. We can explain **why this mark counts
as a file**. We have yet to explain **how this particular file came to
be**. A rule of classification gives us no history of the work, tools,
and inputs on which it depended. In the proposed architecture that
question of Concrete Existence belongs to GraphFrame. Each condition
can depend on further conditions, and different products can share them.

### Which subjects enter the initial Corpus?

Keep the rule that a `RustSource` counts as a `File`. Now take only files
whose source contains the literal marker `#[test]`. Two files can satisfy
the very same layer rule while only one satisfies the whole Seed.

[`CorpusFrames::from_seed`](corpus/component.rs) takes the Mediator and the
name of the attribute that supplies document text. Each subject supporting
the whole Seed contributes one document. Its Model key becomes the
document's `fileid`. Both key and text must be observed strings. All
observed columns remain in the working Dataset. A value inferred by
agreement can support selection while its observed cell remains empty.

The first layer is ready to judge annotations. It begins with none.
[`MetaFrame::discriminator()`](meta_frame/meta.rs) uses the Model's
original Seed. [`SeedJudgment::accepted_principle()`](model/discriminator.rs)
keeps a contradictory axiom from passing to the Mediator. Open and
excluded rows remain available in that judgment.

The accepted `ModelSpec`, typed Seed and force stay together in
`CorpusSpec::principle()`. The example calls `CorpusFrames::expand_rules`
to add `GeneratedRustSource` beneath `RustSource`. The layer's guideline
changes while the Principle stays fixed. This rule alone supplies no
evidence that any file was generated.

A seeded Corpus saves three additional tables alongside the seven
ordinary Corpus frames. `corpus_model` carries the Model header and force.
`seed_nodes` and `seed_edges` preserve the Seed. Independently curated
corpora can still have no Model. Replaying the original selection requires
the Model's Form and material.

Run [the example](../../../examples/dataset_seed.rs) against this checkout.
It first annotates the entry names using the directory observations.
It then forms a separate Corpus from the more selective Seed and checks
the document identities after reconstruction in memory. The documents
contain the names. The marker check reads the Rust files as text and
makes no claim about which tests run.

```sh
cargo run --locked -p gds --example dataset_seed
```

### What can Language give back to Feature?

The marker selected the documents. Does it belong to the meaning of
`RustSource`? The last part of the example puts that distinction to work.

```text
MetaFrame       LogicFrame
Model        ↔  Corpus         (principle and rules)
ModelSpec    ↔  CorpusSpec
Feature      ↔  Language       (judgment and its witnesses)
FeatStruct   ↔  Structure
```

[`Language::add_feature`](language/component.rs) asks Feature to judge
`[kind=RustSource]` on the selected documents. The Structure keeps the mark
and each answer with its document key and source hash. A missing kind
leaves the answer open. A disputed judgment stops the addition.

After reopening Language in memory, [`Structure::as_feature`](language/structure.rs)
checks those answers against the original Corpus under the receiving
Form. It returns a new row predicate for that sort. Applied to the whole
directory, it recognizes Rust files **without** the test marker too.
The example checks their names against the directory scan.

This return works for a single sort mark. The receiving Form supplies
the cases of the sort. Agreement on the saved documents alone cannot
establish how the original computation would behave on unseen rows.

## Model, Feature and Plan in MetaFrame

In the [worked example](../../../doc/concept-api/README.md#model-and-feature-as-two-forms-of-judgment)
we read Model as **Judgment of Existence** and Feature as **Judgment of
Reflection**. With one occurrence of a word in view, `Model::sort_judgment`
lets us test different predicates. Taking the sort itself as subject,
[`SortJudgment::judge_as`](model/judgment/existence.rs) distinguishes
Positive, Negative and Infinite Judgment. An ordinary negative preserves
a common genus. The two expressions of Infinite Judgment leave either
no shared sphere or only identity. With one predicate in view,
`stage.reflect_feature(name)` lets us vary the subject of the judgment.
Its scope is the observed appearance, and its warrant records the evaluation
mode. Plan as [**Judgment of Necessity**](../../../doc/concept-api/README.md#plan-as-judgment-of-necessity)
asks what follows under the Form. Use `stage.plan_necessity()` to inspect
the categorical, hypothetical and disjunctive judgments. Each Component
still has its own Concept, Judgment and Syllogism.

## Inspect a Feature's mark before Fit

The Model Component of MetaFrame has its own triad. All three moments
work with one `MeaningSchema`, the Model of Form. In the project's reading,
Schema (*indriya*) and Meaning (*artha*) are two sides of that Form.
The Schema gives the capacity for determination. Each licensed path
specifies which Meanings it can hold.

The [Model driver](model/frames.rs) saves the declarations in three tables.

| Model | Form table | How the declaration is used |
| --- | --- | --- |
| [Concept as such](model/concept.rs) | `form_attributes` | License a path and the Meanings it can hold. |
| [Judgment](model/judgment.rs) | `form_relations` | Check the values a mark states and whether related paths can agree. |
| [Syllogism](model/syllogism.rs) | `form_sorts` | Use the hierarchy to find a common subsort and propagate it along agreements. |

A Feature's mark can unify with another mark and still fail Judgment.
For example, adding `[tense='past']` to an empty mark creates no conflict.
If the Form only licenses `pos`, Judgment rejects `tense` as unlicensed.

The [Dhātu 1.18 example](../../../examples/dataset_mf_formation.rs) asks which
of three cases belongs to both the Form Base and the Dharma Principle.
Its taxonomy encodes the two inclusions of *avijñapti* from the
[Kośa workbook](../../../../reality/src/logos/kosa-logic/workbooks/01-dhatu/VAK_1.18-DISTILLATION.md).

```sh
cargo run --locked -p gds --example dataset_mf_formation
```

`form.discriminate(&mark)` keeps the proposed mark and computes what agreement
determines. For a Feature already in a MetaFrame, use `meta.discriminate(name)`.
Both return a [TypedFormation](model/judgment.rs) on success.
Inspect `typed.at("kind")` to see the licensed Meaning, the stated value,
the determined value and its sorts. A licensed path can still have an open
value. An unlicensed path returns `None`.

The example uses the determined sort to build a row predicate. Plan then
checks the Feature on Eye, Feeling and Avijñapti. This separate check lets
you compare the Form's prediction with the actual output.

## Further determination through a Feature

A Model can supply a seed mark. `Model::as_feature` turns a single sort test
into a row predicate. It includes subsorts and keeps the mark with the test.
The answer can now serve as a ground for another judgment.

| Feature | What can we ask? | Where to look |
| --- | --- | --- |
| [Concept as such](feature/concept.rs) | Which inputs does this operation need and what does it add? | `Feature::read_columns` and `added_columns` |
| [Judgment](feature/judgment.rs) | What is asserted of the Model or tested on each row? | `JudgmentInput::discriminate` reads the proposed mark under a Form. `FeatureEntry::discriminate` reads a saved one. |
| [Syllogism](feature/syllogism.rs) | Which earlier judgment supplies the new determination? | `JudgmentInput::derive_under` retains the provider. `with_row_mark` states a separate claim for the result. |

Plan checks admission and records dependencies. A row test stays local to
the rows. An admitted computation can still disagree with its own mark.

In the [worked example](../../../doc/concept-api/README.md), **Rose picked a
rose**. We supply a proper-noun tag for the first word and a common-noun
tag for the last. Both words satisfy the predicate `[tag=Noun]`. Each does
so through a different middle term.

```sh
cargo run --locked -p gds --example dataset_mf_marks
```

The [example](../../../examples/dataset_mf_marks.rs) uses
`Model::combine` to take the union of two predicates. It gives the result
its own mark with `with_row_mark`. Plan retains a separate inference
from each premise. The last word shows why one premise can leave a
conclusion open while another establishes it.

The difference `Noun − ProperNoun` picks out the final word. It witnesses
the failure of the converse. `Model::combine` also supports intersection
and symmetric difference. Both predicates must share a Form and apply to
the same rows.

### What must survive a stage?

The three moments give us a practical test for persistence. After reopening
a stage, we should be able to ask what a Feature was, what it claimed, and
through which other Features it reached that claim.

| Question | What the folder keeps | What it can answer |
| --- | --- | --- |
| Which Feature? | `mf/feature/features` keeps identity, name and position. `mf/model/model_features` binds the ID to the Model and records a named Seed and its force. | Two Features with identical marks still have distinct identities. A provider can be a row test without seeding the receiving Model. |
| What did it claim? | `featstruct_nodes` and `featstruct_edges` hold structural content by Feature ID. The Feature row gives subject, requirement, modality, admission and any refusal ground. Model holds the Form. | Read a mark under that Form, including a mark the Plan refused. |
| Through what mediation? | `dependencies` records reader and provider names. The Base Path keeps the lowered expressions for executed Features. | The graph identifies providers. The expression distinguishes A minus B from B minus A. |
| What happened? | The Base Node holds the final rows. Seed history holds the input check, any carried Seed and any changed result. | Compare each available Boolean answer with its sort test. Retain challenges to the initial Seed even when a filter removed those rows. |

Use `folder.verify()?` to check the stored fingerprints, then
`folder.read_judgments(stage)?` to reconstruct the [report](plan/judgment.rs)
without running the Plan. Row numbers refer to the saved appearance.
A projected-away column leaves the judgment unevaluable. A standalone
Feature Component needs the corresponding Form and rows for this comparison.

Replaying and inspecting have different requirements. [Restore](core/folder.rs)
recovers admitted additive expressions by matching Feature names to output
columns. A refused computation has no executable record. History's Image
records provenance, but restore does not rebuild a typed mediator from it.
To recover the authored derivation from Feature alone, we would need its
operation, ordered operand IDs and output bindings. The existing dependency
graph alone cannot supply those facts.

## BaseFrame GQL Component API

The [Frame API](base_frame/api.rs) brings the Rust GQL vocabulary and the
three Components together. Given a `KnowledgeGraph` named `graph`, find
each citation and keep the identity of the Link that supports it.

```rust
use gds::collections::dataset::base_frame::api::{
    gql_return, matching, node, outgoing, BaseFrame, Statement,
};

let citations = matching(node("a"), [outgoing("r", node("b")).with_type("CITES")]);
let query = gql_return!(citations; r.id as witness, b.id as cited);
let statement = Statement::new(query, graph.sources());
let base = BaseFrame::gql(&statement, None, None)?;
let replay = base.path().collect()?;
assert!(replay.dataframe().equals(base.node().dataframe()));
```

| Starting point | Frame operation | What it does |
| --- | --- | --- |
| Bound Statement | `BaseFrame::gql(&statement, args, signal)` | Resolves providers and arguments for this run and honors cancellation. |
| Local pattern and sources | `BaseFrame::match_pattern(&query, &sources)` | Lowers the pattern into a Link and collects it. |
| Deferred Link | `BaseFrame::collect_link(link)` | Derives the Path and collects its Node. |

Each operation returns a BaseFrame. The [Node](node/component.rs) exposes
the rows, the [Link](link/component.rs) retains the deferred computation,
and the [Path](path/component.rs) can replay the plan. The
[API tests](../../../tests/base_frame_api.rs) check parallel citations,
query arguments, cancellation and replay.

Shell registers `analytics.gql` for execution. The
[control flow](../../../doc/OCULUS-CONTROL-FLOW.md#control-in-the-current-kernel)
shows how native Statements and Dashboard queries reach this API.

### Link as a Transcendental Feature

What survives a change of subjects? In the [Link example](../../../examples/dataset_bf_link.rs),
GQL reads the Oculus declaration graph. The first three relationships go
from Link to Feature, one for each moment. We mark the one for Judgment.

```rust
let link = first.node().with_properties(vec![
    col("moment").eq(lit("Judgment")).alias("is_judgment"),
]);
let feature = link.as_feature()?;
```

The Path can replay the original computation. The Feature carries the
same expression to other rows. In the example those rows connect Feature
to Language. The Model supplies the claim `[moment=Judgment]` against
which to check the new answers. GQL then follows both marked Links.

The example asks three different questions. Each GQL answer is itself a
BaseFrame, so a further query can use it.

| Graph | Question |
| --- | --- |
| Live Directory | Where are Link identity, Feature status and the Language witness declared? |
| Realized MetaFrame | Which Feature did the stage admit? |
| Realized LogicFrame | Which documents witness that Feature's answers? |

Here each Link id becomes a document key and its moment name becomes
the text. A query follows the Language Module through its judgment
and values to the corresponding document witnesses.

What happens when the Module returns to the whole Oculus?
[`Structure::as_feature`](language/structure.rs) checks the three witnesses
against the Form and compiles a fresh predicate from the mark.
The [return to BaseFrame](../../../examples/dataset_bf_link.rs#L218)
applies it to all 27 moments in a virtual graph.

We can now recognize Judgment in two ways. The predicate reads the name.
GQL follows two consecutive Links on the same axis and takes the middle
of the three moments. On the Moment axis the two readings agree at all
27 positions. Each Component contributes one Judgment. Only Feature's
Judgment also occupies the middle of the Frame and Component axes.
The example reads its coordinate, `UUU`, after finding that intersection.

[`Link::as_feature`](link/component.rs) accepts one named, row-wise
addition directly over a table. It refuses to discard a filter, join or
earlier computation. [`LinkColumn::property_stream`](link/object.rs)
batches an already materialized column in occurrence order. Each batch
has the same fields as the record cursor's `properties()`, including
the Link id. The full records retain the endpoints for traversal.

```sh
cargo run --locked -p gds --example dataset_bf_link
```

### What grounds a Judgment?

The [Ground example](../../../examples/dataset_bf_ground.rs) reverses the
question. Can the graph recognize Judgment without reading a moment's name?
On the Moment axis, only the middle has both a predecessor and a successor.
The Model checks that structural test against the declared name.

GQL reads the Feature dependencies back from the stage. The same
`is_judgment` that receives two determinations supplies a third, `is_center`.
Each of the 27 questions in the Oculus is a Corpus document. Language can
carry the checked judgments into a Structure.

Keep the Plan fixed and change one condition at a time. Withhold the
predecessor column and the dependent computations stop. Restore it and
change the center's name in a copy of the input. The center still computes,
but the Form disputes the answer and Language refuses it on that ground.

```sh
cargo run --locked -p gds --example dataset_bf_ground
```

### A Feature can supply a relationship to the next MATCH

Which invoice lines need a second look? In the [invoice example](../../../examples/dataset_bf_invoice.rs),
two lines each point to a purchase order line. The first MATCH brings
the billed and agreed prices together on each Link. A Feature compares
them. The next MATCH can already ask about `same_price`.

```rust
let same_price = Feature::additive("same_price", col("billed").eq(col("agreed")));
let checks = Link::match_pattern(&query, &lines)?.with_feature(&same_price)?;
let checked = directory::graph_sources(
    directory,
    ("/schemas/Line", lines.nodes),
    ("/schemas/PriceCheck", checks.graph_links()?),
)?;
```

The Directory checks both output schemas before either query collects
the line items. The open `PriceCheck` declaration requires a Boolean
`same_price` and lets the Link keep both prices as evidence. The second
MATCH returns the original line IDs and the relationship that paired them.
For external data, `checked.collect_graph()?` also reads the rows to
validate unique IDs and endpoints.

Change the second invoice price in the in-memory sample. The order says
1250 cents. An unknown price needs review for a different reason than a
known discrepancy. Before printing, the example reopens the Path from
its in-memory frames and checks that replay gives the same rows.

```sh
cargo run --locked -p gds --example dataset_bf_invoice -- 1350
cargo run --locked -p gds --example dataset_bf_invoice -- 1250
cargo run --locked -p gds --example dataset_bf_invoice -- missing
```

`Node::with_feature` starts with materialized rows. `Link::with_feature`
continues a deferred computation. Both use Plan's additive checks. The
Model still owns judgment under a Form. To save the computed relationships
alongside their computation, call `materialize_column()?` on the mutable
Link before requesting its frames.

### The Directory Dataset

The [Directory](../../../doc/DIRECTORY.md) stores its type declarations as a
BaseFrame. The [writer](../../../examples/dataset_directory.rs) creates it
once. [Populate](../../bin/directory_populate.rs) derives Models, Features,
Plans and LogicFrame records from the declarations and Component sources.

Read the saved declarations from Rust with the [discovery example](../../../examples/dataset_directory_discover.rs)
or open the [Type System](../../../Directory/README.md).

```sh
cargo run -p gds --example dataset_directory_discover
```

## Run a complete cognitive cycle

Run the example from the repository root.

```sh
cargo run -p gds --example dataset_bf_path_query
```

Which references from a reading list are ready for review? BaseFrame follows
`REFERENCES` links. MetaFrame computes and displays the Features that determine
which notes pass the review rule. LogicFrame carries the selected note with its
Corpus evidence. The example replays the combined Path to reproduce the result.
[Example source](../../../examples/dataset_bf_path_query.rs)

## MVC language study

[Define the MVC vocabulary](../../../examples/dataset_mvc/README.md) in a
Dataset, then reopen it to judge two GDSL programs. Compare a read-only
directory with a Contact editor and inspect the recorded TypeScript.

## Experimental Design

The [citation study](../../../Doctrine/WORKBENCH.md#does-the-counting-rule-change-every-citation-count)
uses the Kernel to test the conceptual validity of a comparison. In the
[design of experiments](https://www.itl.nist.gov/div898/handbook/pri/section1/pri11.htm),
an investigator chooses a factor to vary and a response to measure. Here
the intervention changes how a Model counts the same graph evidence.
The result describes the effect of that rule on this population.

- [Plan](plan/experiment.rs) takes two distinct scalar levels licensed by
  the Model Form. Each level becomes a required Feature with a mark.
  The response must depend on the factor through admitted Features.
  A requested sort needs a compatible declared promise. Numeric values
  alone cannot establish the meaning of a count.
- [MetaFrame](meta_frame/experiment.rs) prepares two alternatives over
  the same source and resolves both output schemas before Fit. Inspect
  `review()` and `trials()` before choosing `run()`. Use named
  Features for computation and `project` for column selection. Raw Plan
  expressions that can replace columns are refused.
- Fit returns two ordinary materializations. Each retains its own
  admission, Feature marks and replayable Path. They are siblings.
  If saving the trials with `FrameFolder::write_stage`, use separate
  histories. The design and comparison are in-memory results.
- The comparison BaseFrame has `unit`, `baseline`, `variant` and
  `changed`. Each input unit needs a unique, non-null string or integer
  identity. Both trials must retain every unit and every declared
  control value. Empty populations and missing controls prevent a
  comparison. Both stages remain inspectable. A null or non-finite
  response leaves `changed` unknown. Equality uses Polars' exact comparison.

[Executable checks](../../../tests/metaframe_experiment.rs) cover source
identity, subsumption, refusals, and evidence after Fit.

### Factorial designs

The [Logic of Experience exercise](../../../Doctrine/WORKBENCH.md#logic-of-experience)
asks how a zero mean effect can coexist with counterexamples. The
[RustScript study](../../../examples/dataset_mf_plan_factorial.rs) uses a
full crossing of two rules on three token occurrences.

1. **Specify the question.** `ExperimentalDesign::factorial` names one
   unit column and one response. Each `factor` takes distinct levels of
   one kind, drawn from text, integer or Boolean values. Use `hold` for
   fixed source columns and `requiring` for a semantic response sort.
   Declare a question with `test_invariance(factor)` before collecting data.
2. **Inspect the design.** `trial_count()` computes the product of the
   level counts. `matrix(&form)` checks every joint assignment against
   the Model Form and returns a BaseFrame. Even individually legal levels
   can violate an agreement when combined. Trial IDs start at zero.
   The first factor varies fastest, following
   [standard order](https://www.itl.nist.gov/div898/handbook/pri/section3/pri3331.htm).
   Preparation is eager and defaults to at most 4,096 trials. Set
   `trial_limit(n)` on the design to change that bound.
3. **Bind and review.** Optionally use `population(&roster)` to check
   the source against independently selected IDs. Otherwise the input
   defines the population. `model.factorial(design, &env)` checks every
   trial. Each factor must reach the response through admitted Features.
   Inspect `review()` and `trials()` before choosing `run()`.
4. **Examine the evidence.** Fit retains a separate stage for each
   assignment. Lost units, changed controls, or a broken text promise
   on the response or an upstream provider prevent comparison. The stages
   remain available. On success, join `evidence.observations()?` to the
   matrix on `trial` to recover each observation's factor settings.

The [evidence API](plan/factorial.rs) separates questions specified in
the design, returned by `judgments()`, from an exploratory
`invariance(factor)`. Both compare every pair of levels for the same
unit at each fixed setting of all remaining factors. A factor with *k*
levels requires *k(k − 1)/2* comparisons per unit and setting.

| Evidence on this population | Judgment |
| --- | --- |
| At least one observed difference | `Refuted` |
| No observed difference and some comparisons unknown | `Undetermined` |
| Every comparison observed and equal | `Supported` |

For two levels per factor and complete, finite numeric or Boolean
responses, `effects()` computes every main effect and interaction using
[Yates’ algorithm](https://www.itl.nist.gov/div898/handbook/eda/section3/eda35i.htm).
The first level receives sign −1 and the second +1. For each term,
multiply the signs of its factors and subtract the negative group's mean
from the positive group's mean. Each unit has equal weight. Boolean
responses count as 0 or 1. These estimates describe the observed
population. Generalization, significance and the choice of a subsequent
experiment remain open. [Factorial tests](../../../tests/metaframe_factorial.rs)
include a known three-factor interaction and a mixed-level study.

## Oculus

Call the level you need with an [OculusHandle](oculus.rs). Both direct calls
take Rust IR and can run in memory without Shell, a plugin or a FrameFolder.

| Call | Input | Result |
| --- | --- | --- |
| `eye.gql(&statement, None, None)?` | GQL Statement with graph sources, optional arguments and cancellation | BaseFrame with Node, Link and replayable Path |
| `eye.sml(&meta, &env, EvalMode::Fit)?` | Prepared Model, Feature and Plan with their execution environment | MetaFrame materialization with the appearance, admission decisions and history |

Here SML names the internal MetaFrame IR. A Plan can start from a Dataset.
To continue a GQL query with its Path intact, supply `Plan::from_base(base)`
when preparing the MetaFrame. For a Corpus-bound evaluation pass the prepared
MetaFrame directly to `LogicFrame::open`. It checks source identity before
running the Plan.

To inspect an existing LogicFrame, bind a new Statement to
`logic.stage_sources()?` and run it with `eye.gql`. The query returns
a BaseFrame and leaves the stage available for further questions.
[Independent calls and explicit composition](../../../tests/oculus_frames.rs)

GraphFrame can submit the same work through TaskD. Bind native inputs with
`OculusPipeline::with_analysis`. The Shell Components `analytics.gql`,
`analytics.sml`, `analytics.hol` and `analytics.inspect` can exchange
named Frame objects in the run’s Dataset.
[Shell Analytics over native Objects](../../../doc/OCULUS-CONTROL-FLOW.md#shell-analytics-over-native-objects)

For a registered workflow, `eye.mediate` returns a Concept receipt.
The NLP example follows
Corpus evidence through Feature evaluation and into Language and Logic. Its
saved stages show which Features the Plan admitted or refused and what Logic
derived from the admitted judgments.
[Oculus example](../../../fixtures/collections/dataset/dataset_oculus/README.md)
