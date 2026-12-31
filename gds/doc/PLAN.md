# Plan and MetaFrame

**Kernel · conceptual validity.** Start at [MetaFrame::process](../src/collections/dataset/meta_frame/meta.rs#L276),
follow one call into [Plan::evaluate](../src/collections/dataset/core/stage.rs#L235),
then come back to [the stage record](../src/collections/dataset/core/history.rs#L37).
Core groups the work shared by the Frames in three files. [Stage](../src/collections/dataset/core/stage.rs)
runs and inspects one execution. [Image](../src/collections/dataset/core/image.rs)
records its Feature decisions and encodes the eight Image tables.
[History](../src/collections/dataset/core/history.rs) handles continuation,
Fit evidence and Seed records. FrameFolder still writes and verifies the saved files.

**The Transaction has ended. The Process has not.** In this design, MetaFrame
carries the Process. It delegates bounded procedures to its Plan. In Rust the
boundary you can inspect today is a **stage**. A successful stage returns a
value with a record. The caller chooses what to carry forward. There is no
automatic commit, rollback or durable log of failed calls.

[Directory example](#follow-one-plan-from-the-directory) ·
[Call sequence](#inside-one-stage) ·
[Fit and Predict](#how-the-process-continues) ·
[Persistence](#reopen-a-plan) ·
[Cleanup](#where-to-work-during-cleanup)

## Choose an entry point

| I want to… | Call | What I get |
|---|---|---|
| Inspect proposals before running | [`meta.review()`](../src/collections/dataset/meta_frame/analysis.rs) | Modalities, grounds, dependencies and intended execution order |
| Use the Plan's bound source | [`meta.materialize(&env, mode)`](../src/collections/dataset/core/stage.rs#L53) | A stage over the full input or a preview |
| Supply a BaseFrame for one call | [`meta.process(&base)`](../src/collections/dataset/meta_frame/meta.rs#L276) | A full stage, including the resulting BaseFrame and grounds |
| Revise the Model from observations | [`meta.fit(&observations)`](../src/collections/dataset/meta_frame/meta.rs#L320) | A new MetaFrame with a reconsidered seed and `last_fit()` |
| Apply the current Model | [`meta.predict(&cases)`](../src/collections/dataset/meta_frame/meta.rs#L338) | The resulting BaseFrame. Use `process` to keep the record too |
| Establish a predicate through Plan | [`Plan::fit(&component, &observations)`](../src/collections/dataset/plan/prediction.rs#L23) | A fitted MetaFrame reusable across populations |
| Apply it and keep the grounds | [`Plan::predict(&fitted, &cases)`](../src/collections/dataset/plan/prediction.rs#L32) | A prediction stage with its own admission and judgment reports |
| Establish and apply in one round | [`Plan::fit_predict(&component, &observations, &cases)`](../src/collections/dataset/plan/prediction.rs#L41) | The same two calls in sequence |

**`EvalMode::Fit` means use the full input.** Both `process` and `predict` use
it. Only the separate operation `MetaFrame::fit` takes the evidenced essence
back into a revised MetaFrame. This distinction matters when reading callers
whose local helper is also called `fit`.

For a standalone tabular operation,
[`Plan::eval_dataset`](../src/collections/dataset/plan/component.rs#L605)
downloads and collects directly. It bypasses Model preparation and Feature
admission. An `InferSubsort` step needs the MetaFrame route above.

## Follow one Plan from the Directory

Open [`fields()`](../src/bin/directory_populate.rs#L80). The question is
which field comes first in each schema. GQL supplies a BaseFrame of fields.
The Model is `/schemas/Field`. A Feature computes the Boolean column
`is_first_field` from `position == 0` and makes a judgment about each row.
The Model uses that Feature as its seed with `SeedForce::Focus`.

```rust
let plan = Plan::from_base(source)
    .named("directory.first_fields")
    .select_where("is_first_field")
    .project(["id", "name", "position"]);
```

The Feature owns the expression. The Plan names its result, filters on it,
then leaves the Boolean column out of the projection. Look in
`stage.admission()` to see that the Feature ran even though the final
BaseFrame has no `is_first_field` column.

The [Directory's `fit` helper](../src/bin/directory_populate.rs#L142)
materializes the bound source. It compares the result count with the number
of zero positions counted on the input and rejects any Feature refusal.
**The caller sets that last condition.** A general stage can succeed with
refusals and explain them.

### Follow the same example on disk

In a populated [Directory](DIRECTORY.md), follow these rows in the Data view.
The links use the standalone reader on port 3387.

| Table | Follow |
|---|---|
| [model_spec](http://127.0.0.1:3387/schemas/MetaFrame/model/model_spec?view=data) | `/schemas/Field` references `directory.first_fields` by `plan_id` |
| [model_features](http://127.0.0.1:3387/schemas/MetaFrame/model/model_features?view=data) | The link to `is_first_field` carries role `seed` and force `focus` |
| [features](http://127.0.0.1:3387/schemas/MetaFrame/feature/features?view=data) | The Feature has subject `row`, modality `Contingent` and status `admitted` |
| [plan_spec](http://127.0.0.1:3387/schemas/MetaFrame/plan/plan_spec?view=data) | Find `directory.first_fields` by `id` |
| [steps](http://127.0.0.1:3387/schemas/MetaFrame/plan/steps?view=data) | For that Plan, step 0 selects on `is_first_field`. Step 1 projects |
| [columns](http://127.0.0.1:3387/schemas/MetaFrame/plan/columns?view=data) | Step 1 has three columns in order, `id`, `name`, `position` |
| [inferences](http://127.0.0.1:3387/schemas/MetaFrame/plan/inferences?view=data) | This Plan declares no subsort inference |

## Inside one stage

Read [`meta_frame/meta.rs`](../src/collections/dataset/meta_frame/meta.rs) alongside
[`core/stage.rs`](../src/collections/dataset/core/stage.rs). The indentation below
shows which call is still waiting for a result.

```text
MetaFrame::process(base)                       bind a copy for this call
  MetaFrame::materialize(env, Fit)
    MetaFrame::materialize_over                validate the seed binding
      Plan::evaluate                           check the source and input evidence
        Plan::prepare_stage                    obtain the lazy input
          Plan::plan_stage
            execute_essence_in                 try the Features in dependency order
            resolve_inferences                 check the premises under the Form
            download                           lower to GDSPlan
            return PlanResult                  decisions, inferences and GDSPlan
        Path::collect                          produce the Node
        analyze_judgments                      assess the resulting appearance
        return PlannedStage
      check_admission                          enforce required bindings
      append StageRecord to a copy of lineage
      return MetaFrameMaterialization
```

### Before the call

[`MetaFrame::build`](../src/collections/dataset/meta_frame/meta.rs#L123) calls
[`Plan::prepare`](../src/collections/dataset/plan/prep.rs#L373). The seeded
constructor first resolves the seed by Feature ID. Both routes reach
`Plan::bind_prepared`, which checks identities, constructs the
[Feature dependencies](../src/collections/dataset/plan/dependency.rs) and
binds the Model and Feature names to the Plan. MetaFrame retains the resulting
`ModelEssence`, Plan and dependencies together.

Changing the [Form or seed force](../src/collections/dataset/meta_frame/meta.rs#L213)
asks Plan to reconsider the prepared Features.
[`MetaFrame::prepare_counts`](../src/collections/dataset/meta_frame/additive.rs#L91)
shows how a caller can compare two Forms over the same proposals.

A cycle stops construction. A contradictory mark can survive preparation as
`Impossible`. This lets execution account for the missing Feature later.

### While Plan has control

1. [`evaluate`](../src/collections/dataset/core/stage.rs#L235) fingerprints the
   full source before limiting a Preview. It checks the seed on the stage input
   before a filter can hide counterexamples.
2. [`execute_essence_in`](../src/collections/dataset/plan/exec.rs#L285) tries
   providers before readers. [`admit_feature`](../src/collections/dataset/plan/component.rs#L57)
   checks that a Feature only adds columns, avoids collisions and resolves
   against the current frame. Execution stores outcomes in proposal order.
3. [`plan_stage`](../src/collections/dataset/plan/component.rs#L95) resolves
   each [subsort inference](../src/collections/dataset/plan/syllogism.rs)
   against an admitted row judgment and the Form's taxonomy. It substitutes
   expressions into a copy so the authored inference survives for inspection.
4. [`download`](../src/collections/dataset/plan/component.rs#L839) produces
   a lazy `GDSPlan`. [`evaluate`](../src/collections/dataset/core/stage.rs#L280)
   builds the Link from the Feature-expanded input and the Path from the
   downloaded plan. Collecting the Path yields the output Node. These three
   become the returned BaseFrame.
5. Plan compares judgments with the appearance, realizes the image and
   computes the [evidenced essence](../src/collections/dataset/core/stage.rs#L345).
   Only applied **Model** marks can extend the seed. A row finding stays
   scoped to its rows. A successful fit alone establishes no formal entailment.

### When control returns to MetaFrame

[`materialize_over`](../src/collections/dataset/core/stage.rs#L61) checks
required prediction and seed Features, including their providers. It converts
the internal `PlannedStage` into the public result and its history. A refusal
can become an error here. An unresolved projection can already have failed
inside Plan. Either error returns without a new `StageRecord`.

For a successful `stage`, use [`stage.inspect()`](../src/collections/dataset/core/stage.rs#L637)
for an overview. Then choose the evidence that answers your question.

| Question | Where to look |
|---|---|
| Did the Feature run? Why was it refused? | [`stage.admission()`](../src/collections/dataset/core/stage.rs#L455) and [`stage.history_refusals_frame()`](../src/collections/dataset/core/history.rs#L144) |
| Did the observations agree? | [`stage.judgments()`](../src/collections/dataset/core/stage.rs#L391) and [`stage.judgment_warrant(name)`](../src/collections/dataset/core/stage.rs#L397) |
| Which conclusions follow under this Form? | [`stage.plan_necessity()`](../src/collections/dataset/plan/judgment/necessity.rs) |
| Did an added column keep its promised sort? | [`stage.broken_promises()`](../src/collections/dataset/core/stage.rs#L415) |
| Which Features connected the Model to the Plan? | [`stage.mediation()`](../src/collections/dataset/core/stage.rs#L542) |
| What came out and what produced it? | `stage.base()`, `stage.meta_frame()` and [`stage.history()`](../src/collections/dataset/core/stage.rs#L476) |

## Plan as Judgment of Necessity

The [worked example](concept-api/README.md#plan-as-judgment-of-necessity)
starts with two `infer_subsort` steps. Use their **output names** to
inspect the current stage.

| Judgment | What warrants the answer |
| --- | --- |
| Categorical | The recorded inclusion of the specific sort in the general sort under this Form's taxonomy. It survives a projection that drops the result column. |
| Hypothetical | The checked Feature premise and the inference column on this appearance. A true premise warrants the conclusion. A false or missing premise leaves it open. |
| Disjunctive | Two or more branches on one attribute under one genus. Each proper subsort must occur in exactly one branch. The report names overlaps and omissions, including unobserved sorts. |

These are readings of the current Plan's inferences. They preserve the
existing Plan steps, storage format and modality decisions. A successful
division establishes coverage under the declared taxonomy. The grounds
for choosing that taxonomy remain a separate question.

## How the Process continues

Three different kinds of order matter when moving code between the Frame
and the Component.

| Order | Owner | What passes forward |
|---|---|---|
| Providers before readers | [FeatureDependencies](../src/collections/dataset/plan/dependency.rs#L242) | Added columns and the grounds for allowing or blocking readers |
| Authored operations within a stage | [Plan](../src/collections/dataset/plan/component.rs#L25) | Each operation works on the preceding result. `Plan::chain` appends steps over the first source |
| Successive Fit and Predict rounds | [FunctionPlan::run](../src/collections/dataset/plan/prediction.rs#L214) | Each round fits on its own observations. Its prediction supplies the next cases |

The [two-round test](../src/collections/dataset/plan/prediction.rs#L307) follows
`Token → Word → Class`. The first fit covers three tokens and the second
covers two words. The cases are just `t2` and `t3`. Both predict `judgment`
and then `J`. Each round retains its own fit record and prediction stage.

The [BaseFrame](../src/collections/dataset/base_frame/base.rs#L22) is how
the two rounds communicate. The first round adds `word` to the cases. The
second reads `word` from that result and adds `class`. Only the BaseFrame
passes forward. The caller can inspect both records through `run.rounds()`.

### Fit once and predict twice

[`Determination`](../src/collections/dataset/plan/determination.rs#L14) gives
Model, Feature, DerivedFeature and MetaFrame a common interface. Each supplies
its own Fit. All four return a MetaFrame that Plan can apply to new cases.

```rust
let fitted = Plan::fit(&component, &observations)?;
let first = Plan::predict(&fitted, &first_cases)?;
let second = Plan::predict(&fitted, &second_cases)?;
```

Each prediction calls `process` on the same fitted MetaFrame. Read the fit
through `first.meta_frame().last_fit()` and the prediction through
`first.history()`. A [refused prediction](../src/collections/dataset/plan/determination.rs#L74)
leaves the fit available for another call.

The [modality test](../src/collections/dataset/meta_frame/meta.rs#L991)
shows what changes. The Feature still doubles a value. Fit incorporates
its Model mark `[pos='noun']` into the seed. Plan reconsiders the same
Feature as Necessary and the fitted Model restricts prediction to nouns.
An unmarked Feature contributes no such mark.

**Fit history and appearance history can differ.** A fit informs the Model
even when its output never becomes the prediction input. For an explicit
continuation, [`stage.then(...)`](../src/collections/dataset/core/history.rs#L114)
carries the stage history and evidenced essence into a new MetaFrame.
`then_from` lets the caller choose a seed. Both begin with the materialized
Dataset. To preserve a BaseFrame's existing query Path, use
[`Plan::from_base`](../src/collections/dataset/plan/component.rs#L144) or
`process(&base)`. When `process` receives a BaseFrame whose fingerprint differs
from the preceding End, it clears inherited lineage for that call.

For an application of this distinction, see how
[`MembershipModel`](../src/collections/dataset/meta_frame/membership.rs)
retains a fitted predicate for new populations.

## Reopen a Plan

The Directory above stores standalone Component tables. A numbered stage
also has a BaseFrame Path and history. Choose which object to recover.

| Object | Read it through | What survives |
|---|---|---|
| Authored Plan | [PlanFrames](../src/collections/dataset/plan/frames.rs) and [PlanSpec](../src/collections/dataset/plan/spec.rs) | Name, ID and ordered steps. `bind` takes a new source |
| Executed computation | [`folder.read_plan(stage)`](../src/collections/dataset/core/folder.rs#L1176) | The lowered `GDSPlan` from the BaseFrame Path |
| Inputs for rebuilding a MetaFrame | [`folder.restored(stage)`](../src/collections/dataset/core/folder.rs#L1634) | The Model, seed, Form, PlanSpec and admitted Features recovered from saved expressions |

`PlanSpec` can rebind `Project`, `SelectWhere` and `InferSubsort`.
Expression steps and the hints `Split`, `Batch` and `DataOp` are saved as
`Raw(kind)`. One raw step prevents binding the whole declaration.
`is_feature_based()` only checks for raw expressions, so use
`spec.unrestorable()` to diagnose binding. A sequence of Fit and Predict
rounds has no representation in the [four Plan tables](FRAME-SCHEMA-MAP.md#object-frame-inventory).

## Rust API changes

Core now exports `ImageFrames` in place of `model::ImageFrames`. The
`meta_frame` module still exports the stage and history result types.
The saved Image and Seed tables remain under `history/image` and `history/seed`.

Use `plan::PlanResult` for the former `PlannerResult`. Match source,
inference and resolution failures directly on `plan::PlanError`. The
`PlannerError` wrapper and `DesignError::Planner` variant are gone.
Experimental trials report these failures through `DesignError::Plan`.

## Where to work during cleanup

The following are maintenance recommendations. The current code still
crosses these boundaries in a few places.

| Change | Start here | Preserve |
|---|---|---|
| What is admitted | [decision.rs](../src/collections/dataset/plan/decision.rs), [exec.rs](../src/collections/dataset/plan/exec.rs) | One account of every applied or refused Feature and its ground |
| What carries into another call | [history.rs](../src/collections/dataset/core/history.rs#L61) | Source binding, fitted seed and continuous history remain distinguishable |
| A new operation | [runtime.rs](../src/collections/dataset/plan/runtime.rs), [component.rs](../src/collections/dataset/plan/component.rs#L810), [spec.rs](../src/collections/dataset/plan/spec.rs), [frames.rs](../src/collections/dataset/plan/frames.rs) | Define validation, lowering, reporting and whether the step can be restored |
| Form review or experimental trials | [form.rs](../src/collections/dataset/plan/form.rs), [experiment.rs](../src/collections/dataset/plan/experiment.rs), [factorial.rs](../src/collections/dataset/plan/factorial.rs) | [MetaFrame](../src/collections/dataset/meta_frame/experiment.rs#L113) can ask Plan to prepare and review a trial before running it |
| Typed functions and relations | [prediction.rs](../src/collections/dataset/plan/prediction.rs), [relation.rs](../src/collections/dataset/plan/relation.rs), [membership.rs](../src/collections/dataset/meta_frame/membership.rs) | Each prediction retains its domain checks and witnesses |
| Reports and anchors | [report.rs](../src/collections/dataset/plan/report.rs), [concept.rs](../src/collections/dataset/plan/concept.rs), [image.rs](../src/collections/dataset/core/image.rs) | [GraphFrame](../src/collections/graphframe/rational_language.rs#L279) consumes Plan anchors and principle metadata |

**First cleanup candidate.** Follow `PlanResult.admitted` from
[`plan_stage`](../src/collections/dataset/plan/component.rs#L95).
It derives names from `applied`. The [stage](../src/collections/dataset/core/stage.rs#L281),
[judgment analysis](../src/collections/dataset/plan/judgment.rs#L279) and
[trial review](../src/collections/dataset/plan/experiment.rs#L400) each reconstruct
`Admission` from execution actions. Compute it once and let inference,
review and recording consult the same decision. Check public callers of
`PlanResult` before changing its fields.

**Separate execution hazard.** Strict `Plan::lower` returns an error for
unresolved inference. The [lazy](../src/collections/dataset/base_frame/lazy.rs#L100)
and [streaming](../src/collections/dataset/base_frame/streaming.rs#L64) adapters
can reach a [panic](../src/collections/dataset/plan/component.rs#L870) for
that step. Keep inference under the Model's Form when changing these routes.

### Focused checks

Run from the repository root. These tests cover the Frame boundary,
refusal, reuse of a fit, successive rounds and rebinding.

```sh
cargo test --locked -p gds --lib process_preserves_the_bound_path_and_only_contiguous_history
cargo test --locked -p gds --lib selecting_on_a_refused_feature_fails_naming_the_refusal
cargo test --locked -p gds --lib one_fit_supports_independent_predictions_even_after_a_refusal
cargo test --locked -p gds --lib plan_pairs_fit_with_prediction_and_retains_both_grounds
cargo test --locked -p gds --test oculus_frames a_plan_spec_can_bind_a_new_source_but_cannot_skip_raw_steps
```
