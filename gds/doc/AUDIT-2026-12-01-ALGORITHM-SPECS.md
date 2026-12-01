# Audit: the algorithm spec files (2026-12-01)

Scope: every `gds/src/algo/**/spec.rs`, the `define_algorithm_spec!` macro, and the
Eval executor and catalog that run them. Five reviewers read the specs by family
(paths, centrality, community, embeddings/similarity, uncataloged). I read the
framework and checked the most serious claims at runtime.

How to read the marks:
- **run**: confirmed by running the algorithm through the Eval catalog
- **code**: seen in the code
- **parity?**: a difference from Neo4j GDS given from memory, still to be checked
  against the Java source

Paths are relative to `gds/src/`.

## 1. Framework: deficiencies every spec inherits

| # | Deficiency | Where | Mark |
|---|---|---|---|
| F1 | `validation_config` is always empty. Before-load and after-load validation never run: nothing checks that a source node exists, that a property is present, or that a property has the right type. Graph-shape errors surface inside `execute` (hashgnn, indirect_exposure) or turn into silent zeros (modularity). | `projection/codegen/algorithm/focused_macros.rs` | code |
| F2 | `consume_result` returns the same full output for every mode, so **Stats is Stream** and **WriteNodeProperty writes nothing**. Specs that compute real statistics throw them away (knn, filtered_knn, node_similarity). | same | run (bfs, dfs, celf, fastrp) |
| F3 | Mutate exists only for node properties. `MutateRelationship` is in `ExecutionMode` but the executor never handles it, so knn, node similarity, to_undirected, collapse_path, spanning tree and the path algorithms cannot mutate the way GDS does. | `projection/eval/algorithm/executor.rs` | code |
| F4 | `ExecutionContext` has no termination flag and no progress tracker. Every spec makes its own `TerminationFlag::running_true()` and tracker, so a TaskDaemon stop cannot reach inside a call and progress never reaches the caller. | `projection/eval/algorithm/execution_context.rs` | code |
| F5 | Outputs are indexed by internal node id, with no mapping back to original ids. Inputs such as PageRank `sourceNodes`, node2vec `sourceNodes` and Leiden `seedCommunities` are also read as internal ids. | all specs | code |
| F6 | A spec without `config_type` passes raw JSON through. fastrp, hashgnn, node2vec and graphsage parse their config inside `execute`, so errors come after the graph is loaded and the catalog's unread-key check cannot see them. | fastrp, hashgnn, node2vec, graphsage | code |
| F7 | Every `execute` parses and validates its config a second time (Leiden three times), often reporting config errors as `InvalidGraph`. | all specs | code |
| F8 | `result_consumer.rs` (449 lines of per-mode consumers) is never called. | `projection/eval/algorithm/result_consumer.rs` | code |
| F9 | Conventions drift: `rename` vs `alias` vs `rename_all`; direction is a free string with a per-spec enum ("both" vs "undirected"); concurrency defaults to num_cpus, 4 or 1; the fallback for a missing weight is 0.0, 1.0 or NaN. Tests never run `execute` on a real graph. | all specs | code |
| F10 | The procedure facades (`procedures/**`) are a second implementation of each algorithm. The facades have mutate for all 9 centralities, knn relationships, and the six uncataloged algorithms; the specs mostly do not. | `procedures/` vs `algo/*/spec.rs` | code |

## 2. Declared modes that do not work

| Algorithm | Declared | What happens | Mark |
|---|---|---|---|
| louvain, scc, wcc | MutateNodeProperty | fails: "MutateNodeProperty not supported for this algorithm" | run |
| spanning_tree | MutateNodeProperty | no mutate block; GDS mutates relationships here | code |
| hits | MutateNodeProperty | writes hub scores only; authority scores and `hubProperty`/`authProperty` are dropped | run |
| index_inverse | Stats | validates config and reports the input graph's counts; the real `compute` cannot be reached | code |
| to_undirected, collapse_path | Stats | builds the transformation plan and discards it; the honest mode is MutateRelationship (F3) | code |
| graphsage | Stream | `execute` always errors; no train spec | code |
| all `WriteNodeProperty` (astar, bellman_ford, bfs, delta_stepping, dfs, dijkstra, yens, louvain, scc, spanning_tree, wcc) | Write | returns the Stream output; nothing is written (F2) | run (bfs, dfs) |

The catalog says 9 algorithms can mutate; 5 do (degree_centrality, fastrp, harmonic,
hits with the defect above, pagerank).

## 3. Correctness defects

