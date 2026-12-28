import {
  GdsCollectionsOperations, GdsComponentOperations, GdsFormOperations,
  gdsApplicationOperationId, kernelApplicationAddress, type KernelRunRequest,
} from '@organon/logic';
import { pluginMethodId } from '@sdk/sdsl/plugin-api';
import { kernelApis } from '../../schema/studio';
import { algorithmResults } from '../../../algorithms';

// A contract can be read in both directions. Related methods never establish
// the caller of a particular exchange, especially during replay.
function contract(group: keyof typeof kernelApis, op: string, topic: string, methods: string[]) {
  // Catalog and evaluation share a wire facade but have distinct responsibilities.
  const facade = group === 'catalog' ? 'form_eval' : group;
  return { model: gdsApplicationOperationId({ facade, op }), op, api: kernelApis[group], topic, methods };
}

export const frameContracts = Object.entries(GdsCollectionsOperations).map(([frame, { call }]) =>
  contract('collections', call.shape.op.value, frame, [pluginMethodId(frame, 'collect')]));

export const runtimeContracts = [
  ...frameContracts,
  ...GdsComponentOperations.flatMap(({ frame, methods }) =>
    // A Component collector is an Agent operation. Only methods exposed by
    // the Studio Plugin belong to its runtime contract.
    methods.filter(([method]) => method !== 'collect').map(([method, { call }]) =>
      contract('collections', call.shape.op.value, frame, [pluginMethodId(frame, method)]))),
  ...Object.entries(algorithmResults).map(([method, result]) =>
    contract('algorithms', result.shape.algorithm.value, 'algorithms', [pluginMethodId('algorithms', method)])),
  ...Object.entries(GdsFormOperations).map(([method, call]) => {
    const methods = [pluginMethodId('catalog', method)];
    if (method === 'preview') methods.push('analytics.preview');
    const evaluation = method === 'preview' || method === 'evaluate';
    if (evaluation) methods.push('analytics.query');
    return contract(evaluation ? 'form_eval' : 'catalog', call.shape.op.value, 'form', methods);
  }),
];

export function runtimeContract(model: unknown) {
  return runtimeContracts.find(contract => contract.model === model);
}

export function requestContract(request: KernelRunRequest) {
  if (kernelApplicationAddress(request)) return runtimeContract(request.model.id);
}
