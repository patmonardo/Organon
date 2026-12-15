# Semantic Hydrator Design

The [SemanticHydrator](../src/execution/semantic-hydrator.ts) asks a supplied
`SemanticDataService` to execute a view. It maps the returned rows onto a
`FormModel` and retains the service's plan in a snapshot.

## Architecture

```
DataModel  --view()-->  DataView  --execute-->  SemanticResult
                                     |                        
                                     v                         
                              SemanticHydrator --------> FormModel
                                     |                         |
                                     v                         v
                              HydratorSnapshot        Controller.render()
```

### Key Components

| Component | Responsibility |
|-----------|----------------|
| `SemanticDataService` | Thin wrapper that executes a `DataView`. Returns `SemanticResult` with rows + plan. |
| `SemanticHydrator` | Core orchestrator. Accepts a `HydratorSpec` describing view factories, field bindings, derived metrics, and list mappings. Produces a `HydratorSnapshot`. |
| `HydratorSnapshot` | Records the plan, rows, metrics, collections and assigned field IDs. |
| `FormBinding` | Declarative mapping between semantic fields (column paths) and FormModel field IDs. |
| `CollectionBinding` | Describes array outputs (e.g., invoices) with optional shaping (select columns, rename, limit). |
| `MetricBinding` | Shorthand for measures (`sum`, `avg`, etc.) that populate hidden numeric fields or KPI cards. |

## API

```ts
export interface HydratorSpec {
  id: string;
  view: (ctx: HydratorContext) => DataView;
  fields?: FormBinding[];
  collections?: CollectionBinding[];
  metrics?: MetricBinding[];
  metaFields?: Record<string, string>;
}

export class SemanticHydrator {
  constructor(private readonly service: SemanticDataService) {}

  async hydrate(
    model: FormModel,
    spec: HydratorSpec,
    ctx: HydratorContext = {}
  ): Promise<HydratorSnapshot>;
}
```

### Example Spec

```ts
const customerProfileSpec: HydratorSpec = {
  id: 'customer-profile',
  view: ({ params }) => CustomerModel.view({
    filter: { id: params?.customerId },
    aggregate: ['totalRevenue', 'averageInvoice', 'count'],
    limit: 1,
  }),
  fields: [
    { fieldId: 'id', source: 'id' },
    { fieldId: 'name', source: 'name' },
    { fieldId: 'email', source: 'email' },
  ],
  collections: [
    { id: 'invoices', source: 'invoices', fieldId: 'invoices' },
  ],
  metrics: [
    { name: 'invoiceCount', source: 'metrics.invoiceCount', fieldId: 'invoiceCount' },
    { name: 'totalRevenue', source: 'metrics.totalRevenue', fieldId: 'totalRevenue' },
  ],
};
```

## Binding Details

### FormBinding

```ts
interface FormBinding {
  fieldId: string;            // FormModel field to populate
  source: string;             // column key, dotted path, or metric name
  transform?: (value: any, row: RowLike) => unknown;
  fallback?: unknown;
}
```

### CollectionBinding

```ts
interface CollectionBinding {
  id: string;                 // snapshot key & optional form field id
  source?: string;            // column containing nested JSON/array
  select?: string[];          // columns to pick from rows
  limit?: number;
  fieldId?: string;           // optional FormModel field
}
```

### MetricBinding

```ts
interface MetricBinding {
  name: string;
  source: string;             // measure column
  fieldId?: string;           // optional hidden field
  format?: 'currency' | 'number' | ((value: number) => string);
}
```

## Snapshot Structure

```ts
interface HydratorSnapshot {
  id: string;
  plan: string;               // Plan supplied by the service
  rows: RowLike[];            // Arrow → JSON rows
  metrics: Record<string, unknown>;
  collections: Record<string, RowLike[]>;
  assignedFields: string[];   // Form field IDs touched
  timestamp: number;
  meta?: Record<string, unknown>;
}
```

## Controller integration

Construct the hydrator with the application's data service. Pass a model, a
specification and any execution options to `hydrate`. The controller can pass
the returned snapshot to a view. The [hydrator test](../test/semantic-hydrator.test.ts)
exercises the field, collection and metric bindings with a local test service.
