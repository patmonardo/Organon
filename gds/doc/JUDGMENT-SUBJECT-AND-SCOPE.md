# Judgment, subject and scope (design sketch)

Status: **provisional.** A sketch to articulate together, starting from a diagnostic. Built so far: the diagnostic, `Taxonomy::cases_changed` (with
`CasesChange` and `ValuesChange`), and a first slice of subject (next section). It does not change `Feature` or `Plan`. Context: `ADR-2026-11-12-FRAME-LEVELS-AND-FEATURE-ALGEBRA.md`,
section "2026-11-13", and `examples/dataset_mf_feature_judgment.rs`.

## The diagnostic (executable)

`meta_frame::meta::tests::diagnostic_sibling_judgments_of_one_attribute_conflict_by_listing_order` (run:
`cargo test --lib meta_frame::meta::tests::diagnostic`). With seed `[kind='animal']`, the sentences `[kind='mammal']` and `[kind='fish']`:

- each alone is admitted;
- listed mammal-first, `is_fish` is `Impossible`; listed fish-first, `is_mammal` is `Impossible`.

It records what the code does today, not what is intended. Cause, in `plan/prep.rs` (`prepare_model_inner`): there is **one** running `accumulated`
essence; each mark is unified into it in listed order; a mark that fails is stamped `Impossible` and the earlier marks win. A mark has no subject and
no scope, so two judgments are always descriptions of the same thing at the same time.

## First slice, built: a subject on the mark, admission without listing order, evaluation with grounds

`Subject` (in `plan/prep.rs`) is on `JudgmentInput` and `PreparedFeature`: `Subject::Model` (the default) or
`Subject::Row`, set with `JudgmentInput::...of_each_row()`. The optional `featstruct` field carries the Feature’s partial constraint. The [Language Structure](FRAME-FOLDER-GQL-GUIDE.md#from-model-form-through-language-and-back) pairs it with a realized judgment and its Corpus witnesses.

- **`Subject::Model`**: an assertion about the Model, unified into the one accumulated essence in listed order. Unchanged; the diagnostic still
  records it, and that is right for assertions.
- **`Subject::Row`**: the test a Feature applies to each row. Box 1 checks it against the Model's essence **after** every Model assertion has been
  unified, never adds it to the essence, and never stamps it `Necessary` (Box 2 enforces a `Necessary` mark by dropping rows). It is `Contingent` when
  the Model can ask it and `Impossible` when it contradicts the Model's essence (an animal Model cannot be asked `[kind='plant']`; the Form still
  licenses it). It is left out of the evidenced essence a stage persists. So sibling row judgments are admitted in either order.
- **`MetaFrameMaterialization::judgments()`** reads the Plan's retained analysis (`plan/judgment.rs`) of each row judgment: admitted, or refused with its ground; if admitted
  and the sentence is one attribute test `[attribute='sort']`, its column against the Form's reading of the sentence over the rows, with each
  **disagreement** (row, value, what the column says, what the Form says, ground); and **conflicts**: two judgments whose sentences cannot both hold of
  one row (they do not unify under the Form) that are both true of it, with the row and a ground. Sentences that *can* both hold (a shared subsort) are
  no conflict.

Executable: `plan::judgment::tests` (either order admits both and refuses the unaskable; fresh Features agree with the Form and do not conflict;
a Feature extended under the old hierarchy disagrees under the revised Form at the whale row and conflicts with a fresh sibling; a Plan that drops the
tested column leaves the judgment unevaluated, with that ground). Shown: `examples/dataset_mf_feature_judgment.rs`.

*Limits, stated.* Only two subjects (a region and the whole frame are not here). Rows are positions in the appearance after the Plan, not stable row identities. The sentence must be one attribute test, and
that attribute must be a column of the appearance. Only row judgments are reported. Plan now also has the bounded `infer_subsort` rule described below.
Which of two conflicting judgments is wrong is not decided: the report names the row and both sentences.

## Gate 1: what the seed asserts (built, provisional)

The first slice exposed a hole, found with the `oak` row: the Model's seed (`[kind='animal']`) was never checked against the rows, while a row question
that contradicted it (`is_plant`) was refused as impossible. The code was reading the seed as an axiom for questions and as nothing for data. The Model
now says what the seed asserts, with `SeedForce` (`plan/prep.rs`), set by `MetaFrame::with_seed_force`:

| Force | Reading | A row question that contradicts the seed | A row of the data outside the seed |
|---|---|---|---|
| `Axiom` (the default) | the seed holds of **every** row | refused: it can never be true of any row (`Impossible`) | **challenges the Model**: a counterexample, with its row and ground |
| `Focus` | the seed names what the Model is **about** | asked, since the focus does not rule it out | outside the Model's domain, **not** a counterexample |

### The Axiom's scope (finished 2026-11-13)

The seed is applied to the many in **two places, reported separately**:

- **The Model's input**: the source before any Feature or Plan runs. It is checked in `materialize` and recorded on the stage
  (`StageRecord::seed_input`), so **a Plan cannot make a counterexample disappear from the Model's record** by filtering its row or dropping its column.
  `judgments().seed.input` and `.verdict` are this standing.
