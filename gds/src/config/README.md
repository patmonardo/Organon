# Configuration

## Algorithm configuration

Each algorithm owns its configuration, beside its spec in `algo/<name>/spec.rs`.
`define_algorithm_spec!` parses the caller's JSON into that type, validates it, and
re-serializes it: the result is the canonical configuration a run uses and its
receipts record.

Conventions, enforced by `configuration_keys_are_camel_case_and_strict` in
`projection/eval/algorithm/catalog.rs`:

- `#[serde(rename_all = "camelCase", deny_unknown_fields)]`: one camelCase name per
  setting; any other key is refused with serde's "unknown field" message.
- A required setting has no default, so leaving it out fails as a missing field.
  Optional settings have a per-field `#[serde(default = ...)]`; no struct-level
  `default`.
- Validation is `ValidatedConfig::validate` (the only `validate`): config-only rules
  such as ranges and cross-field constraints.
- Mode parameters (`mutateProperty`, `nodeLabels`, `writeProperty`) are not
  algorithm settings; the executor reads them and strips them before parsing
  (`catalog::algorithm_settings`).
- The weight setting is `relationshipWeightProperty`; absent means unweighted.

## This module

- `config_trait.rs`: `ValidatedConfig`.
- `validation.rs`: `ConfigError` and the `validate_*` helpers.
- `base_types.rs`: shared capability traits and fragments (`ConcurrencyConfig`,
  `MutateConfig`, ...), used by some configs.
- Graph, graph-store, I/O, collections, model and Pregel configurations.

## Graph schema

Configuration selects labels, relationship types and properties for a run.
GraphStore, trained models and their metadata share
[`crate::types::schema::GraphSchema`](../types/schema/graph_schema.rs).
Use `GraphSchema::empty()` for an empty schema.

The review that set these conventions, and what remains for the Config upgrade:
`gds/doc/REVIEW-2026-12-01-CONFIG.md`.
