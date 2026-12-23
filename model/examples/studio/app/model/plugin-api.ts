import { z } from 'zod';
import type { KernelPort } from '@organon/logic';
import type { AgentResult } from '@sdk/sdsl/agent-operation';
import { createAgentApi } from '@sdk/sdsl/agent.generated';
import { apiName, type PluginOperation } from '@sdk/sdsl/plugin-api';
import { pluginApiSource } from '@sdk/generator/plugin-api';
import { resolveRecordList } from '@sdk/sdsl/record-plan';
import { operations } from '../../plugin-api';
import { createStudioApi, type StudioApi } from '../api.generated';
import { parseScript } from '@sdk/sdsl/dataframe';
import { parseScript as parseBase } from '@sdk/sdsl/baseframe';
import { parseScript as parseMeta } from '@sdk/sdsl/metaframe';
import { parseScript as parseLogic } from '@sdk/sdsl/logicframe';
import { parseScript as parseGraph, type Program as GraphProgram } from '@sdk/sdsl/graphframe';
import { applicationScope } from '@sdk/execution/application-rest';
import type { StudioMonitor } from './monitor';
import { operationPort } from './operation-port';
import { algorithmResults } from '../../algorithms';
import { generateAutomation } from '../../automation';
import { execute } from './automation';
import { compute } from './algorithms';
import { prepare, analyze } from './analytics';
import { smlApi } from './sml';
import { framePort } from './frame-port';

const contracts = new Map<string, PluginOperation>();
const inventory = Object.entries(operations).flatMap(([plugin, methods]) =>
  Object.entries(methods).map(([method, contract]) => {
    const id = apiName(plugin) + '.' + method;
    contracts.set(id, contract);
    const { description, source, example } = contract;
    return { id, plugin, method, description, source, example };
  }),
);

function lookup(id: string) {
  const contract = contracts.get(id);
  if (!contract) throw new Error('Unknown Plugin operation ' + id);
  return contract;
}

function document(schema: z.ZodType) {
  // Describe the JSON accepted by the parser, including transformed schemas.
  return z.json().parse(z.toJSONSchema(schema, { io: 'input' }));
}

async function reply<T>(pending: Promise<AgentResult<T>>) {
  const result = await pending;
  return result.ok ? result : { ...result, error: z.json().parse(result.error) };
}

type Context = { host?: string | null; monitor?: StudioMonitor; kernel?: KernelPort };

// Only a trusted caller supplies an execution port. The browser inspector
// never supplies credentials, a database connection or a live dispatch port.
export function studioApi({ host = null, monitor, kernel }: Context = {}) {
  const request = { host, query: {} };
  const frame = async () => (await import('./dataframe')).load(request);
  const base = async () => (await import('./baseframe')).load(request).studies;
  const repository = async () => (await import('./suppliers')).model;
  const state = () => monitor ? JSON.parse(JSON.stringify(monitor.state())) : null;
  const inline = (graph: GraphProgram) => operationPort(graph, host, monitor, kernel);
  const sml = smlApi(inline);
  function collections() {
    const port = kernel ?? framePort(host);
    return createAgentApi(monitor?.liveKernel(port) ?? port).collections;
  }
  function form() {
    if (!kernel) throw new Error('Provide a Kernel port to invoke Form operations.');
    return createAgentApi(kernel).form;
  }
  const api: StudioApi = createStudioApi({
    catalog: {
      async read({ saved }) {
        const { load } = await import('./catalog');
        const { source, entries } = await load({ host, query: saved ? { view: 'saved' } : {} });
        return { source, entries };
      },
      catalog: input => reply(form().catalog(input)),
      savedCatalog: input => reply(form().savedCatalog(input)),
      saveCatalog: input => reply(form().saveCatalog(input)),
      preview: input => reply(form().preview(input)),
      evaluate: input => reply(form().evaluate(input)),
    },
    shell: {
      async operations({ name, namespace }) {
        const { source, components } = await (await import('./shell')).load(request);
        const operations = components.filter(c =>
          (!name || c.name === name) && (!namespace || c.namespace === namespace));
        return { source, operations };
      },
    },
    monitor: {
      state,
      control(input) {
        if (!monitor) throw new Error('Connect the Monitor before sending controls.');
        monitor.control(input.command, 'key' in input ? input.key : undefined);
        return state();
      },
    },
    generator: {
      automation: generateAutomation,
      list: () => inventory,
      describe({ operation }) {
        const { request, response } = lookup(operation);
        return { request: document(request), response: document(response) };
      },
      source: () => pluginApiSource(operations),
      validate({ operation, payload }) {
        const contract = lookup(operation);
        const parsed = contract.request.safeParse(payload);
        if (parsed.success) return { valid: true, value: contract.preserveInput ? payload : z.json().parse(parsed.data) };
        return {
          valid: false,
          issues: parsed.error.issues.map(issue => ({ path: issue.path.join('.'), message: issue.message })),
        };
      },
    },
    dataframe: {
      compile: async ({ script }) => parseScript(script),
      async collect(program) {
        return reply(collections().dataframe.collect({ ...applicationScope(), program }));
      },
      arithmetic: async () => (await frame()).arithmetic,
      selection: async () => (await frame()).selection,
      labels: async () => (await frame()).labels,
      nested: async () => (await frame()).nested,
      studies: async () => (await frame()).studies,
    },
    baseframe: {
      compile: async ({ script }) => parseBase(script),
      async collect(program) {
        return reply(collections().baseframe.collect({ ...applicationScope(), program }));
      },
      walks: async () => (await base()).walks,
      surprisal: async () => (await base()).surprisal,
    },
    metaframe: {
      compile: async ({ script }) => parseMeta(script),
      async collect(program) {
        return reply(collections().metaframe.collect({ ...applicationScope(), program }));
      },
      async rows() {
        const { walks, estimates } = (await import('./metaframe')).load(request);
        return { walks, estimates };
      },
    },
    logicframe: {
      compile: async ({ script }) => parseLogic(script),
      async collect(program) {
        return reply(collections().logicframe.collect({ ...applicationScope(), program }));
      },
    },
    graphframe: {
      compile: async ({ script }) => parseGraph(script),
      async collect(program) {
        return reply(collections().graphframe.collect({ ...applicationScope(), program }));
      },
    },
    algorithms: {
      pageRank: input => reply(compute(inline(input.graph), algorithmResults.pageRank, input)),
      degreeCentrality: input => reply(compute(inline(input.graph), algorithmResults.degreeCentrality, input)),
      wcc: input => reply(compute(inline(input.graph), algorithmResults.wcc, input)),
    },
    analytics: {
      preview: input => reply(prepare(inline(input.graph), input)),
      query: input => reply(analyze(inline(input.graph), input)),
    },
    automation: { run: plan => execute(api, plan) },
    suppliers: {
      async list({ search, page }) {
        const model = await repository();
        return model.list(resolveRecordList(model.specification, search, String(page ?? 1)));
      },
      find: async ({ id }) => (await repository()).find(id),
      create: async values => (await repository()).save(null, values),
      edit: async ({ id, values }) => (await repository()).save(id, values),
      remove: async ({ id }) => (await repository()).remove(id),
    },
    'supplier-dashboard': {
      overview: async input => (await import('./supplier-dashboard')).load(input, sml),
    },
  });
  // The handwritten server API can evolve independently of the generated Plugin inventory.
  return { ...api, analytics: { ...api.analytics, sml } };
}
