# Plan: the Applications interface, v0.3.0 (2026-12-01)

## Application Server update

The [Application Server](APPLICATION-SERVER.md) implements the shared dispatch
and local REST portions of phases B and G. The five TSJSON facade names and
their existing request fields remain stable. REST supplies the facade and
operation through the URL. Direct Compute, catalog maintenance, Collections
and Form evaluation are peer services. The survey below describes the earlier tree.

A plan, not yet work. It comes from one mechanical survey of `gds/src/applications`
(28,625 lines) and of the TypeScript callers in `logic/` and `agent/`. The aim, in the
user's words: a "charming third-pass review and upgrade" of a system that never had
its second, speculative-bubble cleanup. The Applications interface is a traditional
service dispatcher. Today only the TS Node interface (TS-JSON) uses it; it should be
ready to open to REST and standards.

## 1. What exists

| Area | Lines | Reached from TS | Notes |
|---|---|---|---|
| `algorithms/` (47 algorithm dispatchers in 6 categories) | 15,743 | 32 calls (`facade: "algorithms"`) | each dispatcher hand-reads request keys and calls a procedure facade |
| `algorithms/machinery/` | 2,218 | indirectly | GDS's `AlgorithmProcessingTemplate` port; also used by 24 files in `procedures/pipelines` |
| `graph_store_catalog/` | 6,393 (1,506 of configs) | 23 calls | list/exists/drop/stream properties/subgraph projection |
| `services/graph_store_dispatch.rs` | 425 | 37 calls (`facade: "graph_store"`) | put/revise/assert graphs from TS |
| `form/` and `form_eval` | 929 | 4 calls | Form evaluation |
| `collections/` and `collections_dispatch.rs` | 2,297 | **none** | Dataset/collections operations |
| `services/tsjson_napi.rs` | 1,141 | the Node boundary | `invoke(request_json)` routes by `facade`, then `op` |
| `config/collections_config.rs` | 670 | n/a | about 25 of its types (tensor/matrix/vector device and layout, eviction, ML optimizations ...) have no use anywhere |

## 2. What is wrong

1. **Every algorithm has two front doors with two configurations.** The Eval catalog
   parses each algorithm's own spec config (strict, camelCase, one name per setting).
   The dispatcher next to it reads the same settings by hand, with its own aliases
   (`weightProperty`, `weight_property`, `traversalDirection`, `trackPaths` ...) and its
   own defaults. They already drifted into a bug: the dispatchers defaulted the weight
   to `"weight"` after the specs had stopped doing so (fixed in `c212484`). 15,743
   lines repeat what 43 spec configs already declare.
2. **Five modes the catalog does not have.** Dispatchers implement stream, stats,
   mutate, write and estimate (18 of each). There is no database to write to, and
   estimate (memory estimation) exists only on the procedure facades.
3. **Copied helpers.** Each category has its own `shared/` request, response and
   result-builder modules, near-copies of each other.
4. **Misplaced machinery and a dependency cycle.** `algorithms/machinery` is used by
   `procedures/pipelines`, so it is not application code. `procedures` imports
   `applications` in 26 files and `applications` imports `procedures` in 37.
5. **Two spellings of op names.** TS calls `listGraphs` and `list_graphs`,
   `streamRelationships` and `stream_relationships`.
6. **Results carry internal node ids** (algorithm audit, F5): the outward API has no
   original-id mapping.
7. **Speculative surface.** The `collections` facade has no caller;
   `collections_config.rs` is mostly configuration for capabilities that do not exist.
   `graph_store_catalog` is a faithful Java port with a config struct per operation.

## 3. Target: one service layer, thin transports

```
TS Node (napi invoke)   REST (later)          the Agent / Form Server
          \                 |                     /
           +---- Request { service, op, params } ----+
                         |
                   Service registry  ->  Response { ok, op, data | error }
                         |
   algorithms  graphStore  graphCatalog  form   (collections: later, its own service)
        |
   Eval catalog (spec configs, modes, outputs)  ->  ShellEvaluator / ProcedureExecutor
```

- **One envelope.** `{service, op, params}` in, `{ok, op, data}` or
  `{ok: false, op, error: {code, message}}` out. The Node boundary is a thin adapter.
  REST maps the same envelope (`POST /v0.3/{service}/{op}` with `params` as the body),
  so opening it is a transport, not a rewrite.
