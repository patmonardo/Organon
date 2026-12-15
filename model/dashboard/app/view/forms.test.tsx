// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import { contactReferrals, exampleForm } from '@model/forms';
import { GET } from '../(controller)/forms/context/route';
import { FormsView } from './forms';

afterEach(cleanup);

it('mirrors the Contact preview, Form and named graph in the Agent endpoint and download', async () => {
  render(<FormsView example={exampleForm} study={contactReferrals} />);
  for (const [run, label] of [['ephemeral', 'In memory'], ['published', 'Named graph']] as const) {
    fireEvent.click(screen.getByRole('button', { name: 'Contact · ' + label }));
    const published = run === 'published';
    expect(screen.getByText(published ? 'Unsatisfied' : 'Satisfied')).toBeTruthy();
    expect(!!screen.queryByText('Astra')).toBe(published);
    expect(!!screen.queryByText('Missing evidence · dataset_artifact')).toBe(published);
    fireEvent.click(screen.getByRole('button', { name: 'Agent context' }));
    const link = screen.getByRole('link', { name: 'Download Agent context' });
    const download = decodeURIComponent(link.getAttribute('href')!.split(',')[1]);
    const response = await GET(new Request('http://localhost/forms/context?run=' + run)).json();
    const { facts, schema } = response.context;
    expect(facts).toEqual(JSON.parse(download).context.facts);
    expect(schema.fieldCount).toBe(published ? 3 : 2);
    expect(facts[0].value.task_job_receipt.state).toBe('succeeded');
    expect(facts[1].value).toEqual(contactReferrals[run].preview);
    if (published) expect(facts[2].value.scores).toEqual(contactReferrals.published.scores);
    expect(download).not.toContain('@example.com');
  }
  fireEvent.click(screen.getByRole('button', { name: 'PageRank' }));
  expect(screen.getByText('entity::centrality')).toBeTruthy();
});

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
