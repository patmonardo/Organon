import { z } from 'zod';
import { FeatureConflict } from '@data/schema/feature-study';
import { study } from './feature-study';
import { featureForm, SmlReceiptSchema, type SmlEvidence } from '@organon/model/sdsl/analytics-sml';
import { AnalyticsForm } from './analytics-form';

const request = z.strictObject({ conflict: FeatureConflict, action: z.enum(['preview', 'evaluate']) });
export type SmlRequest = z.infer<typeof request>;

export class SmlModel extends AnalyticsForm {
  async execute(input: unknown): Promise<SmlEvidence> {
    const { conflict, action } = request.parse(input);
    const selected = study.cases.find(c => c.conflict === conflict);
    if (!selected) throw new Error('Unknown Feature comparison.');
    const { preview, jobId, outputs } = await this.submit({ study: 'features' }, action,
      (name, op) => featureForm(name, selected.proposal, op));
    if (!outputs) return { preview };
    const stage = SmlReceiptSchema.parse(outputs[0].rows);
    if (stage.input !== null || stage.result.columns[0].values.join() !== selected.proposal.values.join()) {
      throw new Error('Unexpected Feature study input.');
    }
    return { preview, jobId, stage };
  }
}
