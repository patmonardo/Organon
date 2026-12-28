# The Organon Directory

Open the [Type System](../../model/examples/type-system/README.md) and choose
[Models](http://127.0.0.1:3387/models). Each row comes from a Model table
in the same Oculus Dataset. Choose the ID `/schemas/Field` to see how a
type declaration and a Model work together.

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

## What does a Component declare, and what has it stored?

**Schema** shows columns declared by the Component. **Data** reads saved
rows. **Object** asks the Rust driver to reconstruct the Component and
check its tables together. A declared table can be empty, optional and
omitted, or belong to a Component that has never been saved.

| Type and Model ID | Feature test | Saved Plan |
| --- | --- | --- |
| `/schemas/Schema` | `is_table` and open, optional and required table flags | `directory.table_schemas` |
| `/schemas/Field` | `is_first_field` | `directory.first_fields` |
| `/schemas/Directory` | `is_frame` | `directory.frames` |

Rust fits each Model against a GQL projection of the saved BaseFrame.
The default Model uses `.frame/mf/{model,feature,plan}/base.*.parquet`.
Additional Models use the same key under each Component, for example
`.frame/mf/feature/Field/base.features.parquet`. The key groups the
records. A Feature record can be read independently. Its admission
describes the original run. The executable expression lives in the
[Rust writer](../src/bin/directory_populate.rs).

LogicFrame holds one Corpus document for each of the nine Component
drivers’ `frames.rs` files. Each of the three Language modules counts
identifier-shaped tokens in one Frame’s sources. Logic checks the
modules against their Corpus witnesses and records admission.

## Read one saved table

```rust
let folder = FrameFolder::open_existing(dataset)?;
let graph = folder.load_base()?;
let types = directory::schemas(&graph)?;
let field = directory::schema(&graph, "/schemas/Field")?;
let scope = folder.for_model("Field")?;
let model = scope.collect::<ModelFrames>()?;
let page = scope.table_page::<FeatureFrames>("features", 0, 20)?;
```

The [discovery reader](../examples/dataset_directory_discover.rs) prints
the table declarations. Rust can register a new application schema with
`directory::register(&folder, schema)` and edit it with
`directory::revise(&folder, replacement)`. These calls change the
BaseFrame. Saved Models describe the data at the time of their fit.

## Open the Dataset

For an existing Directory, read it directly.

```sh
cargo run -p gds --example dataset_directory_discover
```

For a fresh Dataset, run the [BaseFrame writer](../examples/dataset_directory.rs)
once. It refuses an existing `.frame`.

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
