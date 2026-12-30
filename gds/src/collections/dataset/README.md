# Dataset

Dataset is the part of Organon’s Rust kernel where data becomes evidence for a
judgment. A graph query can select documents, a Feature can compute a value
from their text, and Logic can use a grounded judgment about a document to
derive another. Dataset gives you a way to inspect the source, the computation,
and the grounds for the result.

[The Absolute Idea](../../../doc/ABSOLUTE-IDEA.md) states the Ocular Idea
and traces its sources. [The Kernel declaration](core/idea.rs) gives each
Frame one Concept articulated by three Drivers.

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

## Inspect a Feature's mark before Fit

The Model Component of MetaFrame has its own triad. All three moments
work with one `MeaningSchema`, the Model of Form. In the project's reading,
Schema (*indriya*) and Meaning (*artha*) are two sides of that Form.
The Schema gives the capacity for determination. Each licensed path
specifies which Meanings it can hold.

The [Model driver](model/frames.rs) saves the declarations in three tables.

| Model | Form table | How the declaration is used |
| --- | --- | --- |
| [Concept](model/concept.rs) | `form_attributes` | License a path and the Meanings it can hold. |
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
