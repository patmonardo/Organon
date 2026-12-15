// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { runAlgorithm } from '@controller/algorithms';
import { examples, type Catalog } from '@data/schema/algorithms';
import recording from '@data/algorithm-examples.json';
import { AlgorithmsView } from './algorithms';

vi.mock('@controller/algorithms', () => ({ runAlgorithm: vi.fn() }));
afterEach(() => { cleanup(); vi.resetAllMocks(); });

const catalog: Catalog = { graphs: [], algorithms: [
  { name: 'pagerank', modes: ['stream', 'mutate'] }, { name: 'wcc', modes: ['stream'] },
  { name: 'bfs', modes: ['stream'] },
] };
const sample = examples.parse(recording);
const click = (name: string) => fireEvent.click(screen.getByRole('button', { name }));

it('shows the recorded examples without launching work', () => {
  render(<AlgorithmsView />);
  expect(screen.getByText('Recorded example')).toBeTruthy();
  expect(screen.getByText('1.66024')).toBeTruthy();
  expect(screen.queryByText('Run algorithm')).toBeNull();
  click('Pipeline');
  expect(screen.getByText(sample.pipeline.job.jobId)).toBeTruthy();
  expect(screen.queryByRole('link')).toBeNull();
  expect(runAlgorithm).not.toHaveBeenCalled();
});

it('invalidates previews on edits and opens the exact job after execution', async () => {
  vi.mocked(runAlgorithm).mockResolvedValue({ result: { kind: 'preview', preview: sample.preview } });
  render(<AlgorithmsView catalog={catalog} />);
  click('Pipeline');
  click('Preview pipeline');
  await screen.findByText('Run pipeline');
  click('Add step');
  expect(screen.queryByText('Run pipeline')).toBeNull();
  click('Move step 3 up');
  expect((screen.getByLabelText('Algorithm 2') as HTMLSelectElement).value).toBe('bfs');
  click('Remove step 2');
  click('Preview pipeline');
  await screen.findByText('Run pipeline');
  vi.mocked(runAlgorithm).mockResolvedValueOnce({
    result: { kind: 'evaluate', preview: sample.preview, pipeline: sample.pipeline },
  });
  click('Run pipeline');
  expect((await screen.findByRole('link')).getAttribute('href')).toBe('/jobs?job=' + sample.pipeline.job.jobId);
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
