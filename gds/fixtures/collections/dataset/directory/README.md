# The field that orders itself

A Directory lists the fields of a Schema in declaration order.
Where does it keep that order? In a field named `position`.

Ask the Directory to describe [Field](/schemas/Field) itself.
The [Rust example](../../../../examples/dataset_directory.rs) follows
`HAS_FIELD` from the Schema to each Field, then `OF_TYPE` to its type.

## Expected answer

| Position | Field | Type |
| --- | --- | --- |
| 0 | id | [String](/schemas/String) |
| 1 | name | [String](/schemas/String) |
| 2 | position | [Int](/schemas/Int) |

Read the last row twice. As a declaration, it says that `position` is an
integer. As a row in the declaration, it occupies position **2**.

## Inspect the saved graph

[Nodes](/schemas/BaseFrame/node/properties?view=data) hold the declarations.
[Links](/schemas/BaseFrame/link/properties?view=data) connect them.
[Path](/schemas/BaseFrame/path/plan?view=object) describes the saved BaseFrame’s
computation. The example builds its own query Path and replays it to check
that the three rows come back in order.

The first run creates a local `.frame` in this folder. Later runs read it
unchanged. From the repository root the same study runs with

```sh
cargo run -p gds --example dataset_directory
```
