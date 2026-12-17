import { z } from 'zod';
import { ModelDraft, featureForm, SmlReceiptSchema } from '@organon/model/sdsl/analytics-sml';
import { stageForm, StageQueryReceipt, type ModelEvidence } from '@organon/model/sdsl/analytics-gql';
import { AnalyticsForm } from './analytics-form';

const request = z.strictObject({ model: ModelDraft, query: z.string().trim().min(1).max(4096).optional(), action: z.enum(['preview', 'evaluate']) });
export type ModelRequest = z.infer<typeof request>;

export class ModelBuilder extends AnalyticsForm {
  async execute(input: unknown): Promise<ModelEvidence> {
    const { model, action, query } = request.parse(input);
    const { preview, jobId, outputs } = await this.submit({ study: 'model' }, action,
      (name, op) => query ? stageForm(name, model, query, op) : featureForm(name, model, op), prepared => {
        const review = prepared.task?.modelReview;
        if (!review) throw new Error('This Kernel does not return a Model review. Rebuild the Application Server.');
        if (query && !review.graph) throw new Error('Update the Application Server to query a fitted Model.');
        const names = new Set(model.features.map(f => f.name));
        if (review.features.length !== model.features.length ||
            review.features.some((f, i) => f.name !== model.features[i].name) ||
            review.order.length !== names.size || new Set(review.order).size !== names.size ||
            review.order.some(name => !names.has(name)) ||
            Boolean(review.revision) !== Boolean(model.previousSchema)) {
          throw new Error('The Kernel reviewed a different Model.');
        }
      });
    if (!outputs) return { preview };
    const stage = SmlReceiptSchema.parse(outputs[0].rows);
    if (stage.input !== null || stage.result.columns[0].values.join() !== model.values.join() ||
        stage.result.order.join() !== preview.task?.modelReview?.order.join()) {
      throw new Error('The returned Dataset or Plan differs from the prepared Model.');
    }
    if (query) return { preview, jobId, stage, receipt: StageQueryReceipt.parse(outputs[1].rows) };
    return { preview, jobId, stage };
  }
}
