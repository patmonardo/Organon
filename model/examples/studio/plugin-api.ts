import { z } from 'zod';
import { GdsFormOperations } from '@organon/logic/dist/schema/program.js';
import { agentResult, inspectorRead, operation, registerPlugins, wireOperation } from '../../src/sdsl/plugin-api';
import { formCatalogSchema, savedCatalogSchema, saveCatalogSchema } from '../../src/sdsl/form-catalog';
import { FormPreviewSchema } from '../../src/sdsl/form-preview';
import { RecordedFormSchema } from '../../src/sdsl/form-reflection';
import { metaframeOperations } from './metaframe';
import { logicframeOperations } from './logicframe';
import { algorithmsOperations } from './algorithms';
import { automationOperations } from './automation';
import { analyticsOperations } from './analytics';
import { graphframeOperations } from './graphframe';
import { baseframeOperations } from './baseframe';
import { dataframeOperations } from './dataframe';
import { logicOperations } from './logic';
import { modelOperations } from './model';
import { agentOperations } from './agent';

const empty = z.strictObject({});
const name = z.string().min(1);
const count = z.int().nonnegative();
const scope = { user: { username: 'example' }, databaseId: 'demo', facade: 'form_eval' } as const;
const program = { morph: { patterns: ['algo.pagerank'] } };
const catalogSource = z.enum(['live', 'cli', 'offline', 'unavailable', 'saved', 'empty', 'unreadable']);
const catalog = z.object({
  source: catalogSource,
  entries: z.union([formCatalogSchema.shape.entries, z.tuple([])]),
});
const shellEntry = z.object({
  name, kind: z.enum(['algorithm', 'pipeline']), operator: name, namespace: name,
  modes: z.array(name), purpose: z.string().optional(), defaults: z.record(z.string(), z.json()).nullable(),
});
const wire = z.object({
  formMode: z.literal('Absolute Form'), watch: z.string(), paused: z.boolean(), live: z.boolean(),
  calls: z.array(z.object({
    key: name, model: name, mode: name, port: name, status: name, activityId: z.uuid().optional(),
    submittedAt: count, startedAt: count.optional(), finishedAt: count.optional(),
    origin: z.object({ port: name, mode: name, traceId: name.optional(), runId: name }).optional(),
  })),
});

export const operations = registerPlugins({
  monitor: {
    state: inspectorRead('Session', 'Inspect the connected Monitor. A disconnected session returns null.',
      empty, wire.nullable(), {}),
    control: operation('Session', 'Control admission of Kernel calls in the connected session.',
      z.discriminatedUnion('command', [
        z.strictObject({ command: z.enum(['pause', 'resume', 'step', 'clear']) }),
        z.strictObject({ command: z.literal('watch'), key: z.string() }),
        z.strictObject({ command: z.literal('cancel'), key: name }),
      ]), wire, { command: 'pause' }),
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
  logic: logicOperations,
  model: modelOperations,
  agent: agentOperations,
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
});
