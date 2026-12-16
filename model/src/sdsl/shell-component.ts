// These are public names in the Shell registry. Registration and the modes
// available for execution still come from the Kernel.
import { z } from 'zod';

export const AlgorithmNameSchema = z.string().regex(/^[a-z][a-z0-9_]*$/);
export const AnalyticsNameSchema = z.string().regex(/^analytics\.[a-z][a-z0-9_]*$/);
const gmlName = z.string().regex(/^(?!analytics\.|oculus\.)[a-z][a-z0-9_]*\.(train|predict)$/);

const pipelineName = z.union([AnalyticsNameSchema, gmlName]);

export function formOperator(kind: 'algorithm' | 'pipeline', name: string) {
  return kind === 'algorithm' ? 'algo.' + AlgorithmNameSchema.parse(name)
    : 'shell.' + pipelineName.parse(name);
}

const modes = z.array(z.string().regex(/^[a-z][a-z0-9_]*$/)).min(1);
export const ShellComponentSchema = z.union([
  z.object({ kind: z.literal('algorithm'), intension: z.null(), name: AlgorithmNameSchema, modes }),
  z.object({ kind: z.literal('pipeline'), intension: z.literal('analytic'), name: AnalyticsNameSchema, modes }),
  z.object({ kind: z.literal('pipeline'), intension: z.literal('synthetic'), name: gmlName, modes }),
]).transform(component => {
  // A Form qualifies the operator. opInputs, compiled plans and receipts
  // retain the registry name, including its pipeline family when present.
  const operator = formOperator(component.kind, component.name);
  return { ...component, operator, namespace: operator.slice(0, operator.lastIndexOf('.')) };
});
