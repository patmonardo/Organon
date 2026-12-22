import { z } from 'zod';
import { FormPreviewSchema, type FormPreview } from '@organon/model/sdsl/form-preview';
import { modelGraphName } from '@organon/model/sdsl/analytics-sml';
import { GraphWorkbench } from './graph-workbench';
import { sampleName } from '@data/schema/algorithms';

const evaluation = z.object({
  proof: z.object({ programForm: z.object({
    run_report: z.object({ linkedFormId: z.string(), terminalDisposition: z.string() }),
    task_job_receipt: z.object({
      jobId: z.string().min(1), succeeded: z.boolean(), error: z.string().nullish(),
      pipelineOutputs: z.array(z.object({ component: z.string(), rows: z.unknown() })).optional(),
    }),
  }) }),
});

type Action = 'preview' | 'evaluate';
type Form = { facade: string; op: Action; graphName: string; program: { morph: { patterns: string[] } } };

export class AnalyticsForm extends GraphWorkbench {
  protected async submit(
    graph: string | null | { study: 'features' | 'model' },
    action: Action,
    build: (name: string, op: Action) => Form,
    checkPreview?: (preview: FormPreview) => void,
  ) {
    const sample = typeof graph !== 'string';
    let name: string;
    if (graph === null) {
      name = sampleName;
      await this.prepareExample();
    } else if (typeof graph === 'string') {
      name = graph;
      if (!(await this.graphs()).some(g => g.name === graph)) throw new Error('Graph unavailable. Refresh the catalog.');
    } else if (graph.study === 'model') {
      // TaskD requires a graph context. The standalone Plan only reads the submitted values.
      name = modelGraphName;
      await this.prepareExample(name, { nodes: [0], relationships: [] });
    } else {
      const { featureGraph } = await import('./feature-study');
      name = featureGraph.name;
      await this.prepareExample(name, featureGraph.snapshot);
    }
    const form = build(name, 'preview');
    const patterns = form.program.morph.patterns.slice(0, -1);
    const preview = FormPreviewSchema.parse(await this.runForm('preview', form, sample));
    const task = preview.task;
    const calls = task?.gdsl.components;
    if (task?.graphName !== name || task.outputGraphName !== null || calls?.length !== patterns.length ||
        calls.some((call, i) => 'shell.' + call.component !== patterns[i] ||
          call.intension !== 'analytic' || call.mode !== 'stream' ||
          call.requires.length !== (i === 0 ? 0 : 1) || (i > 0 && call.requires[0] !== calls[i - 1].index))) {
      throw new Error('The prepared graph or Shell plan changed.');
    }
    checkPreview?.(preview);
    if (action === 'preview') return { preview };

    const { run_report: report, task_job_receipt: job } = evaluation.parse(
      await this.runForm('evaluate', build(name, 'evaluate'), sample),
    ).proof.programForm;
    if (report.linkedFormId !== preview.linkedFormId) throw new Error('The Form changed after preview.');
    if (!job.succeeded || report.terminalDisposition !== 'succeeded') {
      throw new Error(job.error || 'The Form did not accept the analysis.');
    }
    const outputs = job.pipelineOutputs;
    if (outputs?.length !== calls.length || outputs.some((output, i) => output.component !== calls[i].component)) {
      throw new Error('Missing or unexpected Shell receipt.');
    }
    return { preview, jobId: job.jobId, outputs };
  }
}