- **The appearance** the Plan produced: `judgments().seed.appearance` and `.appearance_verdict`, reported on its own.
- **What the Plan hid**: `hidden_by_plan` says when the input has counterexamples the appearance does not show ("the Plan removed N counterexample(s)", or
  "the Plan dropped the tested column"), and that the input standing stands. Counted, not matched by row: rows are positions, not identities.

A row whose tested value is **null**, or a frame with **no such column**, is **unknown, with a ground** (`SeedCheck::unknown`, `column_missing`); it is not
counted as satisfying the axiom. Under an axiom with a counterexample: "the axiom is falsified by N row(s) of the input: the Model is challenged. Neither the
rows nor the seed was changed; revise the seed, or exclude those rows from the Model's domain." Nothing is revised or excluded automatically: neither operation
exists yet. An assertion about the Model (`Subject::Model`) is unified with the seed under either force. A seed that is not one attribute test, or a Form
with no hierarchy, is reported as unreadable.

**`Axiom` is a provisional default.** It is the reading the code already applied to questions. It can be revisited, and the choice of force is the Model's to state.

**Preview evidence is not full evidence.** In `EvalMode::Preview` the Model is given only the first preview rows of the source (`Plan::source_dataset`
takes `head(preview_rows)`). The input check records its **evidence** (`Evidence`: whether it was a preview, rows checked, rows the whole source has, and the
fingerprint of exactly the rows it saw). When that is partial the verdict names it, "preview input (2 of 5 source rows)", and adds "This is standing over
the preview of the source, not over the full source", for the input and for the appearance made from it. A counterexample outside the preview is not seen.

**The standing is durable and verifiable.** Stage history in `history/seed` preserves three evidence tables (`seed_input`: one summary row, `seed_outside`: the
counterexamples, `seed_unknown`: the rows unknown), and read back **checked**: a full check saw the whole source, no more rows than the source has were seen,
every listed row was among those seen, none is both a counterexample and unknown, and the counts add up (so a counterexample erased from the record does not
read). `FrameFolder::verify` also requires the standing's fingerprint to be the stage's recorded Beginning and its mode the stage's mode. Because the folder
keeps only the fingerprint of the input, not the data, `FrameFolder::verify_input_standing(stage, &source)` takes the source: it must have the recorded row
count and fingerprint (a preview verifies against the full source by its first rows), and the standing recomputed over it must be the one stored
(`SourceDiffers`, `StandingDiffers`). `FrameFolder::read_seed_input(stage)` reads it. The Model’s named Seed link records its force. A `.frame`
written before this has no such frames and is refused on read.

An **unreadable** seed retains its error ground together with the same input evidence (mode, rows seen, source rows, and fingerprint). Folder verification checks
that evidence against the stage, and `verify_input_standing` checks a supplied source before accepting the repeated error. An unreadable preview is explicitly
reported as standing over its preview rows.

**A challenged Model is explicit in the report.** `judgments().model_standing` distinguishes `NoSeed`, `Focus`, `NotFalsified` (only on a complete checked
input), `Open` (partial preview, unknown rows, or empty input), `Challenged` (counterexamples), and `Unreadable`. When challenged,
`judgments().tension` keeps the counterexample count beside any Features refused as contradicting the current essence. Such a refusal remains a consequence
of the Model's current commitments; it does not deny the counterexample or identify which commitment caused the refusal. This is a report, not an automatic
revision, exclusion, or new admission policy. The input standing and Feature admission remain stored separately and can be read across a saved stage.

`hidden_by_plan` is explicitly a **count comparison**: "by count: the input has N counterexample(s) and the appearance shows M". It cannot say which rows
disappeared; rows are positions, not identities.

*Not built:* a Feature-added column as the tested attribute of the input check; row identity (to say *which* input rows a Plan hid); an operation to revise
the seed or exclude rows; verification that needs no source (only the fingerprint is kept); the standing is not carried into `judgments()` on a resumed stage
(read it with `read_seed_input`).

## Gate 2: the subject and the force survive a save (built)

Restoration used to turn every row judgment back into a Model assertion, which changed its meaning across a saved boundary. Now the `mf/feature`
frame stores each Feature's `subject` (`model` or `row`; anything else is refused on read) and the `mf/model` frame stores the `seed_force` (`axiom` or
`focus`). Both are read by `FrameFolder::restored`, carried by `PersistentModel` (so `Resumed::then` and `MetaFrameMaterialization::then` keep the force),
and fingerprinted with the Concept's frames. Executable: `core::folder::tests::a_row_judgment_and_the_force_of_the_seed_survive_a_save_and_a_restore`,
`feature::frames::tests::a_judgment_of_each_row_keeps_its_subject_through_the_frames`,
`model::frames::tests::the_force_of_the_seed_is_stored_and_a_force_that_is_not_one_is_refused`. A `.frame/` written before this has no `subject` or
`seed_force` columns and is refused on read (no migration, by decision).

## What may be two different things in one mark

