# The sphere of the Component

Feature belongs to the sphere of MetaFrame. What constitutes Feature's
own sphere? Follow the middle position down through three triads.

| Sphere of | A | U | M |
| --- | --- | --- | --- |
| Oculus | BaseFrame | **MetaFrame** | LogicFrame |
| MetaFrame | Model | **Feature** | Plan |
| Feature | Concept as such | **Judgment** | Syllogism |

The three Frames together form the sphere of Oculus. The three Components
of each Frame together form its sphere. Within each Component, **Concept
as such, Judgment and Syllogism together form its sphere**. We call this
unity the Component's **Concept** in the sense of Subjectivity.

[Open the interactive example](index.html) in a browser. Start with **Feature**
and **Whole Component**. Choose **Concept as such**, then **Judgment**, then
**Syllogism**. Watch what changes in the call to `feature.collect`.

```text
Oculus
└── MetaFrame                                    U
    └── Feature                                  UU
        ├── Concept as such                      UUA
        ├── Judgment                             UUU
        └── Syllogism                            UUM
```

Read `UU` as Feature's place within MetaFrame. The third letter selects
one moment of Feature's Concept. In particular, `UUU` is **Feature's
Judgment**. Model and Plan each have a Judgment of their own.

The letters name the three sounds of **A–U–M**. Here U means the second
sound. [Open the matrix of “this”](index.html#this) to see all 27 moments,
or [read the companion to *The Dream of Philosophy*](this.md).

The address `UUU` selects a place in Oculus. Hegel's
[fourth figure, U–U–U](../../../reality/src/logos/hegel-logic/concept/subject/syllogism/existence.txt#L785-L802),
uses three universals as terms of a mathematical syllogism. We reserve
that question of mediation for LogicFrame.

In the following example Model supplies the distinctions, Feature uses
them to form judgments, and Plan records how a conclusion follows.

## Model and Feature as two forms of Judgment

The **Technical Oculus** can show what a Form licenses, what the
observations support and what follows by a rule. We take a cue from the
[Judgment of Reflection](../../../reality/src/logos/hegel-logic/concept/subject/judgment/reflection.txt#L75-L96).
We can change the predicate or change the subject. Try both with
“Rose picked a rose.”

**Model · Judgment of Existence.** Hold the first occurrence fixed.
The reader supplied `ProperNoun` as its tag. Which marks hold of it?

```rust
let as_proper = proper.sort_judgment()?;
let as_common = common.sort_judgment()?;
assert!(as_proper.test(tags[0])?);
assert!(!as_common.test(tags[0])?);
```

The Form licenses both predicates. An unlicensed tag would be an error.
The [Model judgment](../../src/collections/dataset/model/judgment.rs)
supplies both the mark and its extension to `as_proper.as_feature("is_proper")`.

Now take **the grammatical sort itself** as subject. A proper noun is
a noun. Deny that it is a common noun and we still know what the two
have in common. Both are nouns. What remains if we deny that a proper
noun is a colour?

| Judgment of Existence | What we say | What remains |
| --- | --- | --- |
| Positive | A proper noun is a noun. | The predicate determines the subject. |
| Negative | A proper noun is no common noun. | The distinction falls within *Noun*. |
| Infinite, negative | A proper noun is no colour. | The terms lack a common sphere of predication. |
| Infinite, positive | A proper noun is a proper noun. | Only identity remains. |

In [Hegel's account](../../../reality/src/logos/hegel-logic/concept/subject/judgment/existence.txt#L700-L797)
the judgment undoes itself at both extremes. In one direction there is
no connection. In the other there is no difference. Neither tells us
anything further about the first word of the sentence.

```rust
let as_noun = noun.sort_judgment()?;
let as_colour = colour.sort_judgment()?;
as_proper.judge_as(&as_noun)?;    // Positive
as_proper.judge_as(&as_common)?;  // Negative, preserving Noun
as_proper.judge_as(&as_colour)?;  // Negatively infinite
as_proper.judge_as(&as_proper)?;  // Positively infinite
assert_eq!(as_noun.judge_as(&as_proper)?, None); // Still open
```

The [Rust interpretation](../../src/collections/dataset/model/judgment/existence.rs)
is relative to the Form. It requires two licensed sorts. For a negatively
infinite judgment their declared spheres must be disjoint, and the only
common genus must be the automatic root `bot`. Giving `Red` as a grammatical
tag is still an error. Asking whether the ink is red would be a perfectly
good question about a different subject.

**Feature · Judgment of Reflection.** Keep that mark fixed. After the
Plan runs, vary the subject over the four tokens.

```rust
let names = stage.reflect_feature("is_proper")?;
assert_eq!(names.singular(0)?, Some(true));   // This occurrence, “Rose”
assert_eq!(names.singular(3)?, Some(false));  // This occurrence, “rose”
assert_eq!(names.particular(), Some(true));   // Some but not all tokens
assert_eq!(names.universal(), Some(false));   // All four tokens?
```

Here [“some”](../../../reality/src/logos/hegel-logic/concept/subject/judgment/reflection.txt#L163-L186)
requires a witness on each side. A missing value supplies neither.
An empty result leaves both broader questions open. One counterexample
settles the universal negatively even if other rows are unknown.

[FeatureReflection](../../src/collections/dataset/feature/judgment.rs)
keeps the existing judgment warrant. The scope is the **appearance after
the Plan**, including any filtering or preview. Allness in that scope
establishes no necessity. These are runtime questions over checked sort
marks. The saved Component tables and their three internal moments stay
the same.

## Rose picked a rose.

Read the first word as a person's name and the last as a flower. If we
answer only “Which words are nouns?” we lose an interesting distinction.

```text
“Rose”    is a proper noun.      Every proper noun is a noun.
“rose”    is a common noun.      Every common noun is a noun.
```

Both occurrences receive the predicate **noun**. What changes is the
**middle term** through which we can justify that predicate. Select the
two words in the [explorer](index.html#study) to compare their grounds.

The [Rust example](../../examples/dataset_mf_marks.rs) starts from four
tokens with supplied grammatical tags. The example investigates what
follows from the tags. Recognizing a name from raw text would be a
separate task.

### UUA · Concept as such

Before we inspect a particular word, what determination is possible?
The Model licenses a `tag` under the sort `Word`. Its Form gives the
following hierarchy for this study.

```text
Word
├── Noun
│   ├── ProperNoun
│   └── CommonNoun
├── Verb
└── Determiner
```

We can turn one distinction in that Form into an operation available
for any row. We already know what it reads and what it will add.

```rust
let proper = Model::of_sort("is_proper", form.clone(), "tag", "ProperNoun")?;
let predicate = proper.as_feature("is_proper")?;
assert_eq!(predicate.feature.read_columns(), ["tag"]);
assert_eq!(predicate.feature.added_columns(), ["is_proper"]);
```

### UUU · Judgment

Now we take the **first occurrence** as subject. What does `true` mean
for that particular row?

```rust
let mark = predicate.discriminate(&form)?;
assert_eq!(format_featstruct(mark.mark()), "[tag=ProperNoun]");
```

The mark states the predicate. The Form licenses it. Applying the test
to the supplied tag gives the judgment **“Rose” is a proper noun**.
On the last occurrence the same test returns `false`. That still leaves
open whether the last word is a noun.

### UUM · Syllogism

The predicate of the first judgment can now serve as the middle term
of an inference.

> Every proper noun is a noun.
>
> The first word, “Rose”, is a proper noun.
>
> Therefore the first word is a noun.

Follow the movement from the authored operation to the judgments it produces.

**Which Features supply the next determination?** In this sentence we
can find the nouns by taking the union of the two more specific tests.
`with_row_mark` tells the Kernel how to check that result against the Form.

```rust
let either = proper
    .combine(SetOperation::Union, &common, "is_noun")?
    .with_row_mark(noun.essence.clone().ok_or("missing noun mark")?);
```

**Which premise warrants the conclusion on this row?** Keep the two
inferences separate in Plan. Each calls on the hierarchy and checks
the premise against the observed tag.

```rust
let plan = Plan::from_var("tokens")
    .infer_subsort("is_proper", "Noun", "via_proper")
    .infer_subsort("is_common", "Noun", "via_common");
let frame = either.as_model("grammar", plan)?;
let stage = frame.process(&tokens)?;
```

**What does synthesis preserve?** Look at the last word. The union gives
one answer, but we can still ask which judgment supplied it. Here is the
[Feature inference](../../src/collections/dataset/feature/syllogism.rs)
from the [running example](../../examples/dataset_mf_marks.rs).

```rust
let names = Feature::judge(&stage, "is_proper")?;
let kinds = Feature::judge(&stage, "is_common")?;
let union = Feature::infer(names, (SetOperation::Union, kinds))?;

assert_eq!(union.premise().singular(3)?, Some(false));
let (_, kinds) = union.mediation();
assert_eq!(kinds.singular(3)?, Some(true));
assert_eq!(union.conclusion()[3], Some(true));
```

All nine Components share this [Syllogism API](../../src/collections/dataset/core/frame/syllogism.rs).
Each takes the standing returned by its own `judge`. Feature combines two
extensions over the same rows. Plan follows a named rule from one warrant.
The difference matters on the last word.

| Word | Given tag | `is_noun` | `via_proper` | `via_common` |
| --- | --- | --- | --- | --- |
| Rose | ProperNoun | true | true | — |
| picked | Verb | false | — | — |
| a | Determiner | false | — | — |
| rose | CommonNoun | true | — | true |

Read across the last row. The dash is a null value. The proper-noun premise
supplies **no conclusion** about this word. The common-noun premise
establishes that it is a noun. Substituting `false` for the dash would
turn the absence of one ground into a denial of the conclusion.

### Plan as Judgment of Necessity

The sentence gives us two nouns. Even if the author had left out the
flower, we could still say that a common noun is a noun. What warrants
that judgment is the **Form**. This is the shift from asking how many
tokens bear a mark to asking what follows from the mark.

The [Plan API](../../src/collections/dataset/plan/judgment/necessity.rs)
puts three questions to the same recorded inferences. These follow the
order of the [Judgment of Necessity](../../../reality/src/logos/hegel-logic/concept/subject/judgment/necessity.txt).

```rust
let necessity = stage.plan_necessity();

// Categorical. What is a proper noun a kind of?
let rule = necessity.categorical("via_proper")?;
assert_eq!(rule.specific_sort, "ProperNoun");
assert_eq!(rule.general_sort, "Noun");

// Hypothetical. If this occurrence is a proper noun, what follows?
let by_name = necessity.hypothetical("via_proper")?;
assert_eq!(by_name.conclusion(0)?, Some(true));
assert_eq!(by_name.conclusion(3)?, None);

// Disjunctive. Do the two branches divide the declared species of Noun?
let division = necessity.disjunctive(&["via_proper", "via_common"])?;
assert!(division.partitions_species());
```

Try repeating `via_proper` in both places. Each conditional remains
valid. Now `overlap` contains `ProperNoun` and `uncovered` contains
`CommonNoun`. Plan can expose both defects even in an empty sample.

The division checks every declared sort **strictly below** `Noun`.
A token tagged simply `Noun` still has no identified species. Its tag
warrants nounhood directly. Neither of these two branches supplies it.
That is why the union in this particular sentence cannot replace the
general `Noun` test for arbitrary input.

Now try the converse. Does being a noun imply being a proper noun?
The set difference `Noun − ProperNoun` leaves the final word, *rose*.
That single occurrence answers the question.

The example checks all three marks with `stage.judgment_warrant(name)?`,
inspects the two providers of `is_noun`, and verifies the two inference
columns and the difference. Run it from the workspace root.

```sh
cargo run --locked -p gds --example dataset_mf_marks
```

## What can we infer before we know which noun it is?

Suppose the reader can tell that one occurrence is either a proper noun
or a common noun, but cannot yet decide which. Both readings warrant
**noun**. Can we establish that judgment while leaving the choice open?

The [Rust HOL example](../../examples/hol_subjectivity.rs) proves a rule
for any three predicates `P`, `Q`, `R` and any subject `x`. It exports
the proof as an OpenTheory article in memory, replays it, then applies
the replayed theorem to the grammatical reading.

```text
P(x) ∨ Q(x)       ProperNoun(x) or CommonNoun(x)
P(x) ⇒ R(x)       If ProperNoun(x), then Noun(x)
Q(x) ⇒ R(x)       If CommonNoun(x), then Noun(x)
───────────
       R(x)       Noun(x)
```

Run the example and watch what happens when both alternatives are
`ProperNoun`. The proof still works. The disjunction now requires
`ProperNoun(x)` itself, and one implication suffices for both branches.
The inference never needed the predicates to exclude one another or
exhaust a Genus.

In our reading of Subjectivity, **Intuition** gives us this occurrence
in the sentence. **Reflection** asks what warrants dividing its possible
uses under this particular mark. The Kernel checks what follows once
we supply the judgments. The example leaves the Ground of Division
and the proof of Sublation open.

```sh
cargo run --locked -p gds --example hol_subjectivity
```

The [Agent's review](../../../agent/README.md#can-the-proof-succeed-when-the-division-fails)
compares both inferences against the same occurrences. It asks what remains
of the genus after either member is removed.

## Ask the API for the whole or a moment

In the [Kernel driver](../../src/collections/dataset/core/frame/driver.rs),
`cell.concept()?` returns a `ComponentConcept`. This is the declaration of
the Component's schema and **all three** moments. Its first member in
`moments` is the Concept as such.

```rust
use gds::collections::dataset::core::idea::OCULUS;

let cell = OCULUS.cell("feature").unwrap();
let declaration = cell.concept()?;
let [concept, judgment, syllogism] = &declaration.moments;
assert_eq!(cell.coordinate, "UU");
assert_eq!(concept.coordinate(), "UUA");
assert_eq!(judgment.coordinate(), "UUU");
assert_eq!(syllogism.coordinate(), "UUM");
```

The [Rust traits](../../src/collections/dataset/core/frame.rs) operate on live
values. Choosing `moment: 'syllogism'` in Direct Collect selects the
corresponding question and tables. It does not execute `infer`.

On the [Agent](../../../model/src/execution/component.ts), use the same
Component collector for all four requests. The host provides `agent` and
`scope` with the user and database ID.

```ts
const feature = agent.collections.metaframe.feature;
const whole = await feature.collect({ ...scope, program: {} });
const first = await feature.collect({ ...scope, program: { moment: 'concept' } });
const claim = await feature.collect({ ...scope, program: { moment: 'judgment' } });
const grounds = await feature.collect({ ...scope, program: { moment: 'syllogism' } });
```

On success, examine `output.moments` and `output.tables`. Each moment gives a
question and names the Object Frames that bear on it. The schemas appear
once in `tables`, even when several moments consult the same table.

| Program | What Feature exposes |
| --- | --- |
| `{}` | All three questions and all four Object Frames |
| `{ moment: 'concept' }` | `features` |
| `{ moment: 'judgment' }` | `features`, `featstruct_nodes`, `featstruct_edges` |
| `{ moment: 'syllogism' }` | `features`, `dependencies` |

**Three moments can share one table.** Select Node in the explorer. All
three questions use `properties`. Then select Corpus. The same three
positions now concern licensed marks, conforming annotations and the
broader sorts they witness. Each Component supplies the substance of its
own questions.

## Where the answers live

| What you have | What to call | What you get |
| --- | --- | --- |
| A Component name | `OCULUS.cell(name)` | A cell with its owning Frame, column and row |
| A declaration | `cell.concept()?` | Questions and schema, even without a Dataset |
| An authored Feature | `predicate.feature.conceive()` | The operation, its inputs and its outputs |
| A materialized stage | `Feature::judge(&stage, "is_proper")?` | A judgment over those rows with its warrant |
| Two judgments over that same stage | `Feature::infer(names, (SetOperation::Union, kinds))?` | Both judgments, the operation and the resulting extension |
| One supplied table | Direct Collect with `moment`, `table` and `input` | Checked inline data and the result of the requested operations |
| A saved stage | `cell.read(&folder, stage)?` | The selected Component's checked `ConceptFrames` |
| A saved Feature contribution | `FeatureFrames::from_frames(&frames)?` with `ConceptDriver` in scope | Feature entries, marks, admission decisions and dependencies |
| A saved stage with row judgments | `folder.read_judgments(stage)?` | Agreement and disagreement reconstructed from saved evidence |

The dependency table records two edges for `is_noun`. Filter on
`node = is_noun` and read `above` to see its providers, `is_proper`
and `is_common`. Filter on `above = is_proper` to see which Features
use that judgment. The explorer includes a runnable
[Direct Collect](../../src/applications/collections/README.md#collect-a-component-or-one-of-its-moments)
request with these rows. For the two taxonomic grounds, inspect the
[Plan inferences](../../src/collections/dataset/plan/syllogism.rs)
recorded in the stage history.

The shared API lets us inspect each Component's Concept independently. Checking a
particular judgment can still require the Model's Form and the rows that
Plan produced. The [Feature driver](../../src/collections/dataset/feature/frames.rs)
preserves the mark and its dependencies. It does not serialize the executable
expression or establish that the mark agrees with the rows.

### Run the example yourself

The explorer works without a server. Clicking a Component selects a
saved Direct Collect declaration. Clicking either word changes the
illustration. To execute the code, open **Terminal → New Terminal** in VS
Code at the Organon root. Paste the entire command and press Enter.

If you need to build the executables, run this once.

```sh
cargo build --locked -p gds --bin tsjson_cli --example dataset_mf_marks
```

**Run the judgments.** The Rust example computes the results for the four
supplied tags, checks the Plan's division and shows what fails when one
branch is repeated.

```sh
./target/debug/examples/dataset_mf_marks
```

**Query the providers.** The shell sends [providers.json](providers.json)
to `tsjson_cli` through standard input. This runs a filter and a projection
on four supplied dependency rows. Expect `is_proper` and `is_common`.

```sh
./target/debug/tsjson_cli < gds/doc/concept-api/providers.json | jq '.data.data.rows'
```

**Inspect a declaration.** Choose a Component or a moment in the
[explorer](index.html) and use **Copy terminal command**. The command sends
one request to the CLI. Remove the pipe and everything after it to see the
full reply or to run without `jq`. For an interactive `--session`, each
request must fit on one line.

### Verify the saved declarations

This checks the nine Components, their 27 moments and the provider query
against your local CLI. Omit `--check` to update the declarations and the
embedded copy of the request. Run the Rust example separately to check
the judgments.

```sh
node gds/doc/concept-api/refresh.mjs --check
```
