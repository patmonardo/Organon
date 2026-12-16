// The Agent and Dashboard submit the same Form. Only the Kernel parses MATCH.
import { formOperator } from './shell-component';
import { z } from 'zod';
import { FormPreviewSchema } from './form-preview';

export const gqlComponent = 'analytics.gql';
export const gqlOperator = formOperator('pipeline', gqlComponent);
export function gqlForm(graphName: string, query: string, op: 'preview' | 'evaluate') {
  return {
    facade: 'form_eval', op, graphName,
    program: { morph: { patterns: [gqlOperator, 'form.return'] } },
    opInputs: { [gqlComponent]: { query } },
  };
}

export const GqlPreviewSchema = FormPreviewSchema.refine(({ task }) => {
  const calls = task?.gdsl.components;
  return task?.outputGraphName === null && calls?.length === 1 &&
    calls[0].component === gqlComponent && calls[0].intension === 'analytic' && calls[0].mode === 'stream';
}, 'Expected one analytics.gql call.');

export const GqlReceiptSchema = z.object({
  workflow: z.literal('baseframe.gql'), pluginId: z.literal('graphframe.gql'),
  judgment: z.literal('admitted'), summary: z.string(),
  mediationTrace: z.array(z.string()), artifactIds: z.array(z.string()),
  result: z.object({
    column: z.string(), values: z.array(z.string()).max(100),
    rowCount: z.number().int().nonnegative(), truncated: z.boolean(),
  }),
}).refine(({ result, artifactIds }) => artifactIds.includes('baseframe.gql.matches') &&
  result.values.length === Math.min(result.rowCount, 100) && result.truncated === (result.rowCount > 100));

export type GqlEvidence = {
  preview: z.output<typeof GqlPreviewSchema>;
  receipt?: z.output<typeof GqlReceiptSchema>;
  jobId?: string;
};