| Severity | Algorithm | Defect | Mark |
|---|---|---|---|
| high | dijkstra, yens, astar, delta_stepping, all_shortest_paths | Always select relationship property `weight`, so they fail on any graph without one, including every graph projected from a Dataset ("Relationship property is not materialized for type : weight"). | run (dijkstra, yens) |
| high | bellman_ford | No weight-property option; with no single auto-selected property every edge costs 0.0. | code |
| high | node_similarity, filtered_node_similarity | Pairs only toward higher node ids and never mirrors them; top-K comes from a partial set and the highest ids get no rows. | run (nodes 10 and 11 of 12 have no rows; 0 pairs with target < source) |
| high | filtered_node_similarity | One label filter given restricts both sources and targets. | code |
| high | all_shortest_paths | Incoming and undirected neighbours read `target_id()` on inverse cursors (yielding the node itself), and direction is reversed twice. | code |
| high | all_shortest_paths | Streaming finishes the whole run first, then holds three O(V²) copies; `max_results` stops nothing. | code |
| high | delta_stepping | Bin index `distance/delta` allocates every bin up to it; a small delta with large weights can exhaust memory. With `store_predecessors=false` the result is empty. | code |
| high | indirect_exposure | Divisor clamped with `.max(1.0)`; the edge weight never enters the numerator; zero tests. | code, parity? |
| high | pagerank (eigenvector variant) | Divides each score by degree, which turns eigenvector centrality into a random-walk measure. | code, parity? |
| high | hashgnn | A non-binary feature without `binarizeFeatures` panics on user input; every compute error is reported as "terminated". | code |
| high | fastrp | `relationshipWeightProperty` never selects a property; weighting depends on the view auto-selecting one. `featureProperties` are dropped when `propertyDimension` is 0, the default. | code |
| high | approx_max_kcut | Default `minCommunitySizes=[0,0]` makes any `k` other than 2 fail validation. | run |
| high | modularity, conductance | A required community property is a defaulted `String`, giving the message "Configuration parameter 'communityProperty' is invalid: community_property". modularity reads a double-typed community property as 0 communities with modularity 0.0. | run, code |
| medium | wcc | `threshold` without `relationshipWeightProperty` is accepted. | code |
| medium | leiden | `exp(gain/theta)` overflows for gains above about 7, so refinement becomes greedy; `maxLevels` is silently ignored (the key is `max_iterations`). | code |
| medium | louvain | `theta` (a Leiden parameter) parsed and unused; gamma range [0,10] admits 0, which the inner optimisation rejects. | code |
| medium | betweenness | Sampling takes the first k node ids, not a random sample; negative weights skipped silently. | code |
| medium | betweenness, closeness | Default direction "both" treats a directed graph as undirected. | code, parity? |
| medium | degree_centrality | `weighted: true` without a property name uses `weight` silently. | code |
| medium | pagerank | `sourceNodes` all out of range silently falls back to plain PageRank. | code |
| medium | label_propagation | Relationships missing the weight property get 0.0 and drop out of voting. | code |
| medium | node_similarity | `similarityCutoff` default 0.1 drops low pairs silently. | code, parity? |
| low | bfs, dfs, dijkstra, bellman_ford, astar | Mock-graph fallbacks in production code (`unwrap_or(100)`, hardcoded adjacency, `idx*0.01` coordinates). | code |

## 4. Configuration: what a user must type that should have a default

| Algorithm | Required today without a default | Mark |
|---|---|---|
| bellman_ford | `track_negative_cycles`, `track_paths`, `concurrency` (neither tracking flag exists in GDS) | run |
| delta_stepping | `delta`, `concurrency`, `store_predecessors` | run |
| dijkstra | `target_nodes` (empty already means all), `track_relationships`, `concurrency`, `use_heuristic` (does nothing) | run, code |
| yens | `k`, `track_relationships`, `concurrency` | run |
| astar | `concurrency` (used only for progress) | code |
| spanning_tree | `start_node_id`, `compute_minimum` (siblings say `source_node`) | run |
| all_shortest_paths | `algorithm_type`, `concurrency`, `stream_results` | run |
| topological_sort, kspanningtree (uncataloged) | `concurrency`; `source_node`, `k`, `objective` | code |

Unread or unused configuration accepted in silence: `minBatchSize` (four community
specs and fastrp), `concurrency` in sequential algorithms (articulation_points,
bridges, scc, leiden, approx_max_kcut, spanning_tree), `track_paths` (bfs, dfs),
`apply_rerouting` (steiner_tree), `use_heuristic` (dijkstra), Louvain's `theta`,
`hasRelationshipWeightProperty` (approx_max_kcut, conductance). The Shell refuses
keys a spec does not read (catalog `check`), but direct `run` calls and the
no-`config_type` specs (F6) do not.

