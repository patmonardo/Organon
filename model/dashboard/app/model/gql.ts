import { z } from 'zod';
import { gqlComponent, gqlForm, GqlPreviewSchema, GqlReceiptSchema, type GqlEvidence } from '@organon/model/sdsl/analytics-gql';
import { sampleName } from '@data/schema/algorithms';
import { GraphWorkbench } from './graph-workbench';

const request = z.strictObject({
  query: z.string().trim().min(1).max(4096),
  graph: z.string().min(1).nullable(),
  action: z.enum(['preview', 'evaluate']),
});
export type GqlRequest = z.infer<typeof request>;
const evaluation = z.object({
  proof: z.object({ programForm: z.object({
    run_report: z.object({ linkedFormId: z.string(), terminalDisposition: z.string() }),
    task_job_receipt: z.object({
      jobId: z.string(), succeeded: z.boolean(), error: z.string().nullish(),
      pipelineOutputs: z.array(z.object({ component: z.string(), rows: z.unknown() })).optional(),
    }),
  }) }),
});

export class GqlModel extends GraphWorkbench {
  async execute(input: unknown): Promise<GqlEvidence> {
    const { graph, query, action } = request.parse(input);
    const sample = graph === null;
    if (sample) await this.prepareExample();
    else if (!(await this.graphs()).some(g => g.name === graph)) throw new Error('Graph unavailable. Refresh the catalog.');
    const name = graph ?? sampleName;
    const preview = GqlPreviewSchema.parse(await this.call(gqlForm(name, query, 'preview'), sample));
    if (preview.task?.graphName !== name) throw new Error('The prepared graph changed.');
    if (action === 'preview') return { preview };

    const { run_report: report, task_job_receipt: job } = evaluation.parse(
      await this.call(gqlForm(name, query, 'evaluate'), sample),
    ).proof.programForm;
    if (report.linkedFormId !== preview.linkedFormId) throw new Error('The Form changed after preview.');
    if (!job.succeeded || report.terminalDisposition !== 'succeeded') {
      throw new Error(job.error || 'The Form did not accept the query result.');
    }
    const output = job.pipelineOutputs?.[0];
    if (output?.component !== gqlComponent) throw new Error('Missing GQL receipt.');
    return { preview, jobId: job.jobId, receipt: GqlReceiptSchema.parse(output.rows) };
  }
}
