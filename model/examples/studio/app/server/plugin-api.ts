import { z } from 'zod';
import type { KernelPort } from '@organon/logic';
import type { AgentResult } from '@sdk/sdsl/agent-operation';
import { createAgentApi } from '@sdk/sdsl/agent.generated';
import { resolveRecordList } from '@sdk/sdsl/record-plan';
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
import { LogicModel } from '../model/logic';
import { ModelerModel } from '../model/model';
import { AgentModel } from '../model/agent';
import { AutomationModel } from '../model/automation';
import { AlgorithmsModel } from '../model/algorithms';
import { AnalyticsModel } from '../model/analytics';
import { smlApi } from './sml';
import { framePort } from './frame-port';

async function reply<T>(pending: Promise<AgentResult<T>>) {
  const result = await pending;
  return result.ok ? result : { ...result, error: z.json().parse(result.error) };
}

type Context = { host?: string | null; monitor?: StudioMonitor; kernel?: KernelPort; activityId?: string };

// Only a trusted caller supplies an execution port.
export function studioApi({ host = null, monitor, kernel, activityId }: Context = {}) {
  const request = { host, query: {} };
  const frame = async () => (await import('../model/dataframe')).DataFrameModel.load(request);
  const base = async () => (await import('@/data/baseframe')).lesson.studies;
  const repository = async () => (await import('../model/suppliers')).model;
  const state = () => monitor ? JSON.parse(JSON.stringify(monitor.state())) : null;
  const inline = (graph: GraphProgram) => operationPort(graph, host, monitor, kernel, activityId);
  const sml = smlApi(inline);
  function agent(port: KernelPort) {
    return createAgentApi(monitor?.liveKernel(port, activityId) ?? port);
  }
  function collections() {
    return agent(kernel ?? framePort(host)).collections;
  }
  function form() {
    if (!kernel) throw new Error('Provide a Kernel port to invoke Form operations.');
    return agent(kernel).form;
  }
  const api: StudioApi = createStudioApi({
    logic: { inference: ({ entry, without }) => LogicModel.inference(host, entry, without) },
    model: { inspect: ({ plugin }) => ModelerModel.inspect(host, plugin) },
    agent: { claim: ({ id }) => AgentModel.claim(host, id) },
    catalog: {
      async read({ saved }) {
        const { CatalogModel } = await import('../model/catalog');
        const { source, entries } = await CatalogModel.load({ host, query: saved ? { view: 'saved' } : {} });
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
        const { source, components } = await (await import('../model/shell')).ShellModel.load(request);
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
        const { walks, estimates } = (await import('../model/metaframe')).MetaFrameModel.load(request);
        return { walks, estimates };
      },
    },
    logicframe: {
      wordIndex: program => reply(collections().logicframe.corpus.wordIndex({ ...applicationScope(), program })),
      tokenize: program => reply(collections().logicframe.language.tokenize({ ...applicationScope(), program })),
      parse: program => reply(collections().logicframe.language.parse({ ...applicationScope(), program })),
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
      pageRank: input => reply(AlgorithmsModel.compute(inline(input.graph), algorithmResults.pageRank, input)),
      degreeCentrality: input => reply(AlgorithmsModel.compute(inline(input.graph), algorithmResults.degreeCentrality, input)),
      wcc: input => reply(AlgorithmsModel.compute(inline(input.graph), algorithmResults.wcc, input)),
    },
    analytics: {
      preview: input => reply(AnalyticsModel.prepare(inline(input.graph), input)),
      query: input => reply(AnalyticsModel.analyze(inline(input.graph), input)),
    },
    automation: { generate: generateAutomation, run: plan => AutomationModel.execute(api, plan) },
    suppliers: {
      async list({ search, page }) {
        const model = await repository();
        return model.list(resolveRecordList(model.specification, search, String(page ?? 1)));
      },
      find: async ({ id }) => (await repository()).find(id),
      create: async values => (await repository()).save(null, values),
      edit: async ({ id, values }) => (await repository()).save(id, values),
      remove: async ({ id }) => (await repository()).remove(id),
      async overview(input) {
        const { form, repository } = await import('../model/suppliers');
        const { overview } = await import('../data/suppliers/dashboard');
        return overview(input, sml, repository(), form.route);
      },
    },
  });
  // The handwritten server API can evolve independently of the generated Plugin inventory.
  return { ...api, analytics: { ...api.analytics, sml } };
}
