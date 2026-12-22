import type { FormOperation, KernelPort, KernelRunResult } from '@organon/logic';
import { formCatalogSchema, saveCatalogSchema, savedCatalogSchema } from './form-catalog';
import { FormPreviewSchema } from './form-preview';
import { FormReflectionSchema } from './form-reflection';

// Logic supplies the GDSL inputs. Each operation needs an explicit Agent reading.
export const formResults = {
  catalog: (output: unknown) => formCatalogSchema.parse(output),
  savedCatalog: (output: unknown) => savedCatalogSchema.parse(output).record,
  saveCatalog: (output: unknown) => saveCatalogSchema.parse(output).record,
  preview: (output: unknown) => FormPreviewSchema.parse(output),
  evaluate: (output: unknown) => FormReflectionSchema.parse({ ok: true, op: 'evaluate', data: output }),
} satisfies Record<FormOperation, (output: unknown) => unknown>;

export type AgentResult<T> = {
  source: { port: string; mode: NonNullable<KernelPort['mode']> };
} & ({ ok: true; output: T } | { ok: false; error: unknown });

// A valid reply can report a failed return judgment. Keep the report intact.
export function agentOperation<Input, Output>(
  port: KernelPort,
  run: (input: Input) => Promise<KernelRunResult>,
  project: (output: unknown) => Output,
) {
  return async (input: Input): Promise<AgentResult<Output>> => {
    const source = { port: port.name, mode: port.mode ?? 'unknown' };
    const result = await run(input);
    if (!result.ok) return { source, ok: false, error: result.error };
    return { source, ok: true, output: project(result.output) };
  };
}
