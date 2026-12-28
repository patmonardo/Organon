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
[Rust example](../../../examples.old/shell_oculus_gql.rs) use the same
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
The [recording](../../../fixtures.old/collections/shell/shell_oculus_gql.json)
contains five matches. ID 0 occurs three times. IDs 1 and 2 occur once each.
An absent link type returns zero matches. An unknown field fails preparation.

## Query the stage graph

The [Designer](http://127.0.0.1:3000/doctrine?view=designer) schedules
`shell.analytics.sml`, `shell.analytics.gql`, then `form.return`. Supply
the [Model proposal](../../DATASET/model.json) under `analytics.sml.model`
and use these settings for `analytics.gql` in the same Form.

```json
{
  "source": "metaframe.sml.stage",
  "query": "MATCH (a:Feature)-[:DEPENDS_ON]->(b:Feature) WHERE a.status <> 'admitted' RETURN a.name, a.status, b.name, b.status"
}
```

The stage accepts a single node or up to three outgoing links, one
optional string comparison with `=` or `<>`, and one to eight distinct
properties. Use a fresh variable per binding. Double a single quote inside
a string. Preview checks names and returns the vocabulary. The Kernel
limits the text to 4096 bytes. The receipt preserves nulls and the first
100 rows across all projected columns, with the total row count and a
truncation flag. A refused Feature can still appear in the graph.

The live stage exposes one `DEPENDS_ON` link per column read from
another Feature. Use the link itself to find a mismatch.

```gql
MATCH (reader:Feature)-[r:DEPENDS_ON]->(provider:Feature)
WHERE r.typing = 'ill-typed'
RETURN reader.name, r.column, r.requires, r.provides, provider.name, reader.status
```

The reader requires a sort and the provider promises one. A missing
declaration appears as null. The Kernel reports `untyped` when it cannot
compare the two declarations. A well-typed link says the promise meets
the requirement. The Plan can still refuse either endpoint.

## From Form to evidence

1. FormServer prepares the Form. Within [AppFrame](../../../doc/FORM-SERVER-CONTROL-FLOW.md),
   GraphFrame parses the pattern and declares one analytic Shell call.
   AppFrame passes the resulting Execution Intent to TaskFrame. Preview
   neither collects matches nor submits a TaskDaemon job.
2. During the job the Shell binds the checked query to the current graph.
   The GQL plugin projects topology into Node and Link tables.
   BaseFrame evaluates the pattern with Polars.
3. The native Dataset carries the complete `baseframe.gql.matches` BaseFrame
   and its table. In the [live measurement study](http://127.0.0.1:3000/analytics/gql?model=measure),
   `analytics.sml` uses that BaseFrame in the same job. A Rust host can
   also pass the result to a prepared Plan by name.
   See [Shell Analytics over native Objects](../../../doc/OCULUS-CONTROL-FLOW.md#shell-analytics-over-native-objects).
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
