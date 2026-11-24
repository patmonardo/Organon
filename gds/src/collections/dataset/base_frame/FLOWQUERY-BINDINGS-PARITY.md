# FlowQuery LET bindings

Layer: Kernel. Target: conceptual validity and empirical adequacy. Source
mapping and explicit representation/execution limits preserve reflexive
consistency and dialectical mediation.

Source: `ref/FlowQuery/src/graph/bindings.ts`; implementation: `bindings.rs`.
This is the LET-value registry, separate from Path MatchRow/MatchBinding.
Like Database's Rust port, it is owned by its caller, not a global singleton.

Bindings implements set/get/has/delete/clear/get_entry/is_refreshable,
register_refreshable/invalidate/materialize. BindingEntry retains FQ's value,
statement, refresh flag/interval, timestamp and primed state. Monotonic Instant
replaces Date.now for freshness. Ordinary null is a present value; absence or
an invalidated value is None. has still reports an invalidated entry.

Plain values can be replaced; refreshable entries require an explicit drop
before replacement, and registration refuses any existing name. get does not
execute a statement. materialize does nothing for plain/missing/fresh entries.
Invalidation clears a refreshable value and forces its next materialization.
Expired entries execute the same native Statement AST used by VirtualStatement.
A failed refresh retains a previous good value (unless explicitly invalidated)
and clears the refresh-in-progress guard, as in FQ.

BindingValue is a Rust sum type: ordinary JSON primitives/arrays/maps retain
Value shape, while computed query records retain their GDSDataFrame. This is
an in-memory value API, not JSON persistence in the Frame protocol. There is
no automatic conversion between the two representations. Refreshed statements
produce Records rather than converting Polars rows to JS-style objects.

The Runner now discovers LoadBinding references, refreshes dependencies and
loads Polars records through an explicit registry. Real AST cycles and recovery
are tested; see `compute/FLOWQUERY-LOAD-PARITY.md`.

This is not full LET/LOAD language support. Parser operations, bare scalar
binding expressions, JSON-value loading and provenance backlinks are pending.
The registry/definition AST and cached values are not persisted by this slice.

Upstream MIT notice: `../node/FLOWQUERY-LICENSE`.
