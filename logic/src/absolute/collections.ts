import type { z } from 'zod';
import type { GdsUserSchema } from '../schema/common';
import { invokeKernelModel, type KernelPort } from './core/kernel-port';

export type CollectionScope = { user: z.input<typeof GdsUserSchema>; databaseId: string };

export type CollectionOperation<P, R> = {
  call: {
    shape: { op: { value: string } };
    parse(input: unknown): { facade: 'collections'; op: string; program: P };
  };
  result: { parse(output: unknown): R };
};

// Keep the parsed submission alongside its reply so a caller can check the
// result against the exact program sent, even if an editor has since changed.
export function createCollectionService(port: KernelPort) {
  return async function run<P, R>(
    operation: CollectionOperation<P, R>, input: CollectionScope & { program: NoInfer<P> },
  ) {
    const call = operation.call.parse({
      ...input, facade: 'collections', op: operation.call.shape.op.value,
    });
    const reply = await invokeKernelModel(port, call);
    if (!reply.ok) return { ok: false as const, error: reply.error };
    return { ok: true as const, program: call.program, output: operation.result.parse(reply.output) };
  };
}
