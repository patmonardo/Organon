# FlowQuery Pattern → Path Component

Layer: Kernel. Target: conceptual validity and empirical adequacy. Source
mapping, executable cases and explicit gaps preserve reflexive consistency
and dialectical mediation. This covers fixed hops and variable hop ranges.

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

One Link in a pattern can also have a bounded range, such as
`Hops { min: 1, max: 2 }`. Path suspends a separate cursor at each hop.
That lets each branch from a pair of parallel Links visit the same downstream
Link after the previous branch releases its claim. The named Path interleaves
Nodes and Links in traversal order. A named Link binding has one record for
a one-hop match and an ordered list for a longer match.

For `Hops { min: 0, max: 2 }`, Path first tries the starting Node as the
target, including the target's usual constraints. The endpoint variables both
bind to that identity, the named Link binds to null, and the Path value shows
the shared Node once. The usual Link cursor then resumes with the positive-hop
alternatives. As in FlowQuery, the default `0..1` configuration denotes an
ordinary single Link.

Link property checks now begin at the minimum hop count in both eager
and provider traversal. This changes the earlier Rust behavior for ranges
with minimum greater than one. Type, graph and uniqueness checks apply on
every hop. FlowQuery skips its match-stack push below the minimum. Oculus
keeps those prefix Links as evidence for the full walk. A cycle may be
returned at a valid endpoint. The driver stops extending that segment once
the endpoint revisits an earlier Node in the same namespace.

Use `Hops { min: 2, max: -1 }` for an open-ended range. The same cursor
continues until it exhausts the eligible Links or reaches a cycle. The Rust
API uses the `-1` marker directly. The FlowQuery parser represents an omitted
upper bound as `Number.MAX_SAFE_INTEGER`.

On the reference fixture with parallel Links `ab1` and `ab2`, followed by
`bc`, the checked FlowQuery build returned three rows for `1..2`. Its
two-hop row reported `ab1` in both positions. The Rust regression expects
four rows with Link sequences `ab1`, `ab1/bc`, `ab2`, and `ab2/bc`.

```sh
cargo test -p gds --lib bounded_variable_hops_keep_parallel_paths_and_resume_at_each_depth
```

NodeData.find now advances the inherited Data scan position, matching FQ
Data's behavior when find and next are mixed. LinkData already does so.

## Live WHERE

`Path::matches_where` adds an execution-scoped scalar condition to a live
MATCH. The [provider rules](../base_frame/FLOWQUERY-SOURCE-PARITY.md#where-on-live-match-rows)
describe eligible Node terms and the final Polars check. OPTIONAL MATCH
preserves an incoming row when no complete candidate satisfies the condition.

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

Use `Path::initialize_patterns_with_resolver` to materialize a MATCH from
an already selected provider or definition pair. The caller owns the
resolver and can close it before iterating matches. The Object Frames retain
the materialized candidates, so a reopened Path can match from those tables.

For [dependent reads within one MATCH](../base_frame/FLOWQUERY-DATA-PARITY.md#dependencies-within-one-match),
use `Path::matches_with_resolver`. The cursor owns a working copy of the
clause and borrows the resolver throughout traversal. Specializations stay
local to the cursor. The authored Path and its persisted layout stay unchanged.
A Link reads after its anchor binds. A dependent target reads after a candidate
Link is claimed. Resuming the cursor retains the claim until backtracking.
A reverse traversal over two parallel Links therefore yields the two ordered
pairs of distinct Links and excludes both self-pairs.

## Remaining source work

- An explicit zero-only range. The checked FlowQuery build traversed one Link
  for both `0..0` and `0..1`. Rust refuses `0..0`. Variable hop ranges run
  through typed Path MATCH. The Statement Runner and external query frontends
  remain separate.
- Full NodeReference/LinkReference chain elements, mutable AST ownership and
  PatternExpression. Repeated identifiers cover only the binding constraint.
- [Fixed-hop provider reads](../base_frame/FLOWQUERY-SOURCE-PARITY.md#fixed-hop-provider-reads)
  batch starting Nodes and [deeper hops](../base_frame/FLOWQUERY-SOURCE-PARITY.md#batching-deeper-hops)
  with filtered destination prefetch. [Variable-length reads](../base_frame/FLOWQUERY-SOURCE-PARITY.md#variable-length-provider-reads)
  suspend independent provider cursors. Cross-branch batching remains open.
- [Endpoint planning](../base_frame/FLOWQUERY-SOURCE-PARITY.md#endpoint-planning)
  covers pinned identities, supported static Node equalities and provider
  estimates. Ranking bound Node references remains open.
- Multi-graph catalog management and write clauses.

Upstream MIT attribution: `../node/FLOWQUERY-LICENSE`.
