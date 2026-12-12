# Revisiting MATCH and OPTIONAL MATCH

Layer: Kernel. Target: conceptual validity and empirical adequacy. The FQ
source mapping, reference execution and explicit limits preserve reflexive
consistency and dialectical mediation.

Compare [FlowQuery Match](../../../../../ref/flowquery/src/parsing/operations/match.ts)
with [Rust Match](match_operation.rs). Path owns Match, which owns Patterns.
The earlier `gql_ir::OptionalLink` remains a narrow Polars lowering operation,
not the implementation of the new runtime's OPTIONAL MATCH.

## Source correspondence

- FQ constructor accepts patterns and optional; Rust Match does likewise.
- FQ run initializes Patterns, traverses complete matches and invokes the next
  operation. Rust initialize binds data; next resumes traversal; run supplies
  an iterator of row snapshots. Path initializes it automatically.
- All patterns in one clause share relationship uniqueness. A new clause
  has its own scope, allowing reuse of a previous clause's Link.
- Multiple matches retain multiplicity. OPTIONAL emits one fallback only if
  the entire clause produced no complete match for this incoming row.
- Incoming Node bindings correlate by identity and namespace through Patterns.
  A bound null does not become a fresh variable. Incoming graph bindings are
  preserved; only fresh declarations are null-extended on an optional miss.
- Reset, error and iterator drop release claims and clear partial bindings.

FQ holds current row bindings on AST objects and runs downstream operations.
Until that full Operation/AST protocol is ported, MatchRow exposes graph
bindings as Rust Node/Link/Path/Null variants. It is a query row, not FQ's
process-wide LET Bindings registry. Bind a new input row for every upstream
row; reset/run retain the current input. Match clones start without inputs.

## Verified departure from upstream

In the checked FQ source, the OPTIONAL fallback clears only Node values.
Running a successful row followed by a miss can expose the previous Link
value. With edges ab1, ab2, bc, the miss for c returns b=null but r.id='bc'.
Our fallback null-extends every fresh Node, Link and named Path and preserves
only the incoming bindings. A Rust regression covers that exact ordering.
This also agrees with the existing Polars OptionalLink null-extension tests.
We deliberately do not reproduce the stale-Link behavior.

## Reads during traversal

`Path::matches_with_resolver` and `Match::run_with_resolver` add a borrowed
cursor for [dependencies within one MATCH](../base_frame/FLOWQUERY-DATA-PARITY.md#dependencies-within-one-match).
It keeps the same relationship scope across patterns, checks cancellation
on resume and releases active claims on errors or early drop. This extension
uses the existing depth-first traversal. The original eager APIs remain available.

## Frames

Path's managed-object Frames now include a one-row match table holding the
optional flag. Pattern definitions still use their existing Frames. Older
managed frames without that table reconstruct as ordinary MATCH; legacy
plan-only Path layout is unchanged. Inputs, output rows and active traversal
positions remain transient and reconstruct empty.

## Remaining work

This graph-binding operation supports fixed hops and variable hop ranges.
Full Operation chaining,
general WHERE evaluation and extraction/pushdown, projection/RETURN, scalar
row values, LIMIT saturation, incremental provider paging and full AST
NodeReference/LinkReference behavior remain pending. Bound Link references
are refused explicitly; an unrelated incoming Link binding is preserved.
Pattern.verify still refuses a zero-only range.

[Polars OptionalLink](../base_frame/gql_match.rs) joins two bound endpoints
by ID and namespace. It preserves input order and candidate order within
each input. The [replay test](tests.rs) compares live bindings with returned
rows and Link provenance. Live MATCH also supports fresh Nodes and complete
multi-Link optional chains.
GraphFrame's small external parser is unchanged; these operations are built
through the internal Component API.

Upstream MIT notice: `../node/FLOWQUERY-LICENSE`.
