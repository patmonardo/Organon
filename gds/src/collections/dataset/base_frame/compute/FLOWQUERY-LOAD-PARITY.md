# Parser-independent LOAD of LET record bindings

Layer: Kernel. Target: conceptual validity and empirical adequacy. The source
map, real dependency/cycle cases and explicit restrictions preserve reflexive
consistency and dialectical mediation.

FQ sources: compute/runner.ts (collectBindingNames and pre-run materialize),
parsing/expressions/binding_reference.ts, parsing/operations/load.ts and
graph/bindings.ts. Rust extends the existing gql_ir::AstNode with LoadBinding;
no text parser or alternate operation pipeline is introduced.

## Running path

Construct LoadBinding { name, variable } beneath Return/Project, then use
Runner.run_with_bindings or Statement.run_with_bindings with a caller-owned
Bindings. Runner discovers the referenced names, materializes stale entries,
snapshots their record frames and lowers the existing AST through Link/Path.
A normal run has an empty registry, so unresolved names fail explicitly.

The loaded frame is a DataFrameScan in the Polars plan. Return projects its
columns through the named row variable; ArgumentEquals can filter a property
using the current argument map. Every rerun resolves current binding values,
so replacing a plain binding does not leave an earlier plan/result in use.
Loaded records are a distinct lowerer BindingKind from Nodes and Links. Having
an id column alone does not make an arbitrary loaded row a graph Node; optional
endpoints and the existing entity-identity IsNull operation refuse record rows.

Refreshable binding statements execute through the same Runner and the same
explicit registry. Dependencies can therefore be loaded recursively. The
ported refresh-in-progress guard now detects real AST cycles, removes its
markers on failure and allows execution after a dependency is corrected.
Cancellation is checked before refreshing/reading and shared through nested
refresh execution. A failed/cancelled run exposes no successful result.

## Source correspondence and limits

This implements the record-valued binding slice of FQ LOAD JSON FROM name AS
row, not the full Load class. Native BindingValue::Records remains in Polars;
BindingValue::Json is refused explicitly rather than converted or silently
ignored. JSON/file/HTTP/CSV/text loaders and async functions remain pending.

The registry and statement definitions are provided through the existing Rust
APIs; there is no native LET declaration operation or textual LET syntax yet.
There is no global Bindings singleton. VirtualStatement/Physical/source wrappers
do not yet inherit this explicit registry automatically. Bare scalar binding
expressions, optional/lenient references, query-parameter inheritance and
provenance backlinks also remain pending. The full Operation linked chain is
still unported.

Verified cases: replacement on rerun, pre-run refresh, dependency refresh,
real cyclic refresh and recovery, record property filtering, graph/record
separation, missing/unsupported values and cancellation before refresh. Direct
FQ reference executions verify LOAD, reruns, refresh and cycle behavior.

Upstream MIT notice: ../../node/FLOWQUERY-LICENSE.
