import { z } from 'zod';
import { gqlForm, GqlReceiptSchema, type GqlEvidence } from '@organon/model/sdsl/analytics-gql';
import { Measurement, SmlReceiptSchema } from '@organon/model/sdsl/analytics-sml';
import { AnalyticsForm } from './analytics-form';

const request = z.strictObject({
  query: z.string().trim().min(1).max(4096),
  graph: z.union([z.string().min(1), z.strictObject({ study: z.literal('features') })]).nullable(),
  action: z.enum(['preview', 'evaluate']),
  unit: Measurement.optional(),
});
export type GqlRequest = z.infer<typeof request>;

export class GqlModel extends AnalyticsForm {
  async execute(input: unknown): Promise<GqlEvidence> {
    const { graph, query, action, unit } = request.parse(input);
    const { preview, jobId, outputs } = await this.submit(graph, action, (name, op) => gqlForm(name, query, op, unit));
    if (!outputs) return { preview };
    const receipt = GqlReceiptSchema.parse(outputs[0].rows);
    const stage = unit ? SmlReceiptSchema.parse(outputs[1].rows) : undefined;
    if (stage && (!stage.input || stage.rowCount !== receipt.result.rowCount ||
        stage.result.order.slice().sort().join() !== 'bytes,chars')) {
      throw new Error('The MetaFrame does not match the GQL projection.');
    }
    return { preview, jobId, receipt, stage };
  }
}
