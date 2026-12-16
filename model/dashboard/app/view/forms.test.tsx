// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import { contactReferrals, exampleForm, formSources } from '@model/forms';
import { GET } from '../(controller)/forms/context/route';
import { FormsView } from './forms';

afterEach(cleanup);

it('keeps the selected run when switching between Form Inspector and Agent context', () => {
  render(<FormsView example={exampleForm} study={contactReferrals} />);
  expect(screen.getByRole('heading', { level: 1, name: 'Form Manager' })).toBeTruthy();
  fireEvent.click(screen.getByRole('button', { name: 'Contact · Named graph' }));
  fireEvent.click(screen.getByRole('button', { name: 'Agent context' }));
  expect(screen.getByRole('region', { name: 'Agent context' })).toBeTruthy();
  fireEvent.click(screen.getByRole('button', { name: 'Form Inspector' }));
  const inspector = within(screen.getByRole('region', { name: 'Form Inspector' }));
  expect(inspector.getByText('Astra')).toBeTruthy();
  expect(inspector.getByRole('heading', { level: 3, name: 'Run evidence' })).toBeTruthy();
});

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

it('separates current source, recorded evidence and local files in the IR inspector', async () => {
  render(<FormsView example={exampleForm} study={contactReferrals} sources={formSources} />);
  const click = (name: string) => fireEvent.click(screen.getByRole('button', { name }));
  const value = (name: string) => JSON.parse(screen.getByLabelText(name, { selector: 'pre' }).textContent!);
  click('GDSL / SDSL IR');
  expect(value('Program')).toEqual(formSources.pageRank);
  click('Linker');
  expect(value('Linker').operations[0].kind).toBe('establish_principle');
  click('Contact · Named graph');
  click('GDSL / SDSL IR');
  expect(value('Record SDSL').id).toBe('dashboard.contacts');
  click('Program');
  expect(value('Program').sdsl).toEqual([{ name: 'MVC', version: '1' }]);
  click('AppFrame');
  expect(value('AppFrame')).toEqual(contactReferrals.published.preview);
  click('Fact trace');
  const trace = value('Fact trace');
  const agent = await GET(new Request('http://localhost/forms/context?run=published')).json();
  expect(trace.map((event: { payload: unknown }) => event.payload))
    .toEqual(agent.context.facts.map((fact: { value: unknown }) => fact.value));

  const file = { name: 'local.json', size: 5000, text: async () => JSON.stringify({
    ok: true, op: 'evaluate', data: {
      operator: 'form_server.run', graphName: 'local', nodeCount: 1, relationshipCount: 0,
      proof: { programForm: { ...exampleForm, raw: 'untrusted' } },
    },
  }) };
  fireEvent.change(screen.getByLabelText('Open JSON'), { target: { files: [file] } });
  await screen.findByText('Local file · local.json');
  click('GDSL / SDSL IR');
  expect(value('Contract')).toEqual(exampleForm.contract);
  expect(screen.queryByRole('button', { name: 'Program' })).toBeNull();
  expect(screen.queryByRole('button', { name: 'AppFrame' })).toBeNull();
  click('Fact trace');
  expect(value('Fact trace')[0].payload).not.toHaveProperty('raw');
});