## 5. Missing mutate, by what it would write

- **Node property, facade already has it:** betweenness, closeness, articulation_points, bridges, celf.
- **Node property, GDS has it:** leiden, label_propagation, k1coloring, kcore, triangle, node2vec, hashgnn, scale_properties, kmeans. Also wcc, scc and louvain, which already declare it.
- **Relationships (needs F3):** knn, filtered_knn, node_similarity, filtered_node_similarity, to_undirected, collapse_path, spanning_tree, the path algorithms.

## 6. Not in the catalog

Six complete algorithms with tests are reachable only through the procedure builders:
topological_sort (S), kspanningtree (S), steiner_tree (S), dag_longest_path (S–M),
random_walk (S–M) and prize_collecting_steiner_tree (M). Four carry a dead stub
`*AlgorithmSpec` struct. Shared internals that need no spec: msbfs, traversal,
`algorithms/`, triangle/intersect.

Not present at all: local clustering coefficient (small, on top of triangle), the
link-prediction functions (Adamic-Adar and the rest), Speaker-Listener LPA (only an
enum label), HDBSCAN, max-flow, clique counting. Eigenvector and ArticleRank exist
as PageRank variants.

## 7. Suggested order of work

1. **Done (2026-12-01).** dijkstra, yens, astar, delta_stepping, all_shortest_paths
   and bellman_ford (and their procedure builders) take an optional `weightProperty`.
   Absent means unweighted: every relationship costs 1.0 even when the graph has a
   single property the view would otherwise auto-select. Named and missing is an
   error. Test: `path_algorithms_run_unweighted_on_a_graph_without_weights`.
   Original item: **Weightless graphs (F-high, small).** Make `weight_property` optional in the
   path specs (no selector means unweighted, cost 1.0), add one to bellman_ford.
   This unblocks shortest paths on every Dataset graph.
2. **Mutate part done (2026-12-01).** wcc, scc and louvain mutate (community or
   component id as a long property); HITS writes both scores, named
   `mutateProperty` + `hubProperty` / `authProperty`; spanning_tree no longer declares
   mutate (GDS writes relationships there, which needs F3). Mutate blocks share
   `projection/eval/algorithm/mutation.rs`. Tests: every declared mutate mode writes
   a property; community ids round-trip. Still open from this item: Write and Stats
   (F2). Original item: **Modes that lie.** Implement mutate for wcc, scc and louvain; fix HITS mutate;
   drop `WriteNodeProperty` until something writes, or give Stats its own summary
   output (F2). Add a catalog test that every declared mutate mode writes a property,
   the check this audit ran by hand.
3. **Done (2026-12-01): node_similarity pairing (and filtered defaults),
   approx_max_kcut default, all_shortest_paths direction, delta_stepping bins.**
   Each has a catalog regression test. Also done: delta_stepping's
   `storePredecessors` removed (internal and always true in GDS);
   modularity/conductance require an integer `communityProperty`; hashgnn returns
   an error for a non-binary feature instead of panicking; indirect_exposure follows
   the Java source (`ref/algo/indirectExposure`): messages scaled by relationship
   weight, divided by the receiver's own total transfer, no clamp, and
   `sanctionedProperty` required. Exposures can exceed 1 under that formula, as in
   GDS; a node with no outgoing transfers divides by 1 where Java would divide by 0. Original item: **Wrong answers.** node_similarity pairing, all_shortest_paths direction,
   delta_stepping bins, approx_max_kcut default, modularity/conductance required
   property, hashgnn panic, indirect_exposure.
4. **Done in part (2026-12-01).** Path algorithms default every setting but source
   and target (GDS values: concurrency 4, Yen's k 1, delta 2.0); fastrp, hashgnn and
   node2vec declare `config_type` and gain `relationshipTypes`; fastrp selects its
   named weight property and reads weights only when one is named; removed
   dijkstra `use_heuristic`, louvain `theta`, and `hasRelationshipWeightProperty`
   (conductance, approx_max_kcut, whose application dispatcher read the weight
   property name as a boolean). Not done: `minBatchSize`, bfs/dfs `track_paths`,
   one naming convention. Original item: **Configuration.** `config_type` for fastrp, hashgnn and node2vec (F6); defaults
   for the fields in section 4; remove or wire up the unused fields; one naming
   convention (camelCase keys with snake_case aliases).
5. **Framework.** Real `validation_config` (F1), termination and progress in
   `ExecutionContext` (F4, finishing the TaskDaemon stop), original-id mapping (F5),
   then `MutateRelationship` (F3) and the uncataloged six.

Parity items marked `parity?` should be checked against the Java GDS source before
changing defaults.
