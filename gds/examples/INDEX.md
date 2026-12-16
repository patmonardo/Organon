# GDS Examples

This directory is the new Doctrine-aligned runnable curriculum. The archived
pre-Doctrine examples live in `gds/examples.old` and are preserved as historical
source material.

## BaseFrame studies

Start with the [Doctrine Workbench](../Doctrine/WORKBENCH.md#the-baseframe-collection).
It pairs each question with its Cargo example and identifies which studies have
a published lesson and a [JSON recording](../fixtures/collections/dataset/baseframe).

## Relate experiment

The GDS Kernel uses Relate 1.3.0 as a development dependency for this probe.
The probe creates a small in-memory property graph through `relate::Database`
and checks one-hop and two-hop Cypher matches. It prints the name of Organon's
`GraphStoreRead` trait. The Cypher queries use the embedded Relate connection.

```sh
cargo run --locked -p gds --example relate_dependency_probe
```

The separate [Relate CLI](https://relatedb.ai/docs/reference/cli/serve/) can
serve a fresh in-memory store over Bolt and HTTP on loopback.

```sh
relate serve --database :memory: --bolt 7687 --http 7474
```

In another terminal, send a Cypher statement to the HTTP endpoint. Use the
password that Relate prints at startup with its default authentication.

```sh
curl --fail-with-body -u relate -H 'Content-Type: application/json' \
  --data '{"statement":"RETURN 1 AS n"}' \
  http://127.0.0.1:7474/db/neo4j/query/v2
```

## Naming Contract

New examples use short Doctrine names. Do not use the old `collections_` prefix.

Allowed top-level prefixes:

- `proc`
- `algo`
- `eval`
- `form`
- `graphframe`
- `taskframe`
- `shell`
- `dataframe`
- `dataset`

## Platform examples

The Platform is the Form Server: Form is the Root Frame of GraphFrame and
TaskFrame, the Shell does a TaskFrame stage's work through Eval, and the
TaskDaemon keeps the ledger. See
`gds/doc/ADR-2026-12-01-FORM-GRAPHFRAME-TASKFRAME-PLATFORM-TRIAD.md`.

Each group runs with one script and leaves its transcript beside the examples:

```text
bash gds/examples/platform.sh form        # -> gds/examples/form.txt
bash gds/examples/platform.sh graphframe  # -> gds/examples/graphframe.txt
bash gds/examples/platform.sh taskframe   # -> gds/examples/taskframe.txt
bash gds/examples/platform.sh shell       # -> gds/examples/shell.txt
bash gds/examples/platform.sh eval        # -> gds/examples/eval.txt
```

| Example | Question |
|---|---|
| `form_linking.rs` | What does linking make of a Form? |
| `form_run_report.rs` | What does the Form Server keep about a run? |
| `form_refusals.rs` | When does a Form refuse to run? |
| `form_pipeline_fastrp.rs` | Can one Form embed a graph, train on it, and predict? |
| `form_pureform_shell_dispatch.rs` | How does a Form arrive through TS-JSON? |
| `graphframe_stages.rs` | What does each stage of a graph job do? |
| `graphframe_selected_view.rs` | What does a view decide about the work? |
| `taskframe_ledger.rs` | What does the TaskDaemon know about a job that fails partway? |
| `taskframe_runtime_lifecycle.rs` | What does a job return when it succeeds, fails, or is canceled? |
| `taskframe_daemon.rs` | What does the TaskDaemon know about its jobs? |
| `taskframe_shell_frame_seed.rs` | How does a Dataset graph become a runnable TaskFrame? |
| `taskframe_shell_model_feature_plan.rs` | What do Model, Feature, and Plan contribute to a graph task? |
| `taskframe_shell_analytic_pipeline.rs` | How does a synthetic GML pipeline train before prediction? |
| `dataset_dsl_oculus.rs -- --taskframe` | How does an Analytics pipeline return Document judgments through the same Shell? |
| `shell_components.rs` | What can the Shell run, and what does it check first? |
| [`shell_oculus_gql.rs`](shell_oculus_gql.rs) | [Who received a referral?](../Doctrine/REFERENCES/shell/analytics-gql.md) Follow a GQL call from Form preview to the Form receipt. |
| `shell_successor_graph.rs` | How does one call's result reach the next call? |
| `eval_algorithm_catalog.rs` | How does Eval run an algorithm it knows only by name? |

The older `shell_*` examples (`shell_model_first.rs` and its siblings) show the
Shell's authoring half, `GdsShell`, which predates the Platform rewrite.

The historical Doctrine roots remain, in order:

```text
form -> shell -> dataframe -> dataset
```

Procedure examples use `proc_` and algorithm-internal examples use `algo_`.
Their fixture roots are `proc` and `algo`, respectively. Application-facing
examples must prefer `proc_` and call procedure facades instead of `::algo::`
modules directly.

Dataset examples with a clear Component focus use `dataset_<frame>_<component>_<subject>`:

- BaseFrame: `dataset_bf_node_`, `dataset_bf_link_`, `dataset_bf_path_`
- MetaFrame: `dataset_mf_model_`, `dataset_mf_feature_`, `dataset_mf_plan_`
- LogicFrame: `dataset_lf_corpus_`, `dataset_lf_language_`, `dataset_lf_logic_`

GQL is the subject after the Component, for example `dataset_lf_corpus_gql`.
Examples of Dataset DSL surfaces use `dataset_dsl_`, including `dataset_dsl_namespace_`
for the DataFrame Series namespace observations and `dataset_dsl_oculus` for
the cross-Frame Oculus request surface. Frame folder and inspection examples
also use `dataset_dsl_`; shared Dataset I/O examples retain broader names. The prefixes group Components alphabetically; they do
not prescribe a sequence of operations. Run the BaseFrame group with `bash gds/examples/dataset.sh bf`.
The group prints to standard output. Only individual runs with `-- --record` refresh Doctrine recordings.

The Frame introductions include `dataset_base_frame`, `dataset_meta_frame`,
and `dataset_logic_frame`. The BaseFrame example follows Node, Link, and Path
from a graph question through replay.

The two introductory MetaFrame examples have distinct scopes:

- `dataset_meta_frame`: materialization, admission, Plan, and stage history.
- `dataset_mf_formed`: a Form-governed parts table and relational algebra.

Use `meta_frame` when spelling the Frame in example filenames. The Rust type is
`MetaFrame` and the Frame prefix remains `mf`.

Internal DSL examples are the default. In this repo, internal DSL means the
Rust-hosted function, macro, and typed-constructor surface.

External DSL examples must say `external` in the filename. A `.gdsl` file or
string is external DSL even when it is loaded from Rust.

## Fixture Rule

Every new example must use a durable fixture root under the corresponding
Doctrine-style fixture family:

`gds/fixtures/<family>/<doctrine-stem>/`

The `<family>` should follow the `Doctrine/EXEMPLARS` and `Doctrine/REFERENCES`
families where possible, such as `procedures`, `algorithms`, `dataset`,
`dataframe`, `form`, or `shell`. Retire new uses of `fixtures/collections/proc`.

Generated manifests should use fixture-relative paths, not local absolute paths.
Temporary scratch output belongs in `target`, but canonical example artifacts do
not.

## Doctrine Mapping

| Exemplar                               | New example                             | Old archive source                                            |
| -------------------------------------- | --------------------------------------- | ------------------------------------------------------------- |
| 001-frame-dsl                          | `dataset_dsl_frame.rs`                  | `examples.old/collections_dataset_frame_dsl.rs`               |
| 002-corpus-readers                     | `dataset_lf_corpus_source.rs`              | `examples.old/collections_dataset_corpus_readers.rs`          |
| 003-tree-structures                    | `dataset_lf_language_tree_structures.rs`            | `examples.old/collections_dataset_tree.rs`                    |
| 004-featstruct-model                   | `dataset_mf_feature_structures.rs`         | `examples.old/collections_dataset_featstruct_model.rs`        |
| 005-compile-ir                         | `dataset_dsl_compile_ir.rs`                 | `examples.old/collections_dataset_compile_ir.rs`              |
| 006-external-shell-program-artifact    | `dataset_dsl_compile_external_gdsl.rs`      | `examples.old/collections_dataset_gdsl_absolute_concept.rs`   |
| 007-applications-expository            | `form_applications_expository.rs`       | `examples.old/collections_dataset_applications_expository.rs` |
| 008-stdlib-resources                   | `dataset_lf_corpus_source_stdlib.rs`              | `examples.old/collections_dataset_stdlib.rs`                  |
| 009-json-semantic-form                 | `dataset_io_json.rs`                    | `examples.old/collections_dataset_json.rs`                    |
| 010-xml-html-semantic-form             | `dataset_io_xml_html.rs`                | `examples.old/collections_dataset_xml_html.rs`                |
| 011-dataframe-macros-reflection        | `dataframe_macros_reflection.rs`        | `examples.old/collections_dataframe_macros_expository.rs`     |
| 012-select-filter-principle            | `dataframe_select_filter.rs`            | `examples.old/collections_select_filter.rs`                   |
| 013-series-concept-surface             | `dataframe_series_concept.rs`           | `examples.old/collections_series_basic.rs`                    |
| 014-expr-pipeline-judgment             | `dataframe_expr_pipeline.rs`            | `examples.old/collections_series_expr_pipeline.rs`            |
| 015-order-group-syllogism              | `dataframe_order_group.rs`              | `examples.old/collections_order_group_exprs.rs`               |
| 016-join-operations-inference          | `dataframe_join_operations.rs`          | `examples.old/collections_join_operations.rs`                 |
| 017-streaming-dataset-procedure        | `dataset_bf_streaming_procedure.rs`        | `examples.old/collections_streaming_dataset.rs`               |
| 018-streaming-lazy-deferred            | `dataset_bf_streaming_lazy.rs`             | `examples.old/collections_streaming_lazy.rs`                  |
| 019-expr-basic-judgment-grammar        | `dataframe_expr_basic.rs`               | `examples.old/collections_expr_basic.rs`                      |
| 020-framing-chunking-pureform          | `form_framing_chunking.rs`              | `examples.old/collections_extensions_framing_chunking.rs`     |
| 021-array-namespace-observation        | `dataset_dsl_namespace_array.rs`            | `examples.old/collections_array_namespace_rustscript.rs`      |
| 022-list-namespace-observation         | `dataset_dsl_namespace_list.rs`             | `examples.old/collections_list_namespace_rustscript.rs`       |
| 023-string-namespace-observation       | `dataset_dsl_namespace_string.rs`           | `examples.old/collections_string_namespace_rustscript.rs`     |
| 024-catalog-extension-persistence      | `dataset_io_catalog_extensible.rs`      | `examples.old/collections_catalog_extensible.rs`              |
| 025-graphframe-catalog-write           | `dataset_io_catalog_graphframe.rs`      | `examples.old/collections_graphframe_catalog_write.rs`        |
| 027-model-feature-plan-middle          | `dataset_mf_model_feature_plan.rs`         | `examples.old/collections_model_feature_plan.rs`              |
| 028-dataframe-intuition                | `dataframe_intuition.rs`                | `examples.old/collections_dataframe_intuition.rs`             |
| 030-ideal-dataframe-dsl                | design-only for now                     | none                                                          |
| 031-shell-model-first                  | `shell_model_first.rs`                  | none                                                          |
| 032-pathfinding-procedure-facade       | `proc_pathfinding_procedure.rs`         | none                                                          |
| 033-bfs-dfs-traversal-workbook         | `proc_pathfinding_procedure.rs`         | none                                                          |
| 034-dataframe-transformations-workbook | `dataframe_transformations.rs`          | none                                                          |
| 035-dataframe-pivot-unpivot-operations | `dataframe_pivot_unpivot_operations.rs` | none                                                          |
| 036-dataframe-concatenations-workbook  | `dataframe_concatenations.rs`           | none                                                          |
| 037-pureform-shell-dispatch            | `form_pureform_shell_dispatch.rs`       | none                                                          |

## Batch 1 Spine

Start with a small executable spine before rebuilding the whole curriculum:

1. `dataframe_intuition.rs`
2. `dataset_dsl_frame.rs`
3. `dataset_dsl_compile_ir.rs`
4. `dataset_mf_model_feature_plan.rs`
5. `shell_model_first.rs`

## Namespace Coverage

The examples are not only demos. They are executable namespace documentation.
Each normative namespace should eventually have one fixture-backed example.

Coverage states:

- `covered`: runnable example exists and writes/reads fixtures
- `planned`: Doctrine names the namespace and assigns an example stem
- `external`: textual DSL or external adapter example, explicitly marked

Initial covered spine:

| Namespace Fold          | Example                         | Fixture Root                                              | State     |
| ----------------------- | ------------------------------- | --------------------------------------------------------- | --------- |
| `Frame:Series::Expr`    | `dataframe_intuition.rs`        | `fixtures/collections/dataframe/dataframe_intuition`      | `covered` |
| `Model:Feature::Plan`   | `dataset_mf_model_feature_plan.rs` | `fixtures/collections/dataset/dataset_model_feature_plan` | `covered` |

Form namespace coverage:

| Namespace                | Example                           | Fixture Root                                             | State     |
| ------------------------ | --------------------------------- | -------------------------------------------------------- | --------- |
| `form::framing_chunking` | `form_framing_chunking.rs`        | `fixtures/collections/form/form_framing_chunking`        | `covered` |
| `form::shell_dispatch`   | `form_pureform_shell_dispatch.rs` | `fixtures/collections/form/form_pureform_shell_dispatch` | `covered` |

Shell namespace coverage:

| Namespace        | Example                     | Fixture Root                                        | State     |
| ---------------- | --------------------------- | --------------------------------------------------- | --------- |
| `shell::model`   | `shell_model_first.rs`      | `fixtures/collections/shell/shell_model_first`      | `covered` |

Procedure namespace coverage:

| Namespace           | Example                         | Fixture Root                                           | State     |
| ------------------- | ------------------------------- | ------------------------------------------------------ | --------- |
| `proc::pathfinding` | `proc_pathfinding_procedure.rs` | `fixtures/procedures/032-pathfinding-procedure-facade` | `covered` |

Algorithm-internal namespace coverage:

| Namespace                                | Example                                   | Fixture Root                                                     | State                             |
| ---------------------------------------- | ----------------------------------------- | ---------------------------------------------------------------- | --------------------------------- |
| `algo::pathfinding::traversal`           | `proc_pathfinding_procedure.rs`           | `fixtures/procedures/032-pathfinding-procedure-facade`           | `covered through procedure route` |
| `algo::pathfinding::storage_computation` | `algo_pathfinding_storage_computation.rs` | `fixtures/collections/algo/algo_pathfinding_storage_computation` | `planned`                         |

Planned DataFrame namespace examples:

| Namespace                          | Example                                                 | State     |
| ---------------------------------- | ------------------------------------------------------- | --------- |
| `dataframe::series`                | `dataframe_series_concept.rs`                           | `covered` |
| `dataframe::expr`                  | `dataframe_expr_basic.rs`, `dataframe_expr_pipeline.rs` | `covered` |
| `dataframe::frame`                 | `dataframe_frame_surface.rs`                            | `covered` |
| `dataframe::lazy`                  | `dataframe_lazy_valuation.rs`                           | `covered` |
| `dataframe::selectors`             | `dataframe_select_filter.rs`                            | `covered` |
| `dataframe::macros`                | `dataframe_macros_reflection.rs`                        | `covered` |
| `dataframe::transformations`       | `dataframe_transformations.rs`                          | `covered` |
| `dataframe::concatenations`        | `dataframe_concatenations.rs`                           | `covered` |
| `dataframe::reshape`               | `dataframe_pivot_unpivot_operations.rs`                 | `covered` |
| `dataframe::namespaces::structure` | `dataframe_structure_projection.rs`                     | `planned` |

Planned Dataset support namespace examples:

| Namespace                          | Example                                                       | State                  |
| ---------------------------------- | ------------------------------------------------------------- | ---------------------- |
| `dataset::source`                  | `dataset_lf_corpus_source.rs`                                    | `covered`              |
| `dataset::stdlib`                  | `dataset_lf_corpus_source_stdlib.rs`                                    | `planned`              |
| `dataset::io`                      | `dataset_io_json.rs`, `dataset_io_xml_html.rs`                | `planned`              |
| `dataset::tree`                    | `dataset_lf_language_tree_structures.rs`                                  | `planned`              |
| `dataset::feature::featstruct`     | `dataset_mf_feature_structures.rs`                               | `planned`              |
| `dataset::compile`                 | `dataset_dsl_compile_ir.rs`                                       | `covered`              |
| `dataset::dsl::functions::program` | `dataset_mf_model_feature_plan.rs`                               | `covered`              |
| `dataset::dsl::functions::shell`   | `dataset_dsl_frame.rs`                                        | `covered`              |
| `dataset::macro`                   | `dataset_dsl_frame.rs`                                        | `covered`              |
| `dataset::registry`                | `dataset_io_catalog_extensible.rs`                            | `planned`              |
| `dataset::streaming`               | `dataset_bf_streaming_procedure.rs`, `dataset_bf_streaming_lazy.rs` | `covered`              |
| `dataset::toolchain`               | `dataset_dsl_compile_ir.rs`, `dataset_dsl_compile_external_gdsl.rs`   | `covered` / `external` |
