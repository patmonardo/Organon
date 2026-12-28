import { expect, it } from 'vitest';
import response from '../../gds/fixtures.old/collections/form/form_pureform_shell_dispatch/02-form-response.json';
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

it('preserves the Form contract, VM source and link decisions but excludes host and raw runtime data', () => {
  const program = structuredClone(response.data.proof.programForm);
  const contract = {
    ...program.contract,
    sdsl: [{ name: 'MVC', version: '1', attributes: { domain: 'dashboard.contacts' } }],
  };
  const first = program.linked_form.operations[0];
  const operation = { ...first, sourceFeature: { origin: 'base_pattern', index: 0 } };
  const linked = { ...program.linked_form, operations: [operation, ...program.linked_form.operations.slice(1)] };
  const form = FormReflectionSchema.parse({
    ...response, data: { ...response.data, proof: { programForm: {
      ...program, contract, linked_form: { ...linked, session: 'private-session' },
    } } },
  });
  expect(form.contract).toEqual(contract);
  expect(form.linked_form).toEqual(linked);
  expect(form).not.toHaveProperty('vm_lifecycle');
  expect(form.task_job_receipt).not.toHaveProperty('owner');
});
