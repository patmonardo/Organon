// The Agent and Dashboard submit the same Form. Only the Kernel parses MATCH.
import { featureForm, type ModelDraft, type SmlEvidence, smlComponent, smlOperator, type Measurement, type SmlReceipt } from './analytics-sml';
import { formOperator } from './shell-component';
import { z } from 'zod';
import { FormPreviewSchema } from './form-preview';

export const gqlComponent = 'analytics.gql';
export const gqlOperator = formOperator('pipeline', gqlComponent);
export function gqlForm(graphName: string, query: string, op: 'preview' | 'evaluate', unit?: Measurement) {
  return {
    facade: 'form_eval', op, graphName,
    program: { morph: { patterns: [gqlOperator, ...(unit ? [smlOperator] : []), 'form.return'] } },
    opInputs: {
      [gqlComponent]: { query },
      ...(unit ? { [smlComponent]: { model: { kind: 'measure', unit } } } : {}),
    },
  };
}

export const GqlPreviewSchema = FormPreviewSchema.refine(({ task }) => {
  const calls = task?.gdsl.components;
  return task?.outputGraphName === null && calls?.length === 1 &&
    calls[0].component === gqlComponent && calls[0].intension === 'analytic' && calls[0].mode === 'stream';
}, 'Expected one analytics.gql call.');

export const gqlProjectionLimit = 100;
export const GqlReceiptSchema = z.object({
  workflow: z.literal('baseframe.gql'), pluginId: z.literal('graphframe.gql'),
  judgment: z.literal('admitted'), summary: z.string(),
  mediationTrace: z.array(z.string()), artifactIds: z.array(z.string()),
  result: z.object({
    column: z.string(), values: z.array(z.string()).max(gqlProjectionLimit),
    rowCount: z.number().int().nonnegative(), truncated: z.boolean(),
  }),
}).refine(({ result, artifactIds }) => artifactIds.includes('baseframe.gql.matches') &&
  result.values.length === Math.min(result.rowCount, gqlProjectionLimit) && result.truncated === (result.rowCount > gqlProjectionLimit));

export type GqlEvidence = {
  preview: z.output<typeof GqlPreviewSchema>;
  receipt?: z.output<typeof GqlReceiptSchema>;
  stage?: SmlReceipt;
  jobId?: string;
};

// One Form fits the proposal and queries that exact stage before the job ends.
export function stageForm(graph: string, model: ModelDraft, query: string, op: 'preview' | 'evaluate') {
  const fit = featureForm(graph, model, op);
  return {
    ...fit,
    program: { morph: { patterns: [smlOperator, gqlOperator, 'form.return'] } },
    opInputs: { ...fit.opInputs, [gqlComponent]: { source: 'metaframe.sml.stage', query } },
  };
}

export const StageQueryReceipt = z.object({
  workflow: z.literal('baseframe.gql'), pluginId: z.literal('graphframe.gql'),
  judgment: z.literal('admitted'), summary: z.string(), mediationTrace: z.array(z.string()),
  artifactIds: z.tuple([z.literal('baseframe.gql.matches')]),
  result: z.object({
    source: z.literal('metaframe.sml.stage'),
    columns: z.array(z.object({
      name: z.string().min(1), values: z.array(z.string().nullable()).max(100),
    })).min(1).max(8),
    rowCount: z.number().int().nonnegative(), truncated: z.boolean(),
  }),
}).refine(({ result: { columns, rowCount, truncated } }) =>
  new Set(columns.map(c => c.name)).size === columns.length &&
  columns.every(c => c.values.length === Math.min(100, rowCount)) && truncated === (rowCount > 100),
'Expected aligned columns from the stage graph.');
export type StageQueryReceipt = z.infer<typeof StageQueryReceipt>;
export type ModelEvidence = SmlEvidence & { receipt?: StageQueryReceipt };
