# Dataset frame folder fixture

This directory is the persistent dot created by `dataset_frame_folder.rs`. Its
hidden `.frame/` contains three saved stages as Parquet tables. In particular,
`mf/model/` stores the Model and Form, `mf/feature/` stores Feature marks,
dependencies, and admission status, and `bf/path/` stores the lowered Polars plan.

From the repository root, run `cargo run -p gds --example dataset_frame_folder`
to reopen and verify the saved dot. Run with `-- --reset` to rebuild it explicitly.
