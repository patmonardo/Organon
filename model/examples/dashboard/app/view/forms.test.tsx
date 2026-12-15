// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import { exampleForm } from '@model/forms';
import { FormsView } from './forms';

afterEach(cleanup);

it('keeps a successful task distinct from an unsatisfied Form return in both views', () => {
  const example = structuredClone(exampleForm);
  example.run_report.terminalDisposition = 'return_contract_failed';
  example.run_report.returnJudgment = {
    satisfied: false, executionSucceeded: true, rationale: 'Missing a witness', missingEvidenceKinds: ['witness'],
  };
  example.evaluation_slot.state = 'Failed';
  example.pre_eval.given_forms[0].monadic_evaluation = 'Failed';
  render(<FormsView example={example} />);
  expect(screen.getByText('succeeded')).toBeTruthy();
  expect(screen.getByText('Unsatisfied')).toBeTruthy();
  expect(screen.getByText('Missing evidence · witness')).toBeTruthy();
  fireEvent.click(screen.getByRole('button', { name: 'Agent context' }));
  const link = screen.getByRole('link', { name: 'Download Agent context' });
  const agent = JSON.parse(decodeURIComponent(link.getAttribute('href')!.split(',')[1]));
  expect(agent.context.facts[0].value).toEqual(example);
});

it('switches application projections while retaining the same PureForm', () => {
  const example = structuredClone(exampleForm);
  const forms = example.pre_eval.given_forms;
  example.contract.form.shape.required_fields = ['email'];
  example.contract.form.shape.type_constraints = { email: 'string' };
  forms.push({ ...forms[0], application_form: 'review', effect_entity: 'entity::review' });
  render(<FormsView example={example} />);
  fireEvent.change(screen.getByLabelText('ApplicationForm'), { target: { value: '1' } });
  expect(screen.getByText('entity::review')).toBeTruthy();
  expect(screen.getByText('email: string')).toBeTruthy();
  expect(screen.getByText('algo.pagerank')).toBeTruthy();
  expect(screen.queryByText('entity::centrality')).toBeNull();
});

it('keeps the last record visible after an invalid local file', async () => {
  render(<FormsView example={exampleForm} />);
  const file = { name: 'bad.json', size: 2, text: async () => '{}' };
  fireEvent.change(screen.getByLabelText('Open JSON'), { target: { files: [file] } });
  expect(await screen.findByRole('alert')).toBeTruthy();
  expect(screen.getByText('entity::centrality')).toBeTruthy();
});
