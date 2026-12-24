import { GdsCollectionsOperations } from '@organon/logic';
import { GdsFormOperations } from '@organon/logic/dist/schema/program.js';
import { algorithmResults } from '../../algorithms';

// A contract can be read in both directions. Related methods never establish
// the caller of a particular exchange, especially during replay.
export const collectionContracts = Object.entries(GdsCollectionsOperations).map(([id, { call }]) => ({
  model: 'gds.collections.' + call.shape.op.value, topic: id, methods: [id + '.collect'],
}));

export const runtimeContracts = [
  ...collectionContracts,
  ...Object.entries(algorithmResults).map(([method, result]) => ({
    model: 'gds.algorithms.' + result.shape.algorithm.value, topic: 'algorithms', methods: ['algorithms.' + method],
  })),
  ...Object.entries(GdsFormOperations).map(([method, call]) => {
    const methods = ['catalog.' + method];
    if (method === 'preview') methods.push('analytics.preview');
    if (method === 'preview' || method === 'evaluate') methods.push('analytics.query');
    return { model: 'gds.form_eval.' + call.shape.op.value, topic: 'form', methods };
  }),
];

export function runtimeContract(model: unknown) {
  return runtimeContracts.find(contract => contract.model === model);
}
