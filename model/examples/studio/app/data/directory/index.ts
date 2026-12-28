// Organon Directory. Registrations and observations have different lifetimes.
import { pluginMethodId } from '@sdk/sdsl/plugin-api';
import { application } from '../../components';
import { compare, type Observation } from './coverage';
import { operations } from '../../../plugin-api';
import { algorithmResults } from '../../../algorithms';
import workflows from '../../../../../../gds/Doctrine/DATASET/shell.json';

// A local Component belongs to its Plugin and never joins the installation list.
export const registry = application.components.map(plugin => ({
  ...plugin,
  components: 'components' in plugin ? plugin.components : [],
  methods: Object.entries(operations[plugin.id]).map(([method, contract]) => ({
    id: pluginMethodId(plugin.id, method),
    name: method,
    source: contract.source,
    description: contract.description,
  })),
}));

// For the first study, the Algorithms result schemas supply the operation and mode.
// Never infer a Kernel call from a method's spelling or from a Monitor observation.
const methods = Object.entries(algorithmResults).map(([method, result]) => ({
  kind: 'Method' as const, name: pluginMethodId('algorithms', method),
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

export type Requirement = typeof requirements[number];
export type Registry = typeof registry;

export function catalogCoverage(catalog: Observation, without?: string) {
  return { registry, ...compare(requirements, catalog, without) };
}

export type Directory = ReturnType<typeof catalogCoverage>;
