# Query generation and execution

The [data SDSL](../src/data/sdsl.ts) describes a source, measures and a view.
[SqlEngine.toSelect](../src/execution/sql-engine.ts) generates SQL text and
a list of values. Its supported operations include grouping, aggregates,
equality filters and a limit.

```ts
import { defineModel, SqlEngine, sum } from '@organon/model';

const invoices = defineModel({
  name: 'Invoices',
  source: 'invoices',
  measures: { total: sum('amount') },
});
const view = invoices.view({
  group_by: ['customer_id'],
  aggregate: ['total'],
  filter: { status: 'PAID' },
});
const { text, params } = new SqlEngine().toSelect(view);
```

This [example query](../test/entrypoint.test.ts) uses illustrative table and
column names. The generator binds filter values as parameters. Keep source
names, columns and SQL expressions in trusted application declarations.
Generating the query performs no database I/O.

A controller that needs a [SemanticHydrator](semantic-hydrator.md) supplies
a `SemanticDataService`. The service executes a view and returns rows with
a plan. The hydrator maps those rows to fields, collections and metrics.

## Dashboard persistence

The dashboard calls [Prisma](../examples/dashboard/app/data/client.ts)
directly from its [models](../examples/dashboard/app/model/) and persists
records in PostgreSQL. The [Neo4j repositories](../../logic/src/repository/)
belong to Logic and are separate from dashboard storage.
