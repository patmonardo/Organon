# FlowQuery Pattern → Path Component

Layer: Kernel. Target: conceptual validity and empirical adequacy. Source
mapping, executable cases and explicit gaps preserve reflexive consistency
and dialectical mediation. This is a fixed-hop slice, not complete parity.

| FlowQuery source | Organon destination |
| --- | --- |
| `graph/pattern.ts` | `pattern.rs`: alternating chain, identifier, start/end nodes, fetchData, traversal and ordered values |
| `graph/patterns.ts` | `patterns.rs`: nested traversal, bindings and one shared MATCH scope |
| `graph/data.ts`, `node_data.ts`, `relationship_data.ts` | Existing NodeData and LinkData cursors; used directly by traversal |
| Inherited `ASTNode.value` | Shared AstNode trait implemented by Pattern |
| Organon Component/Frame protocol | `component.rs` owns Patterns and graph sources; `frames.rs` persists and reconstructs their definitions |

## The Component and its objects

Path coordinates the graph's Node/Link sources and a Match operation, which
owns the Pattern objects. See `MATCH-PARITY.md` for MATCH/OPTIONAL semantics. Its
existing GDSPlan stage remains executable through collect/optimized/plan.
Pattern execution is exposed through next_match, match_value and pattern_values; collect
still executes the stage plan. GraphSources is the current representation of
an abstract graph's two lazy sources, not a new database implementation.
validate_graph materializes and checks graph identity/endpoint invariants.

PathObject is a distinct ordered walk through a graph. Its pre-existing
KnowledgeGraph API retains the compatibility alias path::object::Path.
PatternValue contains the current ordered Node and Link bindings; it is not
an arbitrary graph and not yet a PathObject conversion.

## Traversal correspondence

FQ generators suspend with the chain bound. Rust next returns true with the
same binding lifetime: until next or reset. Pattern.traverse and
Patterns.traverse are iterators over owned snapshots. Dropping an iterator
resets its cursor and releases held uniqueness claims. Errors also release
claims; no full result set is buffered.

The traversal resumes existing Node.next/find and Link.find cursors. It
binds Link start/end snapshots, follows stored endpoint namespaces and
claims/releases Link identities while backtracking. Distinct Pattern slots
receive distinct scope membership even when built from a cloned Link
template. Repeated Node identifiers must retain the same identity/namespace,
within a pattern and across Patterns. This supplies that binding constraint
without claiming a full NodeReference/AST ownership protocol.

NodeData.find now advances the inherited Data scan position, matching FQ
Data's behavior when find and next are mixed. LinkData already does so.

## Managed Object Frames

Ordinary plan-only Path frames keep their original representation. Managed
Paths also persist the Match operation's optional flag in a match table. A Path with managed
objects adds a versioned managed table, pattern/element indexes, graph-source
plan frames, per-element configuration/labels/property names, Node appearances,
Link plans and explicit LinkData tables when present. Constraint expressions
are carried in serialized Polars plan frames, not JSON source strings.

The Component protocol now supports an optional Object Frame index. Path
supplies it, and FrameFolder uses it to read all managed tables back from
disk. Fixed-schema Components keep their existing behavior. Index entries
are checked names, not arbitrary filesystem paths. Rewriting a Path removes
obsolete tables for that Component and stage; missing indexes/tables and
unindexed tables are refused. Legacy plan-only Paths retain their layout.

Path's driver validates dynamic schemas, positions, kinds, expression/name
correspondence, required tables and configuration; unknown frames are refused.
Reconstruction produces fresh cursors, bindings and scopes. Query position and
active uniqueness claims are intentionally transient. Node and Link's existing
standalone stage drivers remain unchanged; these additional tables belong to
the Path-managed Pattern definitions.

## Remaining source work

- Variable hops, including zero-hop results, unbounded traversal and the
  associated Pattern.values flattening. Non-single-hop requests currently
  fail explicitly; hop bounds can be persisted as definitions.
- Full NodeReference/LinkReference chain elements, mutable AST ownership and
  PatternExpression. Repeated identifiers cover only the binding constraint.
- Full DataResolver/catalog registration, provider access, virtual definitions,
  query contexts, cancellation and provenance. An eager query-local DataResolver
  and DataCache now serve fetch_data, sharing source materialization across
  Patterns while returning independent in-memory cursors. See
  `../base_frame/FLOWQUERY-DATA-PARITY.md`.
- Provider-dependent traversal reversal and selectivity planning in FQ Pattern.
- Multi-graph catalog management and write clauses.

Upstream MIT attribution: `../node/FLOWQUERY-LICENSE`.
