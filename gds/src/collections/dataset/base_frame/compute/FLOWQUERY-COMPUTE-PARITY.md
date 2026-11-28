# Initial compute boundary

Layer: Kernel. Target: conceptual validity and empirical adequacy. The explicit
source/implementation boundary preserves reflexive consistency and dialectical
mediation.

FlowQuery's compute folder contains runner.ts, flowquery.ts and provenance.ts.
Many executable classes live under parsing/operations, so porting graph classes
and their caches does not constitute porting the whole compute system.

The first native compute::Runner now owns one Statement, its argument map, a
cancellation token, the lowered Polars plan and optional successful BaseFrame
(with its result DataFrame exposed through `results()`).
Statement.run delegates to this Runner. VirtualStatement and refreshable LET
bindings therefore use the same execution path: AST -> Link -> Path -> Node.
The code previously inside Statement.run has moved here, rather than adding a
second execution pipeline.

The supported FQ constructor path is programmatic AST input (Runner(null, ast,
args) in TS). Rust requires a Statement value; GraphFrame remains responsible
for external text. run clears earlier results, binds arguments in the supported
AST, lowers, collects and checks cancellation before/after execution. set_args
invalidates previous output. A failed/cancelled run leaves no successful result.
The plan can be inspected after lowering, including when collection fails.
Cancellation is cooperative and does not interrupt an in-progress Polars collect.

This is not full runner.ts parity. It does not implement the Operation
initialize/run/finish linked chain, multi-statement programs, WITH/UNWIND,
full LOAD and expression references, metadata crawling, source-context
inheritance, write commit/rollback, row sinks or provenance. flowquery.ts and
provenance.ts are unported. The current internal AST/lowerer restrictions are
listed in ../FLOWQUERY-VIRTUAL-PARITY.md.

The record-valued LoadBinding AST and pre-run binding refresh/discovery now
work through an explicit registry; see FLOWQUERY-LOAD-PARITY.md. This remains
a supported statement slice, not the full operation pipeline.

Upstream MIT notice: ../../node/FLOWQUERY-LICENSE.


## BaseFrame handoff to MetaFrame and LogicFrame

Runner now retains the successful BaseFrame, with `base()` / `into_base()`;
`results()` / `into_results()` remain the record-only convenience API. The Node
holds the result, Link holds the query computation, and Path holds its lowered
plan. Argument changes and unsuccessful reruns clear the successful BaseFrame.

`Plan::from_base(base)` continues from the BaseFrame's output Path. MetaFrame
still controls Feature admission and Plan lowering, and LogicFrame::open still
checks that the source appearance matches its Corpus. Subsequent Features and
Plan operations remain above the graph query in the combined Polars plan,
rather than starting from a scan of the collected result. Preview limits the
query output before Feature execution, matching existing Dataset semantics.

This handoff is an executed query snapshot. Replaying the Path does not refresh
LET bindings or re-enter providers; rerun Runner to obtain a fresh query BaseFrame.
The source graph-query AST is not newly persisted as an authored MetaFrame Plan;
existing BaseFrame Path persistence carries the lowered Polars computation.
No GQL Logic registration or full FQ Operation-chain support is implied.

Run the parser-free integration example:

```sh
cargo run -p gds --example dataset_baseframe_query
```

The example follows `REFERENCES` links between Corpus documents, binds the
matched documents back to their source evidence, then uses Features to filter
the notes. It opens a LogicFrame and replays the combined Path.
`compute/frame_tests.rs` checks the full handoff, replay, source identity
refusal, and Preview behavior.


## Small authoring helpers

`dsl::functions::graph::{node, outgoing, incoming, matching}` construct the
existing NodePattern, LinkPattern and AstNode values. `with_label`, `with_type`
and existing property constraints refine them. `gql_return!` only expands into
`Property::new(...).alias(...)` and `AstNode::returning(...)`:

```rust,ignore
let query = matching(node("a"), [outgoing("r", node("b"))]);
let query = gql_return!(query; b.fileid as fileid, b.text as text);
let base = Statement::new(query, sources).run_base(None, None)?;
```

Use the typed methods directly for dynamic property names and aliases.
`Statement::run_base` delegates to the same Runner as `Statement::run`; both
preserve argument and cancellation handling. The explicit binding-registry
path remains `Runner::run_with_bindings` followed by `into_base`.

Computed RETURN and Boolean WHERE now use graph-qualified native Polars row
expressions through this same Runner. See `../FLOWQUERY-EXPRESSION-PARITY.md`.
