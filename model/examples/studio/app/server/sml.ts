import type { z } from 'zod';
import { createFormService, type KernelPort } from '@organon/logic';
import { FeatureProposal, featureForm, smlComponent, SmlReceiptSchema } from '@sdk/sdsl/analytics-sml';
import { previewForm } from '@sdk/sdsl/form-preview';
import { graph_frame, type Program } from '@sdk/sdsl/graphframe';
import { evaluation } from '../model/analytics';
import { scope } from './operation-port';

export type FeatureModel = z.input<typeof FeatureProposal>;
export type SmlApi = ReturnType<typeof smlApi>;

// Standalone additive Models. The application supplies observations and Features.
// The Kernel determines their dependency order and admission.
export function smlApi(open: (graph: Program) => KernelPort) {
  async function prepare(input: FeatureModel) {
    const model = FeatureProposal.parse(input);
    // Form needs a request-local graph. Give each observation an ordinal ID.
    const port = open(graph_frame(model.values.map((_, i) => i), []).stream_relationships());
    const form = (op: 'preview' | 'evaluate') => ({ ...scope, ...featureForm(scope.graphName, model, op) });
    const preview = await previewForm(port, form('preview'));
    const task = preview.task;
    const review = task?.modelReview;
    const steps = task?.gdsl.components;
    const names = model.features.map(feature => feature.name);
    const matches = (actual: string[]) => actual.length === names.length &&
      new Set(actual).size === names.length && actual.every(name => names.includes(name));
    if (task?.graphName !== scope.graphName || task.nodeCount !== model.values.length ||
        task.relationshipCount !== 0 || task.outputGraphName !== null ||
        steps?.length !== 1 || steps[0].component !== smlComponent ||
        steps[0].mode !== 'stream' || steps[0].intension !== 'analytic' ||
        review?.model !== 'counts' || !matches(review.order) || !matches(review.features.map(f => f.name))) {
      throw new Error('The planned Model or Feature changed.');
    }
    return { port, form, model, preview: { ...preview, task: { ...task, modelReview: review } } };
  }

  return {
    async preview(input: FeatureModel) {
      return (await prepare(input)).preview;
    },

    async evaluate(input: FeatureModel) {
      // A preview releases its resources. Prepare this exact input again before execution.
      const { port, form, model, preview } = await prepare(input);
      const result = await createFormService(port).evaluate(form('evaluate'));
      if (!result.ok) throw new Error('The Kernel could not evaluate the SML Model.');
      const { run_report: report, task_job_receipt: job } = evaluation.parse(result.output).proof.programForm;
      const outputs = job.pipelineOutputs;
      if (report.linkedFormId !== preview.linkedFormId || report.terminalDisposition !== 'succeeded' ||
          !job.succeeded || outputs?.length !== 1 || outputs[0].component !== smlComponent) {
        throw new Error('The Kernel did not complete the previewed SML Plan.');
      }
      const stage = SmlReceiptSchema.parse(outputs[0].rows);
      const { columns, order } = stage.result;
      const expected = preview.task.modelReview.order;
      if (stage.input !== null || stage.rowCount !== model.values.length ||
          order.length !== expected.length || order.some((name, i) => name !== expected[i]) ||
          columns[0].values.some((value, i) => value !== model.values[i])) {
        throw new Error('The SML receipt does not match the input or planned Feature order.');
      }
      return { preview, jobId: job.jobId, stage };
    },
  };
}
