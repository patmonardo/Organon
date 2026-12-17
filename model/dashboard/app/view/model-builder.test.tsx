// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { runModel } from '@controller/model-builder';
import { gqlLesson } from '@model/gql-lesson';
import { ModelDraft, SmlReceiptSchema } from '@organon/model/sdsl/analytics-sml';
import { ModelWorkbench } from './model-builder';

vi.mock('@controller/model-builder', () => ({ runModel: vi.fn() }));
afterEach(() => { cleanup(); vi.resetAllMocks(); });

const initial = ModelDraft.parse({
  kind: 'features', values: [3], schema: { units: ['count', 'seconds'], sorts: ['Count'] },
  features: [{ name: 'notes', left: 'value', right: 1, unit: 'count', provides: 'Count' }],
});

it('displays live grounds, clears stale results and compares the last fitted schema on the next edit', async () => {
  const preview = structuredClone(gqlLesson.preview);
  preview.task!.modelReview = {
    model: 'counts', order: ['notes'], links: [], revision: null,
    features: [{ name: 'notes', modality: 'Necessary', ground: 'Kernel mark ground', downstream: [] }],
  };
  const stage = SmlReceiptSchema.parse({
    analysis: 'metaframe.sml.stage', artifactIds: ['metaframe.sml.stage'], input: null,
    frame: 'MetaFrame', rowCount: 1, facts: { mode: 'Fit', admitted: 1, refused: 0 },
    result: { order: ['notes'], admitted: ['notes'], links: [], refusals: [], truncated: false,
      columns: [{ name: 'value', values: [3] }, { name: 'notes', values: [4] }] },
  });
  vi.mocked(runModel).mockResolvedValueOnce({ result: { preview } })
    .mockResolvedValueOnce({ result: { preview, stage, jobId: 'fit' } })
    .mockResolvedValueOnce({ error: 'Schema refused' });
  render(<ModelWorkbench initial={initial} enabled />);
  expect(runModel).not.toHaveBeenCalled();
  fireEvent.click(screen.getByText('Analyze Model'));
  expect(await screen.findByText('Kernel mark ground')).toBeTruthy();
  expect(screen.queryByRole('table')).toBeNull();
  fireEvent.click(screen.getByText('Run Model'));
  expect(await screen.findByRole('table', { name: 'Live MetaFrame output' })).toBeTruthy();
  expect(runModel).toHaveBeenLastCalledWith({ action: 'evaluate', model: initial });
  fireEvent.change(screen.getByLabelText('Licensed units'), { target: { value: 'count' } });
  expect(screen.queryByRole('table')).toBeNull();
  expect(screen.queryByText('Kernel mark ground')).toBeNull();
  fireEvent.click(screen.getByText('Analyze Model'));
  expect((await screen.findByRole('alert')).textContent).toBe('Schema refused');
  expect(runModel).toHaveBeenLastCalledWith({ action: 'preview', model: {
    ...initial, schema: { ...initial.schema, units: ['count'] }, previousSchema: initial.schema,
  } });
  fireEvent.click(screen.getByText('Reset example'));
  expect(screen.queryByText(/Last fit/)).toBeNull();
});

it('lets readers explore the draft offline without simulating a result', () => {
  render(<ModelWorkbench initial={initial} enabled={false} />);
  expect(screen.getByText('Analyze Model').hasAttribute('disabled')).toBe(true);
  fireEvent.click(screen.getByText('+ Add Feature'));
  expect(screen.getByLabelText('name 2')).toBeTruthy();
  fireEvent.click(screen.getByLabelText('Remove Feature 2'));
  expect(screen.queryByLabelText('name 2')).toBeNull();
  expect(runModel).not.toHaveBeenCalled();
});
