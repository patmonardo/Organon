// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { runExperiment } from '@controller/experiment';
import { RecognitionStudy, draftMatrix } from '@organon/model/sdsl/recognition';
import { gqlLesson } from '@model/gql-lesson';
import { ExperimentWorkbench } from './experiment';

vi.mock('@controller/experiment', () => ({ runExperiment: vi.fn() }));
afterEach(() => { cleanup(); vi.resetAllMocks(); });

const study = RecognitionStudy.parse({
  rules: { lowercase: 'vary', strip_period: 'off', trim: 'off' }, test: 'lowercase',
  tokens: [{ token: 'company', spelling: 'Apple', expected: 'Apple' }],
});

it('requires review before Fit and removes evidence on revision', async () => {
  const review = {
    study, unit: 'token' as const, response: 'correct' as const, controls: ['spelling', 'expected'] as ['spelling', 'expected'],
    trials: draftMatrix(study).map(t => ({ ...t, admitted: ['lowercase', 'correct'] })),
  };
  const reviewed = { preview: gqlLesson.preview, review, receipt: undefined, jobId: undefined };
  vi.mocked(runExperiment).mockResolvedValueOnce({ result: reviewed }).mockResolvedValueOnce({ result: {
    ...reviewed, jobId: 'exp', receipt: {
      analysis: 'metaframe.sml.stage', input: null, artifactIds: ['metaframe.sml.stage'], rowCount: 1,
      frame: 'MetaFrame', facts: { mode: 'Fit', admitted: 2, refused: 0 },
      experiment: {
        study, factor: 'lowercase', publishedTrial: 1, verdict: 'Refuted',
        observations: [[{ token: 'company', candidate: 'Apple', correct: true }], [{ token: 'company', candidate: 'apple', correct: false }]],
        comparisons: [{ token: 'company', from: 0, to: 1, changed: true }],
        effects: [{ factors: ['lowercase'], estimate: -1 }],
      },
    },
  } });
  render(<ExperimentWorkbench initial={study} enabled />);
  fireEvent.click(screen.getByText('Review design'));
  expect(runExperiment).toHaveBeenCalledWith({ study, action: 'preview' });
  fireEvent.click(await screen.findByText('Run experiment'));
  expect(runExperiment).toHaveBeenLastCalledWith({ study, action: 'evaluate' });
  expect(await screen.findByText('Invariance · Refuted')).toBeTruthy();
  expect(screen.getByText('Lost')).toBeTruthy();
  fireEvent.change(screen.getByLabelText('expected 1'), { target: { value: 'apple' } });
  expect(screen.queryByText('Invariance · Refuted')).toBeNull();
  expect(screen.queryByText('Experiment IR')).toBeNull();
  expect(screen.getByText('Review design')).toBeTruthy();
});

it('changes the crossing and test together and prevents duplicate IDs', () => {
  render(<ExperimentWorkbench initial={study} enabled />);
  const group = (name: string) => within(screen.getByRole('group', { name }));
  fireEvent.click(group('Trim spaces').getByText('vary'));
  expect(screen.getByText('4 trials × 1 token')).toBeTruthy();
  fireEvent.click(group('Lowercase').getByText('on'));
  expect(screen.getByText(/Does trimming whitespace/)).toBeTruthy();
  fireEvent.click(screen.getByText('Add token'));
  for (const [field, value] of [['Token ID', 'company'], ['spelling', 'A'], ['expected', 'a']]) {
    fireEvent.change(screen.getByLabelText(field + ' 2'), { target: { value } });
  }
  expect(screen.getByText('Review design').hasAttribute('disabled')).toBe(true);
  expect(runExperiment).not.toHaveBeenCalled();
});
