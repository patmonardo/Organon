import { z } from 'zod';
import { createFormService, type KernelPort } from '@organon/logic';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { createAgentApi } from '@sdk/sdsl/agent.generated';
import { agentOperation } from '@sdk/sdsl/agent-operation';
import { gqlComponent, gqlForm, GqlReceiptSchema } from '@sdk/sdsl/analytics-gql';
import { smlComponent, SmlReceiptSchema } from '@sdk/sdsl/analytics-sml';
import type { Analysis } from '../../analytics';
import { selectedGraph } from '../../operation-graph';
import { scope } from './operation-port';
import { studioAction } from './frame-action';

const evaluation = z.object({
  graphName: z.literal(scope.graphName),
  proof: z.object({ programForm: z.object({
    run_report: z.object({ linkedFormId: z.string(), terminalDisposition: z.string() }),
    task_job_receipt: z.object({
      jobId: z.string().min(1), succeeded: z.boolean(), error: z.string().nullish(),
      pipelineOutputs: z.array(z.object({ component: z.string(), rows: z.unknown() })).optional(),
    }),
  }) }),
});

export async function prepare(port: KernelPort, { graph, query, unit }: Analysis) {
  const form = gqlForm(scope.graphName, query, 'preview', unit);
  const result = await createAgentApi(port).form.preview({ ...scope, ...form });
  if (!result.ok) return result;
  const task = result.output.task;
  const calls = task?.gdsl.components;
  const snapshot = selectedGraph(graph);
  const expected = unit ? [gqlComponent, smlComponent] : [gqlComponent];
  if (task?.graphName !== scope.graphName || task.outputGraphName !== null ||
    task.nodeCount !== snapshot.nodes.length || task.relationshipCount !== snapshot.relationships.length ||
    calls?.length !== expected.length || calls.some((call, i) =>
      call.component !== expected[i] || call.intension !== 'analytic' || call.mode !== 'stream' ||
      call.requires.length !== i || (i === 1 && call.requires[0] !== calls[0].index))) {
    throw new Error('The prepared graph or analytic plan changed.');
  }
  return result;
}

export async function analyze(port: KernelPort, input: Analysis) {
  // A preview is released immediately. Recheck this exact plan before evaluation.
  const plan = await prepare(port, input);
  if (!plan.ok) return plan;
  const preview = plan.output;
  const { query, unit } = input;
  const form = gqlForm(scope.graphName, query, 'evaluate', unit);
  return agentOperation(port, createFormService(port).evaluate, data => {
    const { run_report: report, task_job_receipt: job } = evaluation.parse(data).proof.programForm;
    if (report.linkedFormId !== preview.linkedFormId) throw new Error('The Form changed after preview.');
    if (!job.succeeded || report.terminalDisposition !== 'succeeded') {
      throw new Error(job.error || 'The Kernel refused this analysis.');
    }
    const outputs = job.pipelineOutputs;
    if (outputs?.length !== (unit ? 2 : 1) || outputs[0].component !== gqlComponent ||
      (unit && outputs[1].component !== smlComponent)) throw new Error('Unexpected analytic receipts.');
    const receipt = GqlReceiptSchema.parse(outputs[0].rows);
    const stage = unit ? SmlReceiptSchema.parse(outputs[1].rows) : undefined;
    if (stage && (!stage.input || stage.rowCount !== receipt.result.rowCount ||
      stage.result.order.slice().sort().join() !== 'bytes,chars')) {
      throw new Error('The SML stage does not match the GQL rows.');
    }
    return { preview, jobId: job.jobId, receipt, ...(stage && { stage }) };
  })({ ...scope, ...form });
}

export function load(_request: PluginRequest) {
  return { preview, query };
}
export type AnalyticsModel = ReturnType<typeof load>;

async function preview(input: Analysis) {
  'use server';
  return studioAction(api => api.analytics.preview(input));
}
async function query(input: Analysis) {
  'use server';
  return studioAction(api => api.analytics.query(input));
}
