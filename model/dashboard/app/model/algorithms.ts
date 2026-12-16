import { z } from 'zod';
import { FormPreviewSchema } from '@organon/model/sdsl/form-preview';
import { GraphWorkbench } from './graph-workbench';
import {
  algorithmList, compileRequest, directResult, pipelineIr, pipelineResult,
  requestSchema, type Catalog, type WorkResult,
} from '@data/schema/algorithms';

export { isWorkbenchHost } from './graph-workbench';

const receipt = z.object({
  proof: z.object({ programForm: pipelineIr.extend({
    run_report: pipelineResult.shape.report, task_job_receipt: pipelineResult.shape.job,
  }) }),
});

export class AlgorithmModel extends GraphWorkbench {
  async catalog(): Promise<Catalog> {
    const algorithms = algorithmList.parse(await this.call({ facade: 'algorithms', op: 'list' }));
    return { algorithms, graphs: await this.graphs() };
  }

  async execute(input: unknown): Promise<WorkResult> {
    const request = requestSchema.parse(input);
    const call = compileRequest(request, await this.catalog());
    const example = request.graph === null;
    if (example) await this.prepareExample();
    if (request.action === 'direct') {
      return { kind: 'direct', direct: directResult.parse(await this.call(call, example)) };
    }
    // The server releases preview frames. Always check the current compilation before submission.
    const preview = FormPreviewSchema.parse(await this.call({ ...call, op: 'preview' }, example));
    const components = preview.task?.gdsl.components;
    if (preview.task?.graphName !== call.graphName || components?.length !== request.steps.length ||
        components.some(component => {
      const step = request.steps[component.index];
      return step?.name !== component.component || step.mode !== component.mode;
    })) throw new Error('The Kernel plan did not match the requested steps.');
    if (request.action === 'preview') return { kind: 'preview', preview };
    const { run_report: report, task_job_receipt: job, ...ir } =
      receipt.parse(await this.call(call, example)).proof.programForm;
    if (report.linkedFormId !== preview.linkedFormId) throw new Error('The evaluated Form changed after preview.');
    return { kind: 'evaluate', preview, pipeline: { report, job, ir } };
  }
}
