import { z } from 'zod';
import { GdsTsjsonResponseSchema, kernelApplicationAddress, type KernelPort } from '@organon/logic';
import type { Program } from '@sdk/sdsl/graphframe';
import { selectedGraph } from '../../operation-graph';
import { localHost, type StudioMonitor } from './monitor';
import { runCli } from './cli';

export const scope = { user: { username: 'studio' }, databaseId: 'inline', graphName: 'studio-inline' } as const;
const batch = z.tuple([GdsTsjsonResponseSchema, GdsTsjsonResponseSchema]);

// Each batch owns a fresh in-process catalog. Never send the temporary put
// to a shared Application Server. Include the selection in the Monitor trace.
export function operationPort(graph: Program, host: string | null, monitor?: StudioMonitor, kernel?: KernelPort, activityId?: string): KernelPort {
  if (!kernel && !localHost(host)) throw new Error('Open Studio on localhost to run Operations.');
  const snapshot = selectedGraph(graph);
  const port: KernelPort = kernel ?? {
    name: 'tsjson_cli', mode: 'live',
    async run(request) {
      const address = kernelApplicationAddress(request);
      if (!address) throw new Error('Kernel model and operation disagree.');
      const put = { ...scope, facade: 'graph_store', op: 'put', snapshot };
      const [created, result] = batch.parse(await runCli([put, request.input]));
      if (!created.ok) return { ok: false, error: created.error };
      if (created.op !== 'put' || result.op !== address.op) throw new Error('Unexpected Kernel operation');
      z.object({
        graphName: z.literal(scope.graphName), nodeCount: z.literal(snapshot.nodes.length),
        relationshipCount: z.literal(snapshot.relationships.length),
      }).parse(created.data);
      return result.ok ? { ok: true, output: result.data } : { ok: false, error: result.error };
    },
  };
  const wire = monitor?.liveKernel(port, activityId) ?? port;
  return {
    name: wire.name, mode: wire.mode,
    run: request => wire.run({ ...request, params: { snapshot } }),
  };
}
