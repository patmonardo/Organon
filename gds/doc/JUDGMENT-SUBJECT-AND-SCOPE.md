# Judgment, subject and scope (design sketch)

Status: **provisional.** A sketch to articulate together, starting from a diagnostic. Nothing here is implemented except the diagnostic and
`Taxonomy::cases_changed` (with `CasesChange` and `ValuesChange`). It does not change `Feature` or `Plan`. Context: `ADR-2026-11-12-FRAME-LEVELS-AND-FEATURE-ALGEBRA.md`,
section "2026-11-13", and `examples/dataset_judgment.rs`.

## The diagnostic (executable)

`meta_frame::frame::tests::diagnostic_sibling_judgments_of_one_attribute_conflict_by_listing_order` (run:
`cargo test --lib meta_frame::frame::tests::diagnostic`). With seed `[kind='animal']`, the sentences `[kind='mammal']` and `[kind='fish']`:

- each alone is admitted;
- listed mammal-first, `is_fish` is `Impossible`; listed fish-first, `is_mammal` is `Impossible`.

It records what the code does today, not what is intended. Cause, in `model/prep.rs` (`prepare_model_inner`): there is **one** running `accumulated`
essence; each mark is unified into it in listed order; a mark that fails is stamped `Impossible` and the earlier marks win. A mark has no subject and
no scope, so two judgments are always descriptions of the same thing at the same time.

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
4. **Plan performs an inference among judgments**, after 1 to 3 are sound: for example from `is_dog` to `is_mammal` by subsumption, with the
   Taxonomy as the ground. Today `select_where(feature)` is selection by one judgment, which is a narrower claim.

## Two horizons of change (stated 2026-11-13)

When a Taxonomy changes, a judgment `[kind='S']` can change in two different senses, and both are reported, never one in place of the other:

| Horizon | Question | Code |
|---|---|---|
| **Possible meaning under the Form** | which cases can "is S" now have (S and every sort below it), whether or not any row has them? | `Taxonomy::cases_changed(&newer, "S")` gives a `CasesChange { gained, lost }`; a sort added beneath S is a gained case |
| **Answer over the values present** | which of the kinds this DataFrame holds change their answer? | `CasesChange::on_values(kinds_present)` gives a `ValuesChange { became_true, became_false }` (kind labels, not rows) |

The second is the first restricted to the distinct values the DataFrame holds, so the possible meaning can change while the answer over the values present does not. In
`examples/dataset_judgment.rs`, adding `salmon` under `fish` gains a case for `[kind='fish']` (and `[kind='animal']`), and changes no row, since no
row is a salmon. Reporting only the current data would hide that semantic change behind an unchanged result. The earlier
`TaxonomyDiff::changes_extension_of` mixed the two (shared sorts only, so an added sort was ignored) and was replaced by these, with no alias.

**A seam, stated.** `ValuesChange` reports kind *labels*, not row identities: three rows holding `whale` give `whale` once (pinned by a test).
That is a sound taxonomy-level diagnostic. A claim about *which rows* changed needs the DataFrame's row identity and its valuation (which row holds
which value). Candidate place to build it: `FormedFrame` already has a key and a typed `kind` column; not built, and not decided.

## Proposed client call and inspectable result (sketch, not implemented)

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

`Feature` still holds a `Plan`; `prepare_model` still accumulates one essence; `FormedFrame` and `FeatureSpace` operations are untouched.
