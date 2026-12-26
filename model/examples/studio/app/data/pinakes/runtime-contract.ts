import {
  GdsCollectionsOperations, GdsComponentOperations, GdsFormOperations,
  gdsApplicationOperationId, kernelApplicationAddress, type KernelRunRequest,
} from '@organon/logic';
import { pluginMethodId } from '@sdk/sdsl/plugin-api';
import { directApis } from '../../schema/studio';
import { algorithmResults } from '../../../algorithms';

// A contract can be read in both directions. Related methods never establish
// the caller of a particular exchange, especially during replay.
function contract(facade: keyof typeof directApis, op: string, topic: string, methods: string[]) {
  return { model: gdsApplicationOperationId({ facade, op }), op, api: directApis[facade], topic, methods };
}

export const frameContracts = Object.entries(GdsCollectionsOperations).map(([frame, { call }]) =>
  contract('collections', call.shape.op.value, frame, [pluginMethodId(frame, 'collect')]));

export const runtimeContracts = [
  ...frameContracts,
  ...GdsComponentOperations.flatMap(({ frame, methods }) =>
    methods.map(([method, { call }]) =>
      contract('collections', call.shape.op.value, frame, [pluginMethodId(frame, method)]))),
  ...Object.entries(algorithmResults).map(([method, result]) =>
    contract('algorithms', result.shape.algorithm.value, 'algorithms', [pluginMethodId('algorithms', method)])),
  ...Object.entries(GdsFormOperations).map(([method, call]) => {
    const methods = [pluginMethodId('catalog', method)];
    if (method === 'preview') methods.push('analytics.preview');
    if (method === 'preview' || method === 'evaluate') methods.push('analytics.query');
    return contract('form_eval', call.shape.op.value, 'form', methods);
  }),
];

export function runtimeContract(model: unknown) {
  return runtimeContracts.find(contract => contract.model === model);
}

export function requestContract(request: KernelRunRequest) {
  if (kernelApplicationAddress(request)) return runtimeContract(request.model.id);
}
