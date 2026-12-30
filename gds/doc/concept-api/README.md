# The sphere of the Component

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

**The Component is the sphere.** In our reading of Subjectivity, Concept
as such, Judgment and Syllogism are three moments within that sphere.
Here they all belong to Feature. The shared prefix `UU` makes this visible.

Feature also occupies the middle of **Model · Feature · Plan**. In the
following example Model supplies the distinctions, Feature uses them to
form judgments, and Plan records how a conclusion follows.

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

There are two questions we can ask the Kernel about this movement.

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

Now try the converse. Does being a noun imply being a proper noun?
The set difference `Noun − ProperNoun` leaves the final word, *rose*.
That single occurrence answers the question.

The example checks all three marks with `stage.judgment_warrant(name)?`,
inspects the two providers of `is_noun`, and verifies the two inference
columns and the difference. Run it from the workspace root.

```sh
cargo run --locked -p gds --example dataset_mf_marks
```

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

The shared API lets us address each sphere independently. Checking a
particular judgment can still require the Model's Form and the rows that
Plan produced. The [Feature driver](../../src/collections/dataset/feature/frames.rs)
preserves the mark and its dependencies. It does not serialize the executable
expression or establish that the mark agrees with the rows.

### Refresh the offline example

The page contains a snapshot of the nine Kernel declarations. The worked
rows illustrate the Rust example. To check the declarations against a local
CLI, run the following from the workspace root. Omit `--check` to refresh
the snapshot.

```sh
cargo build --locked -p gds --bin tsjson_cli
node gds/doc/concept-api/refresh.mjs --check
```
