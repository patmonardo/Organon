// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { runAlgorithm } from '@controller/algorithms';
import { examples, type Catalog } from '@data/schema/algorithms';
import recording from '@data/algorithm-examples.json';
import { AlgorithmsView } from './algorithms';
import { AutomationView } from './automation';
import { DoctrineDialog } from './doctrine';
import { ReferralPlanStudy } from './referral-study';
import { referralPipeline, shellManual } from '@model/shell-manual';

vi.mock('@controller/algorithms', () => ({ runAlgorithm: vi.fn() }));
afterEach(() => { cleanup(); vi.resetAllMocks(); });

const catalog: Catalog = { graphs: [], algorithms: [
  { name: 'pagerank', modes: ['stream', 'mutate'] }, { name: 'wcc', modes: ['stream'] },
  { name: 'bfs', modes: ['stream'] },
] };
const sample = examples.parse(recording);
const click = (name: string) => fireEvent.click(screen.getByRole('button', { name }));

it('opens only the selected live algorithm as an editable draft and never runs it on load', () => {
  const draft = (name: string) => <AutomationView catalog={catalog} initialPipeline={referralPipeline()} initialAlgorithm={name} />;
  const { rerender } = render(draft('pagerank'));
  expect((screen.getByLabelText('Algorithm 1') as HTMLSelectElement).value).toBe('pagerank');
  expect((screen.getByLabelText('Settings 1') as HTMLTextAreaElement).value).toBe('{}');
  expect(screen.queryByLabelText('Algorithm 2')).toBeNull();
  rerender(draft('bfs'));
  expect((screen.getByLabelText('Algorithm 1') as HTMLSelectElement).value).toBe('bfs');
  expect(screen.getByText('Preview pipeline')).toBeTruthy();
  rerender(draft('missing'));
  expect(screen.getByRole('alert').textContent).toContain('unavailable');
  expect(screen.queryByText('Preview pipeline')).toBeNull();
  expect(runAlgorithm).not.toHaveBeenCalled();
});

it('shows the recorded examples without launching work', () => {
  render(<AlgorithmsView />);
  expect(screen.getByText('Recorded example')).toBeTruthy();
  expect(screen.getByText('3 referrals to Astra')).toBeTruthy();
  expect(screen.getByText('1.66024')).toBeTruthy();
  expect(screen.queryByText('Run algorithm')).toBeNull();
  expect(screen.getByRole('link', { name: /Build a pipeline/ }).getAttribute('href')).toBe('/automation');
  expect(screen.queryByText('Preview pipeline')).toBeNull();
  cleanup();
  render(<AutomationView initialPipeline={referralPipeline()} />);
  expect(screen.getByText('3 referrals to Astra')).toBeTruthy();
  expect(screen.queryByText('Run algorithm')).toBeNull();
  fireEvent.click(screen.getByRole('button', { name: /algo.wcc/ }));
  expect((screen.getByLabelText('Algorithm 2') as HTMLSelectElement).value).toBe('wcc');
  expect(screen.getByText(sample.pipeline.job.jobId)).toBeTruthy();
  click('Pipeline IR');
  expect(screen.queryByRole('button', { name: 'Form IR' })).toBeNull();
  expect(screen.queryByRole('link', { name: /Inspect job/ })).toBeNull();
  expect(runAlgorithm).not.toHaveBeenCalled();
});

it('invalidates previews on edits and opens the exact job after execution', async () => {
  vi.mocked(runAlgorithm).mockResolvedValue({ result: { kind: 'preview', preview: sample.preview } });
  render(<AutomationView catalog={catalog} initialPipeline={referralPipeline()} />);
  click('Preview pipeline');
  await screen.findByText('Run pipeline');
  click('Add step');
  expect(screen.queryByText('Run pipeline')).toBeNull();
  click('Move step 3 up');
  expect((screen.getByLabelText('Algorithm 2') as HTMLSelectElement).value).toBe('bfs');
  click('Remove step 2');
  click('Preview pipeline');
  await screen.findByText('Run pipeline');
  const ir = { operation_receipts: [
    { operationSequence: 0, operation: 'execute_task', evidenceKind: 'task_job', status: 'executed' as const },
  ] };
  vi.mocked(runAlgorithm).mockResolvedValueOnce({
    result: { kind: 'evaluate', preview: sample.preview, pipeline: { ...sample.pipeline, ir } },
  });
  click('Run pipeline');
  expect((await screen.findByRole('link', { name: /Inspect job/ })).getAttribute('href')).toBe('/jobs?job=' + sample.pipeline.job.jobId);
  click('Pipeline IR');
  click('Form IR');
  expect(JSON.parse(screen.getByLabelText('Form IR', { selector: 'pre' }).textContent!)).toEqual(ir);
});

it('clears old scores on changes and surfaces a Kernel refusal', async () => {
  vi.mocked(runAlgorithm).mockResolvedValueOnce({ result: { kind: 'direct', direct: sample.direct } })
    .mockResolvedValueOnce({ error: 'Unsupported setting' });
  render(<AlgorithmsView catalog={catalog} />);
  click('Run algorithm');
  await screen.findByText('PageRank scores');
  fireEvent.change(screen.getByLabelText('Settings'), { target: { value: '{"bad":1}' } });
  expect(screen.queryByText('PageRank scores')).toBeNull();
  click('Run algorithm');
  expect((await screen.findByRole('alert')).textContent).toBe('Unsupported setting');
});

