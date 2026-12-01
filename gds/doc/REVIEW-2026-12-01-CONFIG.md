# Review: the Config module and how algorithms use it (2026-12-01)

A cheap, single pass: the `config/` module read in full; every algorithm config in
`algo/**/spec.rs` surveyed mechanically (53 structs, 312 fields); no agents. It feeds
a later, larger Config upgrade. One convention was settled now (section 3); the rest
is recorded for the upgrade.

## 1. What exists

`gds/src/config/` (2,840 lines):

| Piece | What it is | Used outside `config/` |
|---|---|---|
| `ValidatedConfig` (`config_trait.rs`) | `validate() -> Result<(), ConfigError>` | 67 files: the one trait that is everywhere |
| `ConfigError`, `validate_*` helpers (`validation.rs`) | error type; range, positive, non-empty, property-key checks, each twice (associated fn and free fn) | widely |
| `Config` marker and capability traits (`base_types.rs`): `ConcurrencyConfig`, `IterationsConfig`, `WriteConfig`, `RelationshipWeightConfig`, `EmbeddingDimensionConfig`, `FeaturePropertiesConfig` | Java-style "config mixins" | 1–16 files each; most algorithm configs implement none |
| `AlgoBaseConfig`, `MutateConfig`, `BuilderConfig` | shared struct fragments | 9–11 files |
| `DefaultsManager`, `LimitsManager`, `ConfigPipeline` (`defaults.rs`, `limits.rs`, `manager.rs`) | per-user defaults and limits applied to JSON before parsing (GDS's admin defaults/limits) | 1–2 files: built, not wired into the executor |
| `algo_config.rs` | re-exports three algorithm configs and implements the marker traits for them | compatibility shim |
| graph, graph-store, I/O, collections, model, Pregel configs | non-algorithm configs | their own modules |
| `README.md` | describes builders such as `PageRankConfig::builder()` that no longer exist | stale |

The algorithm configs themselves live beside each algorithm in `spec.rs`, which is
right: the spec owns its configuration. `define_algorithm_spec!` deserializes into the
spec's `config_type`, calls its `validate()`, and re-serializes. That re-serialized
JSON is the configuration the run uses and its receipts record.

## 2. How the algorithm configs differ (before this pass)

| Aspect | Spread |
|---|---|
| Key spelling | 42 structs: snake_case fields with camelCase `alias`es (182 aliases); 11: `rename_all = "camelCase"`; 28 fields: `rename` (camelCase only, so the snake spelling was silently dropped; e.g. K1Coloring `max_iterations`) |
| Canonical form in receipts | snake_case for 42 algorithms, camelCase for 11 |
| Defaults | per-field `default = "fn"` (most); struct-level `#[serde(default)]` (5, which makes every field optional, including ones that must be required); some required fields had a `default` and an empty-check instead (fixed for modularity, conductance, indirect exposure) |
| Validation | inherent `validate()` (37) and/or `ValidatedConfig` (44); 9 configs have neither trait impl; cross-field rules are sparse |
| Error text | some name the camelCase key, some the snake field, some both (`"Configuration parameter 'communityProperty' is invalid: community_property"`) |
| Weight property | `weight_property`, `relationship_weight_property`, `weightProperty`, a boolean `hasRelationshipWeightProperty`; GDS's key is `relationshipWeightProperty` |
| Mode parameters | `mutateProperty`, `nodeLabels`, `writeProperty` are read from raw JSON by the executor, not declared on any config |
| Concurrency default | 4, 1 or `num_cpus` depending on the algorithm (path algorithms now 4) |

## 3. Settled in this pass: camelCase keys

- Every algorithm config now has `rename_all = "camelCase"`. The canonical key (what
  `parse_config` emits and receipts record) is camelCase for all 43 cataloged
  algorithms.
- The snake_case spelling of each key is still accepted as an alias, so no existing
  caller breaks. Dropping the aliases is the upgrade's decision (the no-back-compat
  rule says drop them).
- The weight property's canonical key is `relationshipWeightProperty` in every
  algorithm that has one; `weightProperty` and the snake spellings are aliases.
- `AlgorithmEntry::parse` returns the canonical configuration, defaults filled in.
- Test `configuration_keys_are_camel_case` (catalog) parses every cataloged
  algorithm's configuration, fails on any snake_case canonical key, and checks the
  snake spelling of each key parses to the same configuration. A new algorithm that
  drifts fails it.

### Then, the same day: strict, one name per setting

At the user's direction ("no backward compat unless needed"), the snake_case aliases
went too. Every algorithm config is `deny_unknown_fields`: one camelCase name per
setting, any other spelling refused with serde's "unknown field `x`, expected one
of ..." message. 249 aliases removed. Where a setting had a real alternative name,
GDS's name won: `relationshipWeightProperty`, KNN `topK`, spanning tree
`sourceNode`, closeness `useWassermanFaust`. The executor and the catalog strip the
mode parameters (`mutateProperty`, `nodeLabels`, `writeProperty`,
`catalog::algorithm_settings`) before parsing, and the catalog's key-probing code is
gone: serde does that job now. The convention test asserts snake spellings are
refused.

Still open: the application dispatchers (`applications/algorithms/*`) read request
keys by hand with their own aliases and defaults; they should parse into the spec's
config instead.

## 4. For the Config upgrade

Recommended shape, in order of how much it decides for users:

1. **One declaration per setting.** A config struct is the single source of truth:
   camelCase key, type, default (or required), and its rule. No struct-level
   `serde(default)`; required settings have no default and fail as "missing field".
2. **Done:** snake_case aliases dropped, configs strict (see section 3).
3. **Declare the shared settings once.** `concurrency`, `relationshipTypes`,
   `nodeLabels`, `relationshipWeightProperty`, `randomSeed`, `maxIterations`,
   `tolerance` recur in most configs with different defaults and docs. A small set of
   embeddable structs (`#[serde(flatten)]`), replacing the unused capability traits,
   would give them one default and one validation each.
4. **Mode parameters on the config.** `mutateProperty` / `nodeLabels` become a
   declared `MutateConfig` (flattened) instead of raw-JSON reads in the executor.
5. **Validation in two places only:** the struct's `validate()` for config-only rules
   (ranges, cross-field), and the spec's after-load validation for graph-dependent
   rules (a property exists and has the right type, a node id is in range). Today the
   second is always empty (audit F1).
6. **Done:** configuration error messages in `algo/` name the canonical camelCase key (85 messages). Builder errors that name a Rust method (`weight_property(..)`) are left as they are.
7. **Done:** `DefaultsManager`, `LimitsManager` and `ConfigPipeline` deleted (built,
   never wired in), with their test.
8. **Done:** `algo_config.rs` re-exports deleted; README rewritten.
9. **Done:** one `validate` per algorithm config. The inherent `validate()` bodies
   moved into `ValidatedConfig` impls (40 configs); call sites import the trait.

Not done here, deliberately: the per-setting cleanups in the audit (`minBatchSize`,
BFS/DFS `trackPaths`), shared-settings structs, and the managers.
