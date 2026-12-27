import { GdsDirectCollectionCalls, createCollectionService, type CollectionOperation, type CollectionScope as Scope, kernelApplicationAddress, type KernelPort, type KernelRunRequest } from '@organon/logic';
import type { AgentResult } from '../sdsl/agent-operation';

type Collect<P, R> = (port: KernelPort, scope: Scope, program: P) => Promise<AgentResult<R>>;

const operations = new Set<string>(GdsDirectCollectionCalls.map(call => call.shape.op.value));

// A recorded model and the request it describes must identify the same operation.
export function directCollectionOp(request: KernelRunRequest) {
  const address = kernelApplicationAddress(request);
  if (address?.facade === 'collections' && operations.has(address.op)) return address.op;
}

// Wire validation belongs to Logic. Each Frame also verifies that this result
// satisfies the particular program that was sent to the Kernel.
export function directCollect<P, R>(contract: CollectionOperation<P, R>, verify: (program: P, output: R) => void): Collect<P, R> {
  return async (port, scope, program) => {
    const source = { port: port.name, mode: port.mode ?? 'unknown' };
    const reply = await createCollectionService(port)(contract, { ...scope, program });
    if (!reply.ok) return { source, ok: false, error: reply.error };
    verify(reply.program, reply.output);
    return { source, ok: true, output: reply.output };
  };
}

export function bindCollect<P, R>(port: KernelPort, collect: Collect<P, R>) {
  return ({ user, databaseId, program }: Scope & { program: P }) =>
    collect(port, { user, databaseId }, program);
}
