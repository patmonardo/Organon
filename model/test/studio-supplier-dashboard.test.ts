import { expect, it, vi } from 'vitest';
import { mockFormKernel } from '@organon/logic';
import { studioApi } from '../examples/studio/app/server/plugin-api';
import { SupplierDashboardModel } from '../examples/studio/app/model/supplier-dashboard';
import { summarize } from '../examples/studio/app/data/supplier-dashboard/locations';
import { operations } from '../examples/studio/plugin-api';
import { suppliers } from '../examples/studio/suppliers';

const findMany = vi.hoisted(() => vi.fn());
vi.mock('../examples/studio/app/model/suppliers', () => ({
  form: { route: '/suppliers' },
  repository: () => ({
    $transaction: (run: (db: unknown) => unknown) => run({ supplier: { findMany } }),
  }),
}));

it('runs the dashboard Contract with named seed records and counts each pair once', async () => {
  const api = studioApi();
  const records = suppliers.store.initial.slice(0, 5);
  const selected = records.filter(row => row.address.endsWith('OR'));
  findMany.mockResolvedValueOnce(records).mockResolvedValueOnce(selected);
  const overview = await SupplierDashboardModel.load(
    { by: 'unknown', group: ' OR ', page: '-1' }, api.supplierDashboard.overview,
  );
  expect(overview).toMatchObject({
    by: 'state', page: 1, group: 'OR', located: 5, matches: 3, rows: selected,
    chart: { series: [{ label: 'OR', value: 3, pairs: 3 }, { label: 'WA', value: 2, pairs: 1 }] },
    pairs: { same: 4, total: 10, probability: 0.4 },
    withoutGroup: { same: 1, total: 1, probability: 1 },
  });
  expect(findMany).toHaveBeenLastCalledWith(expect.objectContaining({
    where: { id: { in: selected.map(row => row.id) } },
  }));
  await expect(api.supplierDashboard.overview.fromJson({ by: 'state', page: 0 })).rejects.toThrow();
  expect(findMany).toHaveBeenCalledTimes(2);
  for (const id of ['alder', '00000000-0000-4000-8000-000000000001']) {
    expect(operations.suppliers.find.request.parse({ id })).toEqual({ id });
  }
});

function addresses(...values: (string | null)[]) {
  return values.map((address, id) => ({ address, id: String(id) }));
}

it('groups city names case-insensitively within a state and keeps unmatched addresses out of every pair', () => {
  const rows = addresses('Portland, OR', 'Main St\nPORTLAND, or 97201-0001', 'Portland, ME', null, 'unknown');
  const result = summarize(rows, { by: 'city', group: 'Portland, OR' });
  expect(result).toMatchObject({
    total: 5, located: 3, cities: 2, states: 2, ids: ['0', '1'],
    pairs: { same: 1, total: 3, probability: 1 / 3 },
    withoutGroup: { same: 0, total: 0, probability: null },
  });
  expect(summarize(rows, { by: 'city', group: 'unmatched' })).toMatchObject({
    ids: ['3', '4'], pairs: result.pairs, withoutGroup: null,
  });
});

it('distinguishes a zero probability from a population without a pair', () => {
  for (const rows of [[], addresses(null), addresses('Boston, MA')]) {
    expect(summarize(rows, { by: 'city' }).pairs).toEqual({ same: 0, total: 0, probability: null });
  }
  expect(summarize(addresses('Salem, OR', 'Bend, OR'), { by: 'city' }).pairs.probability).toBe(0);
});

it('paginates within the selected location while comparing the full population', () => {
  const rows = addresses('Portland, ME', ...Array(7).fill('Salem, OR'));
  expect(summarize(rows, { by: 'state', group: 'OR', page: 10 })).toMatchObject({
    matches: 7, page: 2, totalPages: 2, ids: ['7'], pairs: { same: 21, total: 28 },
  });
});

it('keeps both arms on one population even when a directory group is selected and SML is offline', async () => {
  const records = suppliers.store.initial.slice(0, 5);
  findMany.mockResolvedValueOnce(records).mockResolvedValueOnce([records[0]]);
  const result = await studioApi().supplierDashboard.overview({
    by: 'city', group: 'Portland, OR', experiment: 'locations',
  });
  expect(result).toMatchObject({
    matches: 1, comparison: {
      state: { same: 4, total: 10 }, city: { same: 0, total: 10 }, check: { ok: false },
    },
  });
});

it('checks the planned SML Feature and rejects a mismatched result without replacing the Record counts', async () => {
  const graphName = 'studio-inline';
  const linkedFormId = 'comparison';
  const review = { model: 'counts', features: [{ name: 'partners', modality: 'Necessary', ground: 'count', downstream: [] }], links: [], revision: null, order: ['partners'] };
  const preview = {
    version: 1, operator: 'form_server.prepare', linkedFormId, state: 'ready_for_evaluation',
    selectedForms: [], logicBinding: null, task: {
      graphName, nodeCount: 5, relationshipCount: 0, outputGraphName: null, stages: ['pipeline::GraphFrameCompute'], outputs: ['graphframe.compute.result'],
      gdsl: { version: 1, componentCount: 1, components: [
        { index: 0, component: 'analytics.sml', mode: 'stream', intension: 'analytic', requires: [] },
      ] },
      modelReview: review,
    },
  };
  const values = [2, 1, 1, 1, 1];
  const partners = [1, 0, 0, 0, 0];
  const stage = {
    analysis: 'metaframe.sml.stage', artifactIds: ['metaframe.sml.stage'], frame: 'MetaFrame',
    input: null, rowCount: 5, facts: { mode: 'Fit', admitted: 1, refused: 0 },
    result: {
      order: ['partners'], admitted: ['partners'], links: [], refusals: [], truncated: false,
      columns: [{ name: 'value', values }, { name: 'partners', values: partners }],
    },
  };
  const evaluate = vi.fn(() => ({ ok: true as const, output: { graphName, proof: { programForm: {
    run_report: { linkedFormId, terminalDisposition: 'succeeded' },
    task_job_receipt: { jobId: 'job', succeeded: true, pipelineOutputs: [{ component: 'analytics.sml', rows: stage }] },
  } } } }));
  const kernel = mockFormKernel('test', { preview: { ok: true, output: preview }, evaluate });
  const run = async () => {
    const records = suppliers.store.initial.slice(0, 3);
    findMany.mockResolvedValueOnce(records).mockResolvedValueOnce(records);
    const result = await studioApi({ kernel }).supplierDashboard.overview({ by: 'state', experiment: 'locations' });
    expect(result.comparison?.state).toMatchObject({ same: 1, total: 3 });
    return result.comparison?.check;
  };
  expect(await run()).toMatchObject({ ok: true, proposal: { values }, partners });
  partners[0] = 2;
  expect(await run()).toMatchObject({ ok: false, reason: expect.stringContaining('disagree') });
  review.order = ['different'];
  expect(await run()).toMatchObject({ ok: false, reason: expect.stringContaining('changed') });
  expect(evaluate).toHaveBeenCalledTimes(2);
});
