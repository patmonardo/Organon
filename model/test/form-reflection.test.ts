import { expect, it } from 'vitest';
import response from '../../gds/fixtures/collections/form/form_pureform_shell_dispatch/02-form-response.json';
import { formContext, FormReflectionSchema } from '../src/sdsl/form-reflection';

it('projects the sevenfold Kernel record as a single observed fact without the raw hooks or task payload', () => {
  const form = FormReflectionSchema.parse(response);
  const program = response.data.proof.programForm;
  expect(form.pre_eval).toEqual(program.pre_eval);
  expect(form.run_report.returnJudgment).toBeNull();
  expect(form.task_job_receipt).toEqual({
    jobId: program.task_job_receipt.jobId, state: 'succeeded',
  });
  const agent = formContext(form, 'example');
  expect(agent.context.facts).toMatchObject([{
    id: 'form.Evaluation:' + program.run_report.runId, provenance: 'observed', value: form,
  }]);
  expect(form).not.toHaveProperty('apply');
  expect(form).not.toHaveProperty('artifactHooks');
});

it('requires a FormServer response and all three principle references', () => {
  const invalid = structuredClone(response);
  invalid.data.proof.programForm.pre_eval.given_forms[0].principle_morph = 'principle.shape';
  expect(FormReflectionSchema.safeParse(invalid).success).toBe(false);
  expect(FormReflectionSchema.safeParse({ ...response, ok: false }).success).toBe(false);
});
