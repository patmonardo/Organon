import response from '../../../../../gds/fixtures/collections/form/form_pureform_shell_dispatch/02-form-response.json';
import { z } from 'zod';
import { FormPreviewSchema } from '@organon/model/sdsl/form-preview';
import { FormReflectionSchema, RecordedFormSchema } from '@organon/model/sdsl/form-reflection';
import recording from '../data/contact-referrals.json';

// Only the validated projection crosses the server / browser boundary.
export const exampleForm = FormReflectionSchema.parse(response);

const referralRun = z.object({
  preview: FormPreviewSchema,
  form: RecordedFormSchema,
  scores: z.array(z.object({ name: z.string().min(1), score: z.number().nonnegative() })).optional(),
}).refine(({ preview, form, scores }) => {
  const { task } = preview;
  return preview.linkedFormId === form.run_report.linkedFormId &&
    task?.graphName === form.graph.name && task.nodeCount === form.graph.nodes &&
    task.relationshipCount === form.graph.links &&
    task.outputGraphName === (form.task_job_receipt?.persistedGraph ?? null) &&
    (task.outputGraphName ? scores?.length === task.nodeCount : !scores);
}, 'The Contact preview, job receipt and ranked graph must agree.');

export const contactReferrals = z.object({
  ephemeral: referralRun,
  published: referralRun,
}).parse(recording);
export type ContactReferrals = typeof contactReferrals;
export type ReferralRun = ContactReferrals[keyof ContactReferrals];