it('inspects compiled Direct Compute and pipeline requests before submitting anything', async () => {
  render(<AlgorithmsView catalog={catalog} />);
  const value = (name: string) => JSON.parse(screen.getByLabelText(name, { selector: 'pre' }).textContent!);
  click('Direct Compute IR');
  expect(value('Next request')).toEqual({
    facade: 'algorithms', op: 'pagerank', graphName: 'contact-referrals', mode: 'stream', config: { maxIterations: 50 },
  });
  fireEvent.change(screen.getByLabelText('Settings'), { target: { value: '{' } });
  expect(value('Draft').error).toContain('Invalid JSON');
  cleanup();
  render(<AutomationView catalog={catalog} initialPipeline={referralPipeline()} />);
  click('Pipeline IR');
  expect(value('Next request')).toMatchObject({
    facade: 'form_eval', op: 'preview', program: { morph: { patterns: ['algo.pagerank', 'algo.wcc', 'form.return'] } },
  });
  expect(runAlgorithm).not.toHaveBeenCalled();
  vi.mocked(runAlgorithm).mockResolvedValueOnce({ result: { kind: 'preview', preview: sample.preview } });
  click('Preview pipeline');
  await screen.findByText('Run pipeline');
  expect(value('Next request').op).toBe('evaluate');
  click('AppFrame');
  expect(value('AppFrame')).toEqual(sample.preview);
  click('Add step');
  expect(screen.queryByRole('button', { name: 'AppFrame' })).toBeNull();
  expect(runAlgorithm).toHaveBeenCalledTimes(1);
});

it('opens the Doctrine pipeline on the sample without starting work', () => {
  const steps = referralPipeline();
  expect(steps.map(({ name, mode }) => [name, mode])).toEqual(
    sample.pipeline.job.calls.map(({ component, mode }) => [component, mode]));
  render(<AutomationView catalog={catalog} initialPipeline={steps} />);
  expect(screen.getByRole('button', { name: 'Preview pipeline' })).toBeTruthy();
  expect((screen.getByLabelText('Graph') as HTMLSelectElement).value).toBe('');
  expect((screen.getByLabelText('Settings 1') as HTMLTextAreaElement).value).toBe(steps[0].settings);
  expect(runAlgorithm).not.toHaveBeenCalled();
});

it('reports a missing referral mode before offering other algorithms', () => {
  render(<AutomationView catalog={{ ...catalog, algorithms: catalog.algorithms.slice(1) }} initialPipeline={referralPipeline()} />);
  expect(screen.getByRole('alert').textContent).toContain('cannot run the referral pipeline');
  expect(screen.getByRole('button', { name: 'Preview pipeline' })).toBeTruthy();
  expect(screen.queryByText('Run algorithm')).toBeNull();
  expect(screen.queryByText('algo.pagerank')).toBeNull();
  expect(runAlgorithm).not.toHaveBeenCalled();
});

it('keeps direct calls read-only and a single Shell step on the Form route', () => {
  const choices: Catalog = { ...catalog, algorithms: [...catalog.algorithms, { name: 'write_only', modes: ['mutate'] }] };
  render(<AlgorithmsView catalog={choices} />);
  expect(screen.queryByRole('option', { name: 'write only' })).toBeNull();
  expect(screen.queryByRole('option', { name: 'mutate' })).toBeNull();
  expect(screen.queryByText('Add step')).toBeNull();
  cleanup();
  render(<AutomationView catalog={catalog} initialPipeline={referralPipeline()} />);
  click('Remove step 1');
  click('Pipeline IR');
  const draft = JSON.parse(screen.getByLabelText('Next request', { selector: 'pre' }).textContent!);
  expect(draft).toMatchObject({
    facade: 'form_eval', op: 'preview', program: { morph: { patterns: ['algo.wcc', 'form.return'] } },
  });
  expect(runAlgorithm).not.toHaveBeenCalled();
});

it('keeps the live preview intact while comparing recorded plans in Doctrine', async () => {
  vi.mocked(runAlgorithm).mockResolvedValue({ result: { kind: 'preview', preview: sample.preview } });
  render(<AutomationView catalog={catalog} initialPipeline={referralPipeline()}
    help={<DoctrineDialog><ReferralPlanStudy study={shellManual.referralStudy} panel /></DoctrineDialog>} />);
  click('Preview pipeline');
  await screen.findByText('Run pipeline');
  const dialog = screen.getByRole('dialog', { hidden: true }) as HTMLDialogElement;
  dialog.showModal = () => { dialog.open = true; };
  dialog.close = () => { dialog.open = false; };
  click('Doctrine');
  click('stream');
  expect(dialog.textContent).toContain('No dependency');
  click('Close Doctrine');
  expect(dialog.open).toBe(false);
  expect((screen.getByLabelText('Mode 1') as HTMLSelectElement).value).toBe('mutate');
  expect(screen.getByText('Run pipeline')).toBeTruthy();
  expect(runAlgorithm).toHaveBeenCalledTimes(1);
});
