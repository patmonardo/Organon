// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { runModel } from '@controller/model-builder';
import { gqlLesson } from '@model/gql-lesson';
import { ModelDraft, SmlReceiptSchema } from '@organon/model/sdsl/analytics-sml';
import { StageQueryReceipt } from '@organon/model/sdsl/analytics-gql';
import { ModelWorkbench } from './model-builder';
import { difference } from './stage-designer';

vi.mock('@controller/model-builder', () => ({ runModel: vi.fn() }));
afterEach(() => { cleanup(); vi.resetAllMocks(); });

it('compares complete rows independently of order and retains nulls and multiplicity', () => {
  expect(difference([['q'], ['p'], ['q'], [null]], [[null], ['q'], ['p'], ['null']]))
    .toEqual({ added: [['q']], removed: [['null']] });
});

it('uses the Kernel vocabulary, follows a result to the draft and invalidates edited queries', async () => {
  const initial = ModelDraft.parse({
    kind: 'features', values: [2], schema: { units: ['count'], sorts: ['Count'] },
    features: [{ name: 'notes', left: 'value', right: 1, unit: 'count', provides: 'Count' }],
  });
  const preview = structuredClone(gqlLesson.preview);
  preview.task!.modelReview = {
    model: 'counts', order: ['notes'], links: [], revision: null,
    features: [{ name: 'notes', modality: 'Necessary', ground: 'Admitted', downstream: [] }],
    graph: { nodes: [['Feature', ['name', 'status', 'ground']]], links: [['Feature', 'DEPENDS_ON', 'Feature']],
      common: ['id'], linkFields: ['kind'], fieldsByLink: { DEPENDS_ON: ['column', 'typing', 'requires', 'provides'] }, maxLinks: 3, maxFields: 8 },
  };
  const stage = SmlReceiptSchema.parse({
    analysis: 'metaframe.sml.stage', artifactIds: ['metaframe.sml.stage'], input: null,
    frame: 'MetaFrame', rowCount: 1, facts: { mode: 'Fit', admitted: 1, refused: 0 },
    result: { order: ['notes'], admitted: ['notes'], links: [], refusals: [], truncated: false,
      columns: [{ name: 'value', values: [2] }, { name: 'notes', values: [3] }] },
  });
  const receipt = StageQueryReceipt.parse({
    workflow: 'baseframe.gql', pluginId: 'graphframe.gql', artifactIds: ['baseframe.gql.matches'],
    judgment: 'admitted', summary: 'MATCH', mediationTrace: [], result: {
      source: 'metaframe.sml.stage', rowCount: 1, truncated: false,
      columns: [{ name: 'a.name', values: ['notes'] }, { name: 'a.status', values: ['admitted'] }],
    },
  });
  vi.mocked(runModel).mockResolvedValueOnce({ result: { preview } }).mockResolvedValueOnce({ result: { preview } })
    .mockResolvedValueOnce({ result: { preview, stage, receipt, jobId: 'fit' } });
  render(<ModelWorkbench initial={initial} enabled design />);
  const click = (name: string) => fireEvent.click(screen.getByRole('button', { name }));
  expect(runModel).not.toHaveBeenCalled();
  click('Preview query');
  await screen.findByText('Fit & query');
  expect(within(screen.getByLabelText('Return another property')).getByRole('option', { name: 'r1.typing' })).toBeTruthy();
  click('Remove last hop');
  expect(screen.queryByText('Fit & query')).toBeNull();
  expect(screen.queryByRole('option', { name: 'r1.typing' })).toBeNull();
  click('Preview query');
  await screen.findByText('Fit & query');
  click('Fit & query');
  const table = await screen.findByRole('table', { name: 'Live stage matches' });
  expect(runModel).toHaveBeenLastCalledWith({ model: initial, query: 'MATCH (a:Feature)\nRETURN a.name, a.status', action: 'evaluate' });
  click('Pin for comparison');
  click('Edit Feature notes');
  expect(document.activeElement).toBe(screen.getByLabelText('provides 1'));
  fireEvent.click(within(table).getByText('admitted'));
  expect(screen.getByLabelText('Filter value')).toHaveProperty('value', 'admitted');
  expect(screen.queryByRole('table', { name: 'Live stage matches' })).toBeNull();
  expect(screen.getByText(/comparison paused/)).toBeTruthy();
  click('Edit GQL');
  expect(screen.getByLabelText('Stage GQL')).toHaveProperty('value', "MATCH (a:Feature)\nWHERE a.status = 'admitted'\nRETURN a.name, a.status");
});
