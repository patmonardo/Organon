import type { FormEvalCall, KernelPort } from '@organon/logic/dist/absolute/core/kernel-port.js';
import { z } from 'zod';
import { contextFromFactTrace, type FactTraceEvent } from './fact-trace';
import { ModelReviewSchema } from './analytics-sml';
import { ComponentPlanSchema } from './task-snapshot';

const count = z.number().int().nonnegative();
const name = z.string().min(1);

export const LogicBindingSchema = z.object({
  name,
  version: z.string().nullable(),
  sourceFeature: z.object({ origin: z.literal('sdsl'), index: count }),
});

// A preview describes one compilation. The Kernel releases the AppFrame
// immediately, so it cannot supply a run handle, a job or a return judgment.
export const FormPreviewSchema = z.object({
  version: z.literal(1),
  operator: z.literal('form_server.prepare'),
  linkedFormId: name,
  state: z.literal('ready_for_evaluation'),
  selectedForms: z.array(name),
  logicBinding: LogicBindingSchema.nullable(),
  // Older previews only described the graph on the task.
  graph: z.object({ name, nodes: count, links: count }).nullable().optional(),
  task: z.object({
    graphName: name,
    nodeCount: count,
    relationshipCount: count,
    outputGraphName: name.nullable(),
    stages: z.array(name).min(1),
    outputs: z.array(name),
    gdsl: ComponentPlanSchema,
    modelReview: ModelReviewSchema.optional(),
  }).nullable(),
}).refine(({ graph, task }) => !task || graph === undefined || (
  graph !== null && graph.name === task.graphName && graph.nodes === task.nodeCount &&
  graph.links === task.relationshipCount
), 'The TaskFrame must use the graph selected by GraphFrame.');

export const FormPreviewResponse = z.object({
  ok: z.literal(true),
  op: z.literal('preview'),
  data: FormPreviewSchema,
});

export type FormPreview = z.output<typeof FormPreviewSchema>;
export type FormPreviewInput = Pick<FormEvalCall, 'user' | 'databaseId' | 'program'> &
  Partial<Pick<FormEvalCall, 'graphName' | 'outputGraphName'>> & Record<string, unknown>;

/** Accept an evaluation request, but always ask the Kernel to preview it. */
export async function previewForm(port: KernelPort, input: FormPreviewInput): Promise<FormPreview> {
  const result = await port.run({
    model: { id: 'gds.form_eval.preview' },
    input: { ...input, facade: 'form_eval', op: 'preview' },
  });
  if (!result.ok) {
    const error = z.object({ message: z.string() }).safeParse(result.error);
    throw new Error(error.success ? error.data.message : 'Form preview failed');
  }
  return FormPreviewSchema.parse(result.output);
}

export function formPreviewFact(preview: FormPreview): FactTraceEvent {
  return {
    kind: 'form.Preview',
    payload: preview,
    meta: { factStore: {
      store: 'FormServer', op: 'index', kind: 'AppFrame', ids: [preview.linkedFormId],
    } },
  };
}

export function formPreviewContext(preview: FormPreview) {
  return contextFromFactTrace([formPreviewFact(preview)], {
    schema: { id: 'form_eval.preview', name: 'Prepared Form' },
  });
}
