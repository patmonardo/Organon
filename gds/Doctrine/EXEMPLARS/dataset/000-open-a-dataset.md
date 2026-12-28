# Open a Dataset

**How does a Directory describe its own fields?**

The Directory is a Dataset. Its folder contains a saved BaseFrame under
`.frame`. The example and Type System open that same BaseFrame.

| Operation | What to look for |
| --- | --- |
| [Read the example](../../../examples/dataset_directory.rs) | `FrameFolder::open_existing` opens the Dataset. `load_base` reads the graph. |
| [Inspect the fixture](../../../fixtures/dataset/directory/) | The declaration of `Field` gives the expected order of its three fields. |
| **Run example** | Rust queries the saved graph, replays the Path and compares both results. |
| [Open Type System](/schemas/Field) | Follow the type of `position` to `Int`. Return to Field and follow the type of `name`. |

## Read the graph

[Node data](/schemas/BaseFrame/node/properties?view=data) shows what the Directory
declares. [Link data](/schemas/BaseFrame/link/properties?view=data) shows how the
declarations fit together.

A Schema **has a Field**. A Field **has a Type**. The type is itself a Schema.
That is why the same query can describe the fields of `Field` itself.

On a fresh checkout, **Run example** creates the fixture’s BaseFrame.
Opening Type System only reads it.

Next · [From Node to Model — The Recovery of Form](047-recovery-of-form.md)
