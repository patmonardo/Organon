# Model Form and its saved Path

Open this Dataset with the Model example.

```sh
cargo run -p gds --example dataset_mf_model_gql -- --fixture
```

The example verifies stage 0, queries the Model Form, reads the saved Path
properties and steps, and resolves the recorded Link as `RIGHT_OPERAND`.
The walk goes from `relation:0` to `attribute:expected.chars`.

- `.frame/mf/model/` holds the Model and Form declarations.
- `.frame/bf/path/0000.properties.parquet` holds the Path ID, Mark, length, and optional total weight.
- `.frame/bf/path/0000.steps.parquet` holds the ordered Node and Link references.
- `.frame/bf/path/0000.plan.parquet` holds the executable Plan for the saved stage.

Run the example without arguments to build a fresh Dataset in a temporary
directory. Use `--save <new-directory>` to choose its location.
