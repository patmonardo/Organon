import { z } from 'zod';
import { GdsFormOperations } from '@organon/logic/dist/schema/program.js';
import { agentResult, inspectorRead, operation, registerPlugins, wireOperation } from '../../src/sdsl/plugin-api';
import { FeatureProposal } from '../../src/sdsl/analytics-sml';
import { formCatalogSchema, savedCatalogSchema, saveCatalogSchema } from '../../src/sdsl/form-catalog';
import { FormPreviewSchema } from '../../src/sdsl/form-preview';
import { RecordedFormSchema } from '../../src/sdsl/form-reflection';
import { recordValues, RecordSpecSchema } from '../../src/sdsl/record-model';
import { ChartShapeSchema } from '../../src/schema/graphic';
import { metaframeOperations } from './metaframe';
import { logicframeOperations } from './logicframe';
import { algorithmsOperations } from './algorithms';
import { automationGenerator, automationOperations } from './automation';
import { analyticsOperations } from './analytics';
import { graphframeOperations } from './graphframe';
import { baseframeOperations } from './baseframe';
import { dataframeOperations } from './dataframe';
import { suppliers } from './suppliers';

const empty = z.strictObject({});
const name = z.string().min(1);
const count = z.int().nonnegative();
const scope = { user: { username: 'example' }, databaseId: 'demo', facade: 'form_eval' } as const;
const program = { morph: { patterns: ['algo.pagerank'] } };
const catalogSource = z.enum(['live', 'offline', 'unavailable', 'saved', 'empty', 'unreadable']);
const catalog = z.object({
  source: catalogSource,
  entries: z.union([formCatalogSchema.shape.entries, z.tuple([])]),
});
const shellEntry = z.object({
  name, kind: z.enum(['algorithm', 'pipeline']), operator: name, namespace: name,
  modes: z.array(name), purpose: z.string().optional(), defaults: z.record(z.string(), z.json()).nullable(),
});
const wire = z.object({
  formMode: z.literal('Absolute Form'), paused: z.boolean(), live: z.boolean(),
  calls: z.array(z.object({
    key: name, model: name, mode: name, port: name, status: name,
    submittedAt: count, startedAt: count.optional(), finishedAt: count.optional(),
    origin: z.object({ port: name, mode: name, traceId: name.optional(), runId: name }).optional(),
  })),
});
const values = recordValues<'name' | 'email' | 'address'>(RecordSpecSchema.parse(suppliers.record));
// Seeded Suppliers have stable names. Prisma assigns UUIDs to new records.
const id = z.union([z.uuid(), z.enum(suppliers.store.initial.map(supplier => supplier.id))]);
const grouping = z.enum(['city', 'state']);
const locationChart = ChartShapeSchema.extend({
  series: z.array(ChartShapeSchema.shape.series.element.extend({ value: count, pairs: count })).min(1),
});
const pairs = z.object({
  same: count, total: count, probability: z.number().min(0).max(1).nullable(),
});
const comparison = z.object({
  state: pairs, city: pairs,
  check: z.discriminatedUnion('ok', [
    z.object({
      ok: z.literal(true), model: name, order: z.array(name), jobId: name,
      proposal: FeatureProposal, partners: z.array(count), stateGroups: count,
    }),
    z.object({ ok: z.literal(false), reason: name }),
  ]),
});
const row = values.extend({ id });
const saved = z.discriminatedUnion('ok', [
  z.object({ ok: z.literal(true), id }),
  z.object({ ok: z.literal(false), errors: z.record(z.string(), z.array(z.string())) }),
]);
const draft = { name: 'Sample', email: 'sample@example.org', address: '' };
const key = '00000000-0000-4000-8000-000000000001';
const operationId = z.strictObject({ operation: name });
const info = z.object({
  id: name, plugin: name, method: name, source: name, description: name, example: z.json(),
});
const sample = { operation: 'shell.operations' };

