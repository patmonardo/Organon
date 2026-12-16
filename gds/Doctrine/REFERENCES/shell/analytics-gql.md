# analytics.gql · Who received a referral?

Astra receives referrals from Chen, Dara and Eli. The question is how many
links point to each contact. Replacing the results with a set of node IDs
would erase the distinction between one referral and three.

What counts as one observation depends on the question. Each referral
is a Link, so we keep all three. In [Exemplar 034](../../EXEMPLARS/dataset/034-baseframe-gql.md)
we count occurrences of a word. Two Links give us two analyses of “runs”
but lead back to the same Token.

The Form operator `shell.analytics.gql` selects read-only analysis through
BaseFrame. The [pipeline distinction](../../WORKBENCH.md#which-gql) matters
even when a synthetic GML pipeline uses similar graph patterns.

## Synopsis

```bash
bash gds/Doctrine/workbench.sh man analytics.gql
bash gds/Doctrine/workbench.sh run gql
```

The [Analytics GQL](http://127.0.0.1:3000/analytics/gql) and the
[Rust example](../../../examples/shell_oculus_gql.rs) use the same
[Doctrine query](../../DATASET/shell.json). The Agent submits the following
Form in a session with a graph named `contact-referrals`. Use `preview`
first and `evaluate` to run it. REST uses `POST /v0.3/form_eval/preview`
or `POST /v0.3/form_eval/evaluate` and takes the facade and op from the path.

```json
{
  "facade": "form_eval",
  "op": "preview",
  "user": {"username": "workbench"},
  "databaseId": "algorithm-sample",
  "graphName": "contact-referrals",
  "program": {"morph": {"patterns": ["shell.analytics.gql", "form.return"]}},
  "opInputs": {
    "analytics.gql": {"query": "MATCH (a)-[:REFERS_TO]->(b) RETURN b.id"}
  }
}
```

## Input and output

The topology view accepts a single directed link with an optional type.
Select one node ID or one field of a named link. IDs are original GraphStore
IDs represented as strings. Node labels, other properties, multiple hops
and trailing clauses are outside this view.

| Question | Query |
| --- | --- |
| Who sent each referral? | `MATCH (a)-[:REFERS_TO]->(b) RETURN a.id` |
| What kinds of links exist? | `MATCH (a)-[e]->(b) RETURN e.kind` |
| Where does each link end? | `MATCH (a)-[e]->(b) RETURN e.target` |

Count the occurrences of each returned ID independently of ordering.
The [recording](../../../fixtures/collections/shell/shell_oculus_gql.json)
contains five matches. ID 0 occurs three times. IDs 1 and 2 occur once each.
An absent link type returns zero matches. An unknown field fails preparation.

## From Form to evidence

1. AppFrame prepares the selected graph. GraphFrame parses the pattern and
   declares one analytic Shell call. Preview neither collects matches nor
   submits a TaskDaemon job.
2. During the job the Shell binds the checked query to the current graph.
   The GQL plugin projects topology into Node and Link tables.
   BaseFrame evaluates the pattern with Polars.
3. The native Dataset carries the complete `baseframe.gql.matches` table.
   The Form returns its judgment and a receipt with the column, total count,
   at most 100 values and a truncation flag. The limit bounds the response.
   Projection and collection still use memory proportional to the graph
   and matches. The Form Application does not persist a query history.

## Adding a workflow

[GraphFrame plugins](../../../src/collections/graphframe/plugins/mod.rs)
register graph-backed Analytics Components in `GRAPH_WORKFLOWS`. Each declares a
name, an output artifact and a preparation function. Keep preparation free of
graph reads. Bind to the graph at execution and define the receipt projection.
The Shell registry derives the stream mode and analytic direction. A second
producer of the same output in one plan is rejected.

Use `shell.analytics.execute` to select a workflow the host has already
bound to a Dataset. Use `shell.analytics.gql` to query the selected graph.
Both are Shell Components. Neither requires a GML Procedure.

After changing the example, refresh the evidence from the Organon root with
`cargo run --locked -p gds --example shell_oculus_gql -- --record`.
