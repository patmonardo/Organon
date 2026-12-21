import { formPreviewFact } from '@organon/model/sdsl/form-preview';
import { formContext, FormReflectionSchema } from '@organon/model/sdsl/form-reflection';
import type { ReferralRun } from '@model/forms';

export function referralEvidence({ preview, form, scores }: ReferralRun) {
  const facts = [formPreviewFact(preview)];
  if (scores) facts.push({
    kind: 'graph.NodeProperty',
    payload: { graphName: form.task_job_receipt?.persistedGraph, property: 'rank', scores },
    meta: { factStore: {
      store: 'GraphStore', op: 'index', kind: 'PageRank', ids: [form.run_report.runId],
    } },
  });
  return facts;
}

export function referralContext(run: ReferralRun) {
  return formContext(run.form, 'example', referralEvidence(run));
}

export async function openFormResponse(file: File) {
  if (file.size > 4 * 1024 * 1024) throw new Error('Choose a JSON file up to 4 MiB.');
  const text = await file.text();
  try {
    return FormReflectionSchema.parse(JSON.parse(text));
  } catch {
    throw new Error('Choose a form_eval.evaluate response containing the FormServer proof.');
  }
}