// Registry keys are installed Plugin ids. The schemas are executable on the
// server. Studio displays the TSJSON shapes and validates with the originals.
export const operations = registerPlugins({
  monitor: {
    state: inspectorRead('Session', 'Inspect the connected Monitor. A disconnected session returns null.',
      empty, wire.nullable(), {}),
    control: operation('Session', 'Control admission of Kernel calls in the connected session.',
      z.discriminatedUnion('command', [
        z.strictObject({ command: z.enum(['pause', 'resume', 'step', 'clear']) }),
        z.strictObject({ command: z.literal('cancel'), key: name }),
      ]), wire, { command: 'pause' }),
  },
  generator: {
    automation: automationGenerator,
    list: inspectorRead('Registry', 'List the operations registered by installed Plugins.',
      empty, z.array(info), {}),
    describe: inspectorRead('Registry', 'Inspect request and response schemas for an operation.',
      operationId, z.object({ request: z.json(), response: z.json() }), sample),
    source: inspectorRead('Registry', 'Generate the TypeScript API from the current Zod registrations.',
      empty, z.string(), {}),
    validate: operation('Registry', 'Validate a TSJSON request without invoking its Model.',
      operationId.extend({ payload: z.json() }), z.discriminatedUnion('valid', [
        z.object({ valid: z.literal(true), value: z.json() }),
        z.object({ valid: z.literal(false), issues: z.array(z.object({ path: z.string(), message: name })) }),
      ]), { ...sample, payload: { name: 'pagerank' } }),
  },
  catalog: {
    read: inspectorRead('Studio', 'Read the current or saved Catalog with its actual source.',
      z.strictObject({ saved: z.boolean().optional() }), catalog, { saved: false }),
    catalog: wireOperation('Kernel', 'Request the Form operators and resources available in a scope.',
      GdsFormOperations.catalog, agentResult(formCatalogSchema), { ...scope, op: 'catalog' }),
    savedCatalog: wireOperation('Kernel', 'Read a saved Catalog from the selected Kernel port.',
      GdsFormOperations.savedCatalog, agentResult(savedCatalogSchema.shape.record), { ...scope, op: 'savedCatalog' }),
    saveCatalog: wireOperation('Kernel', 'Persist the current Catalog in the selected scope.',
      GdsFormOperations.saveCatalog, agentResult(saveCatalogSchema.shape.record), { ...scope, op: 'saveCatalog' }),
    preview: wireOperation('Kernel', 'Prepare a Form program and inspect the compilation before evaluation.',
      GdsFormOperations.preview, agentResult(FormPreviewSchema), { ...scope, op: 'preview', program }),
    evaluate: wireOperation('Kernel', 'Evaluate a Form program on a graph and return its Agent projection.',
      GdsFormOperations.evaluate, agentResult(RecordedFormSchema), { ...scope, op: 'evaluate', graphName: 'demo', program }),
  },
  shell: {
    operations: inspectorRead('Catalog', 'Find registered Shell operations by name or namespace.',
      z.strictObject({ name: name.optional(), namespace: name.optional() }),
      z.object({ source: catalogSource, operations: z.array(shellEntry) }), { name: 'pagerank' }),
  },
  dataframe: dataframeOperations,
  baseframe: baseframeOperations,
  metaframe: metaframeOperations,
  logicframe: logicframeOperations,
  graphframe: graphframeOperations,
  algorithms: algorithmsOperations,
  analytics: analyticsOperations,
  automation: automationOperations,
  suppliers: {
    list: operation('Repository', 'List or search Supplier Records using the declared Record Plans.',
      z.strictObject({ search: z.string().optional(), page: z.int().positive().optional() }),
      z.object({ rows: z.array(row), count, totalPages: count }), { page: 1 }),
    find: operation('Repository', 'Find a Supplier Record by identity.',
      z.strictObject({ id }), row.nullable(), { id: key }),
    create: operation('Repository', 'Create a Supplier Record from its editable Features.', values, saved, draft),
    edit: operation('Repository', 'Replace the editable Features of a Supplier Record.',
      z.strictObject({ id, values }), saved, { id: key, values: draft }),
    remove: operation('Repository', 'Delete a Supplier Record by identity.',
      z.strictObject({ id }), z.boolean(), { id: key }),
  },
  'supplier-dashboard': {
    overview: operation('Repository', 'Compare Supplier locations and optionally check the state and city pair counts with SML.',
      z.strictObject({ by: grouping, group: name.max(500).optional(), page: z.int().positive().optional(),
        experiment: z.literal('locations').optional() }),
      z.object({
        total: count, located: count, states: count, cities: count, by: grouping,
        chart: locationChart.nullable(), pairs, withoutGroup: pairs.nullable(), comparison: comparison.optional(),
        group: name.nullable(), matches: count, page: z.int().positive(), totalPages: count,
        directory: name, rows: z.array(row.extend({ address: z.string().nullable() })),
      }), { by: 'state', group: 'OR' }),
  },
});
