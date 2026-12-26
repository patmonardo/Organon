import { z } from 'zod';
import { GdsApplicationAddressSchema, gdsApplicationOperationId, type GdsApplicationAddress } from '../../schema/common';

// Kernel execution boundary (JSON-first). TS authors requests; adapters run them.

export const KernelModelRefSchema = z.object({
  id: z.string(),
  kind: z.string().optional(),
  version: z.string().optional(),
});
export type KernelModelRef = z.infer<typeof KernelModelRefSchema>;

export const KernelRunRequestSchema = z.object({
  model: KernelModelRefSchema,
  input: z.unknown(),
  params: z.record(z.string(), z.unknown()).optional(),
});
export type KernelRunRequest = z.infer<typeof KernelRunRequestSchema>;

export const KernelRunResultSchema = z.object({
  ok: z.boolean(),
  output: z.unknown().optional(),
  error: z.unknown().optional(),
});
export type KernelRunResult = z.infer<typeof KernelRunResultSchema>;

export const KERNEL_ACTIONS = {
  run: 'kernel.run',
} as const;

export type KernelMode = 'live' | 'mock' | 'replay' | 'unknown';

export interface KernelPort {
  readonly mode?: KernelMode;
  readonly name: string;
  run(request: KernelRunRequest): Promise<KernelRunResult>;
}

// Read the address from the request and check it against the recorded identity.
export function kernelApplicationAddress({ model, input }: KernelRunRequest) {
  const address = GdsApplicationAddressSchema.safeParse(input);
  if (address.success && model.id === gdsApplicationOperationId(address.data)) return address.data;
}

export function invokeKernelModel(port: KernelPort, call: GdsApplicationAddress & Record<string, unknown>) {
  return port.run({ model: { id: gdsApplicationOperationId(call) }, input: call });
}
