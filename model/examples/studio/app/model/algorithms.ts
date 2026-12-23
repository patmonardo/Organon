import type { z } from 'zod';
import { invokeKernelModel, type KernelPort } from '@organon/logic';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { agentOperation } from '@sdk/sdsl/agent-operation';
import type { StudioApi } from '../api.generated';
import type { algorithmResults } from '../../algorithms';
import { scope } from './operation-port';
import { studioAction } from './frame-action';

type Method = keyof StudioApi['algorithms'];
type Input<M extends Method> = Parameters<StudioApi['algorithms'][M]>[0];

type Output = z.infer<typeof algorithmResults[Method]>;

export function compute<T extends Output>(
  port: KernelPort,
  schema: z.ZodType<T> & { shape: { algorithm: z.ZodLiteral<string> } },
  { graph, ...config }: Input<Method>,
) {
  const op = schema.shape.algorithm.value;
  const run = (settings: typeof config) => invokeKernelModel(port, {
    ...scope, facade: 'algorithms', op, mode: 'stream', config: settings,
  });
  return agentOperation(port, run, data => {
    const output = schema.parse(data);
    const result = output.result;
    const values = 'scores' in result ? result.scores : 'centralities' in result ? result.centralities : result.components;
    if (result.nodeCount !== graph.snapshot.nodes.length || values.length !== result.nodeCount) {
      throw new Error('Expected one result per input node.');
    }
    return output;
  })(config);
}

export function load({ query }: PluginRequest) {
  return { initial: query.algorithm, pageRank, degreeCentrality, wcc };
}
export type AlgorithmsModel = ReturnType<typeof load>;

async function pageRank(input: Input<'pageRank'>) {
  'use server';
  return studioAction(api => api.algorithms.pageRank(input));
}
async function degreeCentrality(input: Input<'degreeCentrality'>) {
  'use server';
  return studioAction(api => api.algorithms.degreeCentrality(input));
}
async function wcc(input: Input<'wcc'>) {
  'use server';
  return studioAction(api => api.algorithms.wcc(input));
}
