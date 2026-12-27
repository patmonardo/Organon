import { z } from 'zod';
import { AlgorithmNameSchema, formOperator } from '@organon/model/sdsl/shell-component';
import { FormPreviewSchema } from '@organon/model/sdsl/form-preview';
import { RecordedFormSchema } from '@organon/model/sdsl/form-reflection';

const mode = z.enum(['stream', 'stats', 'mutate']);
export const algorithmList = z.array(z.object({
  name: AlgorithmNameSchema,
  modes: z.array(mode).min(1),
})).min(1);
export type Algorithm = z.infer<typeof algorithmList>[number];

export const graphList = z.object({
  entries: z.array(z.object({
    name: z.string().min(1),
    nodeCount: z.number().int().nonnegative(),
    relationshipCount: z.number().int().nonnegative(),
  })),
});
export type Catalog = { algorithms: Algorithm[]; graphs: z.infer<typeof graphList>['entries'] };

const step = z.strictObject({
  name: z.string().min(1),
  mode,
  settings: z.string().max(16384),
});
export type Step = z.infer<typeof step>;
export const maxSteps = 8;
export const requestSchema = z.strictObject({
  action: z.enum(['direct', 'preview', 'evaluate']),
  // null selects the isolated Contact example, independent of catalog names.
  graph: z.string().min(1).nullable(),
  steps: z.array(step).min(1).max(maxSteps),
});
export type WorkRequest = z.infer<typeof requestSchema>;

const object = z.record(z.string(), z.unknown());
export const directResult = z.object({
  algorithm: z.string(), graphName: z.string(), mode,
  configuration: object, result: z.unknown(),
});
// Partial IR may lack the contract or the trace needed by the full Form check.
export const pipelineIr = z.object(RecordedFormSchema.shape).omit({
  graph: true, run_report: true, task_job_receipt: true,
}).partial();
export const pipelineResult = z.object({
  // Older recordings have just the report and job. Live evaluations may also carry Form IR.
  ir: pipelineIr.optional(),
  report: RecordedFormSchema.shape.run_report,
  job: RecordedFormSchema.shape.task_job_receipt.unwrap().extend({
    error: z.string().nullish(),
    calls: z.array(z.object({
      component: z.string(), index: z.number().int(), mode: z.string(),
      outcome: z.string(), detail: z.string().nullish(),
      duration: z.object({ secs: z.number(), nanos: z.number() }),
    })),
  }),
});
export const examples = z.object({
  direct: directResult,
  preview: FormPreviewSchema,
  pipeline: pipelineResult,
});
export type WorkResult =
  | { kind: 'direct'; direct: z.infer<typeof directResult> }
  | { kind: 'preview'; preview: z.infer<typeof FormPreviewSchema> }
  | { kind: 'evaluate'; preview: z.infer<typeof FormPreviewSchema>; pipeline: z.infer<typeof pipelineResult> };

export const sampleName = 'contact-referrals';
export function compileRequest(request: WorkRequest, catalog: Catalog) {
  const { steps, graph, action } = request;
  if (graph !== null && !catalog.graphs.some(g => g.name === graph)) {
    throw new Error('Graph unavailable. Refresh the catalog.');
  }
  if (action === 'direct' && steps.length !== 1) throw new Error('Direct Compute takes one algorithm.');
  // Form opInputs are keyed by component name. Repetition would silently overwrite settings.
  if (new Set(steps.map(s => s.name)).size !== steps.length) {
    throw new Error('Each algorithm can appear once in a pipeline.');
  }
  const inputs = steps.map(({ name, mode, settings }, index) => {
    if (!catalog.algorithms.find(a => a.name === name)?.modes.includes(mode) ||
      (action === 'direct' && mode === 'mutate')) {
      throw new Error('Unsupported algorithm or mode at step ' + (index + 1) + '.');
    }
    let parsed: unknown;
    try { parsed = JSON.parse(settings); } catch { throw new Error('Invalid JSON at step ' + (index + 1) + '.'); }
    const result = object.safeParse(parsed);
    if (!result.success || Object.hasOwn(result.data, 'mode')) {
      throw new Error('Use a JSON object without a mode field at step ' + (index + 1) + '.');
    }
    return { name, mode, config: result.data };
  });
  const graphName = graph ?? sampleName;
  if (action === 'direct') {
    const { name, mode, config } = inputs[0];
    return { facade: 'algorithms', op: name, graphName, mode, config };
  }
  return {
    facade: 'form_eval', op: action, graphName,
    program: { morph: { patterns: [...inputs.map(s => formOperator('algorithm', s.name)), 'form.return'] } },
    opInputs: Object.fromEntries(inputs.map(s => [s.name, { ...s.config, mode: s.mode }])),
  };
}
