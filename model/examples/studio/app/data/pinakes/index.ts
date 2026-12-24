// Pinakes · Organon Directory. Registrations and observations have different lifetimes.
import { apiName } from '@sdk/sdsl/plugin-api';
import { application } from '../../components';
import type { StudioApi } from '../../api.generated';
import { operations } from '../../../plugin-api';
import { algorithmResults } from '../../../algorithms';
import workflows from '../../../../../../gds/Doctrine/DATASET/shell.json';

type Observation = Awaited<ReturnType<StudioApi['catalog']['read']>>;

// Keep the installed Plugin id distinct from the TypeScript property (supplier-dashboard → supplierDashboard).
export const registry = application.components.map(plugin => ({
  ...plugin,
  methods: Object.entries(operations[plugin.id]).map(([method, contract]) => ({
    id: apiName(plugin.id) + '.' + method,
    source: contract.source,
    description: contract.description,
  })),
}));

// For the first study, the Algorithms result schemas supply the operation and mode.
// Never infer a Kernel call from a method's spelling or from a Monitor observation.
const methods = Object.entries(algorithmResults).map(([method, result]) => ({
  kind: 'Method' as const, name: 'algorithms.' + method,
  calls: [{ name: result.shape.algorithm.value, mode: result.shape.mode.value }],
}));
const consumers = [
  ...workflows.map(({ id, calls }) => ({ kind: 'Workflow' as const, name: id, calls })),
  ...methods,
];

export const requirements = consumers.flatMap(({ kind, name, calls }) => {
  const consumer = kind === 'Method' ? name : 'workflow:' + name;
  return calls.map((call, index) => ({
    id: consumer + ':' + (index + 1), consumer, kind, name, capability: call.name + '@' + call.mode,
  }));
});

export function pinakes(catalog: Observation, without?: string) {
  if (catalog.source === 'empty' || catalog.source === 'unreadable') {
    throw new Error('No Catalog observation to compare (' + catalog.source + ').');
  }
  const listed = new Set(catalog.entries.flatMap(entry => entry.type === 'operation'
    ? entry.modes.map(mode => entry.name + '@' + mode) : []));
  if (without !== undefined && (!listed.has(without) || !requirements.some(r => r.capability === without))) {
    throw new Error('Choose a listed requirement to omit, for example pagerank@mutate.');
  }
  const calls = requirements.map(r => ({
    ...r, listed: listed.has(r.capability) && r.capability !== without,
  }));
  return { registry, catalog, without, calls, missing: calls.filter(call => !call.listed) };
}

export type Directory = ReturnType<typeof pinakes>;
