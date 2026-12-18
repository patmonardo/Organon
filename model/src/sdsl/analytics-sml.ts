// Shell accepts a bounded Model specification. Oculus owns Feature judgment.
import { z } from 'zod';
import { RecognitionReview, type RecognitionStudy } from './recognition';
import { formOperator } from './shell-component';
import type { FormPreview } from './form-preview';

export const smlComponent = 'analytics.sml';
export const smlOperator = formOperator('pipeline', smlComponent);
export const Measurement = z.enum(['both', 'characters', 'bytes']);
export type Measurement = z.infer<typeof Measurement>;

const name = z.string().min(1);
const count = z.number().int().nonnegative();
const stage = z.literal('metaframe.sml.stage');
export const SmlReceiptSchema = z.object({
  analysis: stage, artifactIds: z.tuple([stage]), frame: z.literal('MetaFrame'),
  input: z.literal('baseframe.gql.matches').nullable(), rowCount: count,
  facts: z.object({ mode: z.literal('Fit'), admitted: count, refused: count }),
  result: z.object({
    order: z.array(name).min(1).max(16), admitted: z.array(name),
    links: z.array(z.object({ provider: name, feature: name, column: name })),
    refusals: z.array(z.object({ feature: name, reason: name, ground: name })),
    columns: z.array(z.object({ name, values: z.array(z.number().int()).max(100) })),
    truncated: z.boolean(),
  }),
}).refine(({ input, rowCount, facts, result }) => {
  const { order, admitted, refusals, columns, truncated } = result;
  const decided = [...admitted, ...refusals.map(r => r.feature)];
  // Check the integrity of the response. The Kernel owns scheduling and admission.
  const names = new Set(order);
  const columnNames = new Set(columns.map(c => c.name));
  return truncated === (rowCount > 100) && facts.admitted === admitted.length && facts.refused === refusals.length &&
    names.size === order.length && decided.length === names.size && new Set(decided).size === names.size &&
    decided.every(n => names.has(n)) && result.links.every(l => names.has(l.provider) && names.has(l.feature)) &&
    columnNames.size === columns.length && columns.length === admitted.length + (input ? 0 : 1) &&
    (input !== null || columns[0]?.name === 'value') && admitted.every(n => columnNames.has(n)) &&
    columns.every(c => c.values.length === Math.min(100, rowCount));
}, 'The stage must account for every Feature and every returned row.');

export type SmlReceipt = z.infer<typeof SmlReceiptSchema>;
export type SmlEvidence = { preview: FormPreview; stage?: SmlReceipt; jobId?: string };

// The wire contract only bounds the input. FormBuilder and Plan judge it.
const label = name.max(48);
const countSchema = z.strictObject({
  units: z.array(label).min(1).max(16),
  sorts: z.array(label).max(16),
});
export const FeatureProposal = z.strictObject({
  kind: z.literal('features'),
  values: z.array(z.int32()).min(1).max(100),
  features: z.array(z.strictObject({
    name: label, unit: label, left: label, right: z.union([label, z.int32()]),
    provides: label.optional(), requires: label.optional(),
  })).min(1).max(16),
  schema: countSchema.optional(), previousSchema: countSchema.optional(),
});

export const ModelDraft = FeatureProposal.required({ schema: true });
export type ModelDraft = z.infer<typeof ModelDraft>;
export const modelGraphName = 'metaframe-workbench';

export const StageVocabulary = z.object({
  nodes: z.array(z.tuple([name, z.array(name)])).min(1),
  links: z.array(z.tuple([name, name, name])),
  common: z.array(name), linkFields: z.array(name),
  fieldsByLink: z.record(name, z.array(name)).optional(),
  maxLinks: count, maxFields: count,
});
export type StageVocabulary = z.infer<typeof StageVocabulary>;

export const ModelReviewSchema = z.object({
  graph: StageVocabulary.optional(),
  experiment: RecognitionReview.optional(),
  model: name,
  features: z.array(z.object({
    name, modality: name, ground: z.string(), downstream: z.array(name),
  })).min(1).max(16),
  order: z.array(name).min(1).max(16),
  links: z.array(z.object({
    provider: name, feature: name, column: name,
    typing: z.union([
      z.object({ status: z.enum(['well-typed', 'untyped']) }),
      z.object({ status: z.literal('ill-typed'), provides: name, requires: name }),
    ]),
  })),
  revision: z.object({
    compatibility: z.enum(['identical', 'conservative', 'widening', 'breaking']),
    newlyAppropriate: z.array(name), newlyInappropriate: z.array(name),
  }).nullable(),
});
export type ModelReview = z.infer<typeof ModelReviewSchema>;

export function featureForm(graphName: string, model: z.infer<typeof FeatureProposal> | { kind: 'recognition'; study: RecognitionStudy }, op: 'preview' | 'evaluate') {
  return {
    facade: 'form_eval', op, graphName,
    program: { morph: { patterns: [smlOperator, 'form.return'] } },
    opInputs: { [smlComponent]: { model } },
  };
}
