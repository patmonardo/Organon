# BaseFrame Component architecture review

**Decision for this pass.** Keep two execution modes and share the rules
that decide whether a graph record matches. Keep scheduling, transaction
history and explanation in BaseFrame. A Node or Link should be usable
without constructing a Runner.

This is a Kernel review of conceptual validity and empirical adequacy.
The test for agreement is the identity of each witness, including repeated
occurrences, alongside the projected values. A matching row count alone
can hide a wrong traversal.

## One question in both execution modes

Which two analyses connect the same occurrence of “runs” to the lemma “run”?

| Token | Link | Lemma |
| --- | --- | --- |
| t1 · runs | a · HAS_LEMMA | run |
| t1 · runs | b · HAS_LEMMA | run |
| t2 · ran | c · HAS_LEMMA | run |

Start at t1, follow one Link to the Lemma, and come back along a different
Link to **the same Token**. The two answers are (a, b) and (b, a). Returning
along a twice would reuse a Link. Returning along c would end at t2.

Read [the comparison test](../path/tests.rs) by searching for
`token_lemma_walk_agrees_with_statement_witnesses_and_replay`. It constructs
one graph, runs both forms and checks the identities behind the result.

| Question | Live Pattern | Statement |
| --- | --- | --- |
| Which Tokens qualify? | [Node](../node/component.rs) advances a cursor and checks one candidate. | [NodeObject](../node/object.rs) lowers constraints into Polars filters. |
| Which Links can follow? | [Link](../link/component.rs) binds endpoints and claims an identity. [Pattern](../path/pattern.rs) releases it on backtracking. | [lower_pattern](gql_match.rs) joins endpoint columns, checks repeated Node aliases and filters repeated Link IDs. |
| What does Path execute? | [next_match](../path/component.rs) resumes the search and exposes a current binding. | [from_link and collect](../path/component.rs) replay the deferred plan as a result Node. |
| How can we inspect the answer? | Read the current MatchRow before advancing. | [Runner](compute/runner.rs) returns a table and optionally records the witnesses for each row. |

**Important distinction for callers.** `Path::from_graph` starts with a plan
that scans Nodes. Adding a Pattern configures traversal. Calling `collect`
on that Path still runs the Node scan. For a replayable MATCH result, use
the Path returned by the executed Statement's BaseFrame. Replaying it does
not repeat the write program or rebuild the Runner's provenance.

## What belongs where

### 8 · Node owns record interpretation

FlowQuery [Node](../../../../../ref/flowquery/src/graph/node.ts) combines
candidate iteration with residual checks. Its [labelsOf](../../../../../ref/flowquery/src/graph/graph_records.ts)
prefers a label list and falls back to a scalar. Oculus also accepts flat
`labels` and `label` columns. The same record must have the same labels
whether it is scanned, looked up, filtered by Polars or found by MERGE.

**Observed mismatch.** In a mixed table, t1 had null `_labels` and
`_label = "Token"`. Before this review the cursor selected t1 and t2,
while the Polars filter returned only t2. [NodeObject::require_labels](../node/object.rs)
now selects the first available value per row in the order `_labels`,
`_label`, `labels`, `label`. An empty list explicitly means no labels.
[MERGE and label edits](write_set/apply.rs) use the same precedence.
The regression test also checks that a MERGE finds t1 and that removing
the final label does not expose stale metadata.

A graph Node needs an identity. A Node holding a RETURN table can have just
a computed column. Keep the ID requirement at the [graph boundary](kg.rs).
For a Token that also has the Verb label, the live cursor can require
either label or both. The Polars provider applies required labels before
collection and paging. A single candidate carrying both labels passes the
cursor once. Catalog unions still preserve separate source occurrences.
The Statement NodePattern still has one optional label.

The Node test `property_and_identity_constraints_use_fq_primitive_equality`
compares a scan, an indexed lookup and a deferred filter. An ID selects
candidates. Each must still satisfy the property constraint. Two present
nulls match even across different Polars types. An absent column fails.
Flat tables still reserve `id` for graph identity. FlowQuery can additionally
store [a user property named id](../../../../../ref/flowquery/tests/graph/default_graph.test.ts).