- **One op convention:** camelCase, which TS already mostly uses (`listGraphs`).
- **The algorithms service is catalog-driven.** `algorithms.<name>` with a `mode`:
  `params` are parsed by the spec config (strict, camelCase, one name per setting),
  the run goes through the Eval catalog, and the response echoes the canonical
  configuration (`AlgorithmEntry::parse`). One generic handler replaces the 47
  dispatchers, and the service can list its algorithms, modes and keys from the
  catalog for schema generation.
- **Dependencies point one way:** transports -> services -> Eval/procedures. Nothing
  below imports `applications`.

## 4. Decisions needed before the work (the user's)

1. **Write.** Remove it, or define it as "persist the result to the graph catalog
   under a name" (the Form Server already owns persistence; see the platform ADR).
2. **Estimate.** TS examples call it. Keep it by adding memory estimation to the spec
   (`estimate` on `AlgorithmEntry`), or drop it from 0.3.0.
3. **Mutate through the service.** Mutate returns a changed copy. Should the service
   put it back in the catalog under the request's graph name (GDS behaviour) or under
   a new name?
4. **Node ids in results.** Return original ids at the service boundary (recommended;
   a one-way door).
5. **Collections.** Take it off the Node boundary until it has a caller, and develop it
   as its own service ("the Collections API for ML") later.

## 5. Phases

Each phase is committed and tested on its own; costs are rough.

| Phase | Work | Size |
|---|---|---|
| A. Catalog coverage | Catalog the six algorithms only the dispatchers reach (topological sort, k-spanning tree, Steiner tree, DAG longest path, random walk, prize-collecting Steiner tree) and decide GraphSAGE | M |
| B. Service envelope | `Request`/`Response`, the service registry, the Node adapter on top; op names camelCase | S–M |
| C. Algorithms service | the catalog-driven handler, per the decisions in section 4; move the TS examples to it; delete the 47 dispatchers and the category `shared/` copies (about 15,000 lines) | L |
| D. Machinery and the cycle | move `algorithms/machinery` to where `procedures/pipelines` can own it; remove every `procedures -> applications` import | M |
| E. Graph store and catalog services | one op convention; trim the per-op config structs to what the ops read; strict params like the algorithm configs | M |
| F. Speculative removal | remove `collections_config.rs`'s unused types; move the collections facade off the Node boundary | S |
| G. REST transport | an HTTP adapter over the same registry (design first; build when there is a user) | M, later |

Suggested order: decisions -> A -> B -> C (the live interface, and the biggest
deletion) -> D -> F -> E -> G.

## Status (2026-12-01)

- **Decisions taken for this round** (revisitable): Write dropped; Estimate dropped from
  the algorithms API; mutate replaces the catalog graph under its name (GDS behaviour);
  node ids unchanged for now; collections untouched ("good fantasy").
- **Phase A done:** topological sort, k-spanning tree, Steiner tree, DAG longest path
  and random walk are cataloged specs (48 algorithms).
- **Phase C done:** `applications/algorithms/service.rs` is the algorithms service.
  Request `{op, mode, graphName, config}` (plus the transport's `kind`, `facade`,
  `user`, `databaseId`); strict; `op: "list"` lists algorithms and modes. The 47
  dispatchers, the category `shared/` copies, the prelude, `algorithms_dispatch.rs`
  and the unused KGE handler are deleted (13,500 lines). `machinery/` and `metadata/`
  stay, as do `procedures/pipelines`. The TS schema for algorithm calls is one generic
  shape; the TS examples send settings in `config`; the seven estimate examples are
  deleted.
- **Found and fixed on the way:** `graph_store` `put` failed for any graph with
  relationship properties (its store had an empty schema since 2026-11-26).
- Not done: phase B's envelope for the other facades, D, E, F, G.

## 6. Risks

- The TS client (`logic/src/absolute/core/gds-link.client.ts` and the examples) changes
  with the envelope and op names; it is the only caller, so it moves in the same
  commits.
- Estimate and write semantics change or disappear; the TS estimate examples follow
  decision 2.
- Phase C depends on the catalog covering everything the dispatchers reach (phase A).
