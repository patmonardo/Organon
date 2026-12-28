# The Directory describes a Field

The [Oculus example](../../../../examples/dataset_directory.rs) creates a
local `.frame` from the Kernel's declarations on its first run. Later runs
read the same graph. No Pipeline stage is needed.

```sh
cargo run -p gds --example dataset_directory
```

The query starts at `/schemas/Field`, follows `HAS_FIELD` and `OF_TYPE`,
and orders the results by declaration position.

| Position | Field | Type |
| --- | --- | --- |
| 0 | id | /schemas/String |
| 1 | name | /schemas/String |
| 2 | position | /schemas/Int |

The third row describes the attribute that orders all three rows.
The example checks these values and replays the query Path against the
saved graph. The generated `.frame` stays local.