### 9 · Link owns endpoint and identity rules

[FlowQuery Relationship](../../../../../ref/flowquery/src/graph/relationship.ts)
and the live Link use namespace, type and ID when claiming a relationship.
[Fixed-hop MATCH](gql_match.rs) compares those fields within a chain.
Endpoint namespaces follow the stored direction, including on a reverse walk.
A repeated Node variable must return to the same graph and ID.

In [the scoped return walk](../path/tests.rs), three analyses of a Token
share ID `1`. One differs by type and another by graph. They yield six
ordered pairs of distinct Links. A fourth analysis starts at a different
graph's Token and cannot complete that walk.

This comparison uses one GraphSources pair carrying graph metadata.
Local KnowledgeGraph still requires unique Link IDs. The virtual Statement
union also rejects ambiguous IDs because inner evidence is indexed by ID.
The local writer index and these checks are unchanged.

[LinkRecord::kind and LinkObject::kind_expr](../link/object.rs) give
`_type` precedence and fall back to `kind` per row. The mixed
[three-Link example](virtual_tests.rs) checks that Link selection,
provider scan, endpoint expansion and Statement MATCH agree. Only `ab2`
inherits KNOWS. Explicit types on the other two Links leave their stored
`kind` properties available for projection.

### 10 · Path owns traversal state and plan replay

[FlowQuery Pattern](../../../../../ref/flowquery/src/graph/pattern.ts)
suspends a traversal. [Path](../path/component.rs) can also replay a
Polars plan. Calling `collect` while the cursor holds a match leaves that
binding and its remaining alternatives intact.

The [OPTIONAL test](../path/tests.rs) follows a Token with two candidate
occurrences each for run and walk. Each run occurrence has two evidence
Links. The apparent evidence for walk belongs to other endpoint graphs.
The live cursor and Statement should therefore produce four hits and two
misses in order. Each miss keeps the candidate and clears the evidence Link.
The Statement puts endpoint namespaces into the left join keys so a wrong
graph cannot suppress a miss.

This closes the fixed-hop review. Statement OPTIONAL covers one Link
between bound Nodes. Complete optional chains and bounded variable ranges
remain live Path operations. A [PathObject](../path/object.rs) records a
concrete walk.

## What could break Step 7?

1. **Column names.** [MATCH](gql_match.rs) generates physical prefixes such as
   `n0` and `l0`. [Capture](compute/provenance.rs) reconstructs the bindings
   from that layout. If the planner changes the layout, have it pass the
   binding map to Capture. Check alias IDs and Link endpoints against the
   projected rows.
2. **Identity.** [Write application](write_set/apply.rs) indexes local changes
   by kind and ID. Provider rows with the same spelling must stay separate.
   Preserve the existing provider collision test in [program_tests](compute/program_tests.rs).
3. **Time.** A saved LET can see an older property value than a later MATCH.
   Preserve the graph snapshot and its writer evidence together. Keep the
   [historical LET tests](compute/program_tests.rs) when changing plan ownership.

The [write trace](FLOWQUERY-WRITE-PARITY.md#walking-a-cell-back-to-its-inputs)
answers which captured property inputs and writers contributed to a cell.
It is optional. Neither the Component cursors nor ordinary plan replay
require a recursive explanation. No MetaFrame or LogicFrame contract is
needed for these comparisons.

## Reproduce the comparison

From the repository root, run the focused Rust tests with these commands.

```sh
cargo test -p gds --lib token_lemma_walk_agrees_with_statement_witnesses_and_replay
cargo test -p gds --lib missing_label_metadata_falls_back_per_node_in_both_execution_modes
cargo test -p gds --lib scoped_link_ids_agree_on_a_return_walk_to_the_same_token
cargo test -p gds --lib optional_link_preserves_each_input_and_replay_leaves_the_cursor_alone
```

The reference checks are [MATCH](../../../../../ref/flowquery/tests/graph/match.test.ts)
and [relationship uniqueness](../../../../../ref/flowquery/tests/graph/uniqueness.test.ts).
These exercise upstream behavior separately. The shared Token fixture
compares the two Rust execution modes.
