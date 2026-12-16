import { z } from 'zod';
import { FormPreviewSchema } from '@organon/model/sdsl/form-preview';
import { connectApplicationServer } from './application-rest';
import { referrals } from '@data/referrals';
import {
  algorithmList, compileRequest, directResult, graphList, pipelineIr, pipelineResult,
  requestSchema, sampleName, type Catalog, type WorkResult,
} from '@data/schema/algorithms';

type Port = ReturnType<typeof connectApplicationServer>;
const failure = z.object({ message: z.string() });
const receipt = z.object({
  proof: z.object({ programForm: pipelineIr.extend({
    run_report: pipelineResult.shape.report, task_job_receipt: pipelineResult.shape.job,
  }) }),
});

// Identities and catalogs are selected by the host, never by a browser request.
const sample = { user: { username: 'workbench' }, databaseId: 'algorithm-sample' };

export function isWorkbenchHost(host: string | null) {
  return host !== null && /^(localhost|127\.0\.0\.1)(:\d+)?$/.test(host);
}

export class AlgorithmModel {
  private readonly scope = {
    user: { username: process.env.ORGANON_WORKBENCH_USER || 'contact-demo' },
    databaseId: process.env.ORGANON_WORKBENCH_DATABASE || 'contact-demo',
  };

  constructor(private readonly port: Port = connectApplicationServer()) {}

  private async call(input: { facade: string; op: string }, example = false) {
    const result = await this.port.run({
      model: { id: 'gds.' + input.facade + '.' + input.op },
      input: { ...input, ...(example ? sample : this.scope) },
    });
    if (!result.ok) {
      const error = failure.safeParse(result.error);
      throw new Error(error.success ? error.data.message : 'The Kernel refused this request.');
    }
    return result.output;
  }

  async catalog(): Promise<Catalog> {
    const algorithms = algorithmList.parse(await this.call({ facade: 'algorithms', op: 'list' }));
    const graphs = graphList.parse(await this.call({ facade: 'graph_store_catalog', op: 'listGraphs' }));
    return { algorithms, graphs: graphs.entries };
  }

  private async prepareExample() {
    const graph = { graphName: sampleName };
    const found = await this.call({ ...graph, facade: 'graph_store_catalog', op: 'graphExists' }, true);
    if (!z.object({ exists: z.boolean() }).parse(found).exists) {
      const put = { ...graph, facade: 'graph_store', op: 'put', snapshot: referrals };
      await this.call(put, true);
    }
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
