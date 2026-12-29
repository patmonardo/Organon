# The Organon Directory

Open the [Type System](../Directory/README.md) and choose
[Models](http://127.0.0.1:3387/models). Type System reads one saved table,
`.frame/mf/model/base.model_spec.parquet`, for every Model in the Dataset. Choose the ID `/schemas/Field` to see how a
type declaration and a Model work together.

For Component tables, **Schema** asks the running Component directly.
For example, `OCULUS.m.concept.u.schema()` returns Language’s required and
optional tables, with ordered fields and types, even before a Dataset exists.
The stored BaseFrame holds namespaces and registered types. For GQL,
`directory::live(&base)` builds an in-memory graph with the Component
declarations. **Data** and **Object** read the saved Dataset.

## Follow a Field

The BaseFrame declares the type.

```rust
frame_schema! { Field { id: String, name: String, position: Int64 } }
```

The Directory stores this declaration as a property graph. The **Schema**
node `/schemas/Field` has a **HAS_FIELD** link to the **Field** node
`/schemas/Field/position`. Its **OF_TYPE** link ends at `/schemas/Int`.
A reader knows these graph relationships. It discovers the field names,
order and types from the saved graph.

The MetaFrame Model uses the declaration path as its ID. Its Form accepts
numeric positions. Try `[position=0]` and `[position=1]` in **Check**.
Both fit the Form. The Feature `is_first_field` asks a narrower question.
It tests whether the position equals zero. The Plan selects those rows
and returns their IDs, names and positions. **Check** only tests the Form.

### Where does the Seed live?

In the Kernel, a Seed is a role a Model gives a Feature. The Field Model
has one link in the shared table [model_features](http://127.0.0.1:3387/models/tables/model_features)
at `.frame/mf/model/base.model_features.parquet`.

| model_id | feature_id | role | force |
|---|---|---|---|
| /schemas/Field | is_first_field | seed | focus |

The Feature owns the **FeatStruct** `[position=0]`. Its tree is stored in
`.frame/mf/feature/base.featstruct_nodes.parquet` and
`base.featstruct_edges.parquet`. Both use `featstruct_id = is_first_field`.
The Model owns the Form that permits integer positions. The Feature supplies
the test. The Plan uses the test to choose rows.

A Model can have zero or one named Seed in this first implementation.
The other links have role `uses` and no force. For example, the Directory
Model uses `is_frame` without a Seed. A Feature ID defaults to the output
name and can be assigned explicitly with `Feature::with_id`.

`FeatStruct` describes a constraint. `Structure` names the concrete result
available through `LogicFrame::structure_from_feature` after realization.
A standalone Directory needs no execution history to read its FeatStructs.

## What does a Component declare, and what has it stored?

**Schema** shows columns declared by the Component. For an open schema, it
also lists additional columns saved in this Dataset. For example, Corpus
declares `source` on `documents` and its usual writer also stores `fileid`.
Rust reads the column names and types with a zero-row slice. **Data** reads saved
rows. **Object** asks the Rust driver to reconstruct the Component and
check its tables together. A declared table can be empty, optional and
omitted, or belong to a Component that has never been saved.

| Type and Model ID | Feature test | Saved Plan |
| --- | --- | --- |
| `/schemas/Schema` | `is_table` and open, optional and required table flags | `directory.table_schemas` |
| `/schemas/Field` | `is_first_field` | `directory.first_fields` |
| `/schemas/Directory` | `is_frame` | `directory.frames` |

Rust fits each Model against a GQL projection of the live Directory.
The Dataset stores one set of tables in `.frame/mf/{model,feature,plan}/`.
The following keys connect the rows.

| Table | How to follow a row |
|---|---|
| `model_spec` | `id` names the Model. In this Directory it is the declaration path. `plan_id` references `plan_spec.id`. |
| `form_attributes`, `form_relations`, `form_sorts` | `model_id` references `model_spec.id`. Equal paths in different Forms remain distinct. |
| `model_features` | The pair `(model_id, feature_id)` identifies the link. Its role and force apply to that link. |
| `features` | `feature_id` identifies one Feature. Several Models can reference that row and its FeatStruct. |
| `steps`, `columns`, `inferences` | `plan_id` references `plan_spec.id`. Each Plan numbers its steps from zero. |

For example, `/schemas/Field` references Plan `directory.first_fields`.
In [steps](http://127.0.0.1:3387/schemas/MetaFrame/plan/steps?view=data),
its step 0 selects `is_first_field`. Its step 1 projects three columns.
The other Plans also have a step 0.

Feature admission describes the original run. The executable expression
lives in the [Rust writer](../src/bin/directory_populate.rs). The writer
accepts repeated Feature IDs only when the saved records and dependencies agree.

The Directory’s CorpusSpec covers the nine Component drivers’ `frames.rs`
files. Three vocabulary modules count identifier-shaped tokens by Frame.
A fourth module, `Oculus.language_driver`, comes from the Structure of
the realized `is_language_driver` Feature. Its nine values identify which
source belongs to Language. Logic checks the modules against their Corpus
witnesses and records admission. The [Theory row](http://127.0.0.1:3387/schemas/LogicFrame/logic/theory?view=data)
links to the [LogicSpec](http://127.0.0.1:3387/schemas/LogicFrame/logic/logic_spec?view=data)
by `logic_id`. Its formula count is zero because this example only submits Modules.

## Read a Model and its Seed in Rust

```rust
let folder = FrameFolder::open_existing(dataset)?;
let graph = directory::live(&folder.load_base()?)?;
let types = directory::schemas(&graph)?;
let field = directory::schema(&graph, "/schemas/Field")?;
let models = folder.collect::<ModelFrames>()?;
let model = models.models.iter().find(|m| m.spec.id.0 == "/schemas/Field")
    .ok_or("missing Field Model")?;
let features = folder.collect::<FeatureFrames>()?;
let seed = model.resolve_seed(&features)?;
assert_eq!(seed.map(format_featstruct).as_deref(), Some("[position=0]"));
let page = folder.table_page::<FeatureFrames>("features", 0, 20)?;
```

The [Directory study](../examples/dataset_directory.rs) reads the Field
declaration and replays its Path. Rust can register a new application schema with
`directory::register(&folder, schema)` and edit it with
`directory::revise(&folder, replacement)`. These calls change the
BaseFrame. Saved Models describe the data at the time of their fit.

## Open the Dataset

The four required roots are `model_spec`, `plan_spec`, `corpus_spec` and
`logic_spec`. Earlier Datasets that stored these Components under the
previous table names or omitted the Corpus declaration need a fresh recording.
There is no automatic migration.
The study uses a local fixture by default.

```sh
cargo run -p gds --example dataset_directory
```

Supply a folder to open the Directory used by Type System. The example creates
a BaseFrame if the folder has no `.frame` and reads an existing one unchanged.

```sh
export ORGANON_DIRECTORY="$HOME/.local/share/organon/directory"
cargo run -p gds --example dataset_directory -- "$ORGANON_DIRECTORY"
```

Populate an existing Directory from the source checkout.

```sh
cargo run -p gds --bin directory_populate
```

The writer checks existing Components before writing, reuses identical
records and refuses conflicting ones. It reads the results back and
checks that the stage count is unchanged. No Pipeline history is required.