Today `[kind='mammal']` plays two roles at once. As an **assertion** about the Model ("this Model is about mammals") it is correct to refuse a
rival `[kind='fish']`. As the **test** a Feature applies ("is this row's kind a mammal?") it is not rival at all: `is_mammal` and `is_fish` are
different predicates whose truth differs by row, and both are meaningful in one animal frame. To be articulated: whether the Model-level constraint
(seed essence and Form) and a Feature's judgment are separate things, with different rules of compatibility.

## Relations to state (from the author's reading of the diagnostic)

1. **What a Feature judges of**: a row, an entity, a region, or the whole frame. Candidate anchors already in the code: an element-wise Feature
   (row), a Feature selected by `select_where` or windowed with `over` (region), a Feature that reduces to a scalar (frame). The ADR already proposes
   reading singular, particular, universal from the Polars expression; whether that is the same distinction is not claimed.
2. **Model-level constraint distinct from a Feature's judgment.** Candidate rule, to test: a judgment is checked (a) against the Form (appropriate),
   (b) against the Model-level constraint (is the question one the Model can ask: `[kind='plant']` under an animal seed can never be true, a ground
   like the algebra's `NeverHolds`), and (c) against sibling judgments **only when they have the same subject and scope**. Then admission does not
   depend on which sibling was listed first. Open: for a genuine conflict (same subject and scope) is the pair reported, not the later one blamed?
3. **A revised classification invalidates affected extensions, in two senses that must be reported separately** (see the next section).
   In the example, moving `whale` from `fish` to `mammal` changes `[kind='mammal']` and `[kind='fish']` and leaves `[kind='dog']`,
   `[kind='animal']` and `[kind='plant']` untouched. Not built: a judgment recording the hierarchy fingerprint its extension was made
   under, so a revision marks exactly the affected judgments stale.
4. **Plan performs a bounded inference among judgments (built).** `infer_subsort("is_dog", "mammal", "inferred_mammal")` requires an admitted row Feature marked by one attribute test, and the current Form must place its specific sort under the requested general sort. MetaFrame checks the warrant before lowering the Plan. On a row where the premise is true and the tested value belongs to its specific sort, the conclusion is true; otherwise it is null (undetermined by this inference). The authored step survives Plan frames and is checked again when restored and run. The stage keeps the premise, conclusion, tested attribute, both sorts, and taxonomy fingerprint in its in-memory inference record. This does not establish the Model's axiom or a general proof system; it is one local subsumption rule.

## Two horizons of change (stated 2026-11-13)

When a Taxonomy changes, a judgment `[kind='S']` can change in two different senses, and both are reported, never one in place of the other:

| Horizon | Question | Code |
|---|---|---|
| **Possible meaning under the Form** | which cases can "is S" now have (S and every sort below it), whether or not any row has them? | `Taxonomy::cases_changed(&newer, "S")` gives a `CasesChange { gained, lost }`; a sort added beneath S is a gained case |
| **Answer over the values present** | which of the kinds this DataFrame holds change their answer? | `CasesChange::on_values(kinds_present)` gives a `ValuesChange { became_true, became_false }` (kind labels, not rows) |

The second is the first restricted to the distinct values the DataFrame holds, so the possible meaning can change while the answer over the values present does not. In
`examples/dataset_mf_feature_judgment.rs`, adding `salmon` under `fish` gains a case for `[kind='fish']` (and `[kind='animal']`), and changes no row, since no
row is a salmon. Reporting only the current data would hide that semantic change behind an unchanged result. The earlier
`TaxonomyDiff::changes_extension_of` mixed the two (shared sorts only, so an added sort was ignored) and was replaced by these, with no alias.

**A seam, stated.** `ValuesChange` reports kind *labels*, not row identities: three rows holding `whale` give `whale` once (pinned by a test).
That is a sound taxonomy-level diagnostic. A claim about *which rows* changed needs the DataFrame's row identity and its valuation (which row holds
which value). Candidate place to build it: `FormedFrame` already has a key and a typed `kind` column; not built, and not decided.

## Proposed client call and inspectable result (the earlier sketch; the built slice is above, with placeholder names here)

```rust
let model = Model::new(spec, essence /* what the Model is about */, form);
let mammal = Judgment::new("is_mammal", Of::Row, tests("kind", "mammal"));
let fish   = Judgment::new("is_fish",   Of::Row, tests("kind", "fish"));
let report = model.admit([mammal, fish, plant])?;     // order-independent; each with a ground
let frame  = model.appear(&report, dataframe)?;       // the appearance; each judgment's extension
let stale  = model.revise(branches).affects(&report)?; // exactly the judgments whose extension changed, and why
```

Inspectable: a table with one row per judgment, `of`, what it tests, admitted or refused and why, the hierarchy fingerprint its extension was made
under, and after a revision both horizons: the change in possible meaning and the change over the values present (and, once row identity exists, which rows). The names are placeholders; whether this is a new type or the existing
`MetaFrame` path with a changed `prepare_model` is not decided.

## Not changed

At the time of this note, `Feature` held a `Plan` and `FeatureSpace` was left
untouched. The current `Feature` stores operations without the Plan's source;
the unused `FeatureSpace` registry was removed on 2026-11-15. `prepare_model`
still accumulates one essence, and `FormedFrame` operations remain separate.
