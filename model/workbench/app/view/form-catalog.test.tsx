// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { formCatalog } from '@controller/form-catalog';
import { formCatalogSchema } from '@data/schema/form-catalog';
import { FormCatalogModel } from '@model/form-catalog';
import { FormCatalogView } from './form-catalog';

const rank = {
  type: 'operation', name: 'pagerank', operator: 'algo.pagerank', kind: 'algorithm',
  intension: null, modes: ['stream', 'mutate'], defaults: { maxIterations: 20 },
};
const data = {
  version: 1, entries: [
    rank,
    { type: 'component', frame: 'MetaFrame', name: 'model', tables: [
      { name: 'structure_nodes', open: false, optional: false, columns: [['sort', 'str']] },
    ], objectIndex: null },
    { type: 'model', name: 'model', family: 'node_classification' },
    { type: 'recipe', name: 'model', family: 'node_classification' },
    { type: 'dataset', name: 'model', format: 'Parquet', columnCount: 7 },
    { type: 'graph', name: 'model', nodeCount: 9, relationshipCount: 14 },
  ],
};
const click = (name: RegExp) => fireEvent.click(screen.getByRole('button', { name }));

afterEach(() => {
  cleanup();
  vi.unstubAllEnvs();
  vi.unstubAllGlobals();
});

it('reads one scoped catalog and searches Config and Frame declarations', async () => {
  const calls: unknown[] = [];
  const model = new FormCatalogModel({ name: 'test', async run({ input }) {
    calls.push(input);
    return { ok: true, output: data };
  } });
  render(<FormCatalogView entries={(await model.inspect()).entries} source="live" purposes={{ pagerank: 'Rank nodes' }} />);
  expect(calls).toEqual([expect.objectContaining({
    facade: 'form_eval', op: 'catalog', user: expect.any(Object), databaseId: expect.any(String),
  })]);
  expect(screen.getByText('20')).toBeTruthy();
  expect(screen.getByText('Open in Automation').getAttribute('href')).toBe('/automation?algorithm=pagerank');
  expect(screen.getByText('Shell manual').getAttribute('href')).toBe('/doctrine/shell?component=pagerank');
  const search = screen.getByRole('searchbox');
  fireEvent.change(search, { target: { value: 'maxiterations' } });
  expect(screen.getByText('algo.pagerank')).toBeTruthy();
  fireEvent.change(search, { target: { value: 'structure_nodes' } });
  expect(screen.getByText('sort')).toBeTruthy();
  click(/Clear search/);
  click(/Resources 4/);
  click(/model Dataset/);
  expect(screen.getByText('Parquet')).toBeTruthy();
  expect(screen.getByText(/7 columns/)).toBeTruthy();
  click(/model Trained Model/);
  expect(screen.getByText('modelName')).toBeTruthy();
  click(/model Training recipe/);
  expect(screen.getByText('pipeline')).toBeTruthy();
  click(/model GraphStore/);
  expect(screen.getByText(/9 nodes · 14 relationships/)).toBeTruthy();
  fireEvent.change(search, { target: { value: 'missing' } });
  click(/Clear filters/);
  expect(screen.getByText('6 of 6')).toBeTruthy();
  expect(calls).toHaveLength(1);
});

it('rejects duplicate identities and incompatible Form operators', () => {
  for (const entries of [[rank, rank], [{ ...rank, operator: 'algo.wcc' }]]) {
    expect(formCatalogSchema.safeParse({ version: 1, entries }).success).toBe(false);
  }
});

it('keeps the recording distinct from a connected Kernel and restricts the live request to local hosts', async () => {
  vi.stubEnv('ORGANON_APP_TOKEN', 'local-only');
  const fetch = vi.fn().mockRejectedValue(new Error('offline'));
  vi.stubGlobal('fetch', fetch);
  expect((await formCatalog('example.org')).source).toBe('offline');
  expect(fetch).not.toHaveBeenCalled();
  const props = await formCatalog('localhost:3000');
  expect(fetch).toHaveBeenCalledTimes(1);
  expect(props.source).toBe('unavailable');
  render(<FormCatalogView {...props} />);
  expect(screen.getByText('Recorded Shell')).toBeTruthy();
  expect(screen.queryByText('Kernel connected')).toBeNull();
  expect(screen.queryByText('Resources')).toBeNull();
  expect(screen.queryByText('Config defaults')).toBeNull();
});

it('distinguishes a saved Dataset name from its file and keeps the live Catalog visible on manifest errors', () => {
  const { entries } = formCatalogSchema.parse({ version: 1, entries: [
    { type: 'dataset', name: 'samples', format: 'Parquet', columnCount: 2, fileStatus: 'missing' }, rank,
  ] });
  const { rerender } = render(<FormCatalogView entries={entries} datasetSource="saved" source="live" purposes={{}} />);
  expect(screen.getByText(/saved Collections manifest/)).toBeTruthy();
  expect(screen.getByText(/data file is missing/)).toBeTruthy();
  rerender(<FormCatalogView entries={entries.slice(1)} datasetSource="unavailable" source="live" purposes={{}} />);
  expect(screen.getByText(/counts exclude Datasets/)).toBeTruthy();
  expect(screen.getByText('Kernel connected')).toBeTruthy();
  expect(screen.getByText('algo.pagerank')).toBeTruthy();
});

it('opens a historical snapshot without offering live execution or falling back to a recording', async () => {
  vi.stubEnv('ORGANON_APP_TOKEN', 'local-only');
  const record = { username: 'astra', databaseId: 'study', savedAt: '2026-12-21T10:00:00Z', catalog: data };
  const reply = (value: typeof record | null) => Response.json({ ok: true, op: 'savedCatalog', data: { record: value } });
  const fetch = vi.fn().mockResolvedValueOnce(reply(record)).mockResolvedValueOnce(reply(null)).mockRejectedValueOnce(new Error('offline'));
  vi.stubGlobal('fetch', fetch);
  const read = () => formCatalog('localhost:3000', true);
  const { rerender } = render(<FormCatalogView {...await read()} />);
  expect(fetch).toHaveBeenCalledWith(expect.stringMatching(/form_eval\/savedCatalog$/), expect.objectContaining({ method: 'POST' }));
  expect(screen.getByText('Saved snapshot')).toBeTruthy();
  expect(screen.getByText(record.savedAt)).toBeTruthy();
  expect(screen.queryByText('Open in Automation')).toBeNull();
  click(/Resources 4/);
  click(/model GraphStore/);
  expect(screen.getByText(/relationships at capture/)).toBeTruthy();
  rerender(<FormCatalogView {...await read()} />);
  expect(screen.getByText(/No snapshot has been saved/)).toBeTruthy();
  rerender(<FormCatalogView {...await read()} />);
  expect(screen.getByText(/snapshot is unavailable/)).toBeTruthy();
  expect(screen.queryByText('Recorded Shell')).toBeNull();
  expect(fetch).toHaveBeenCalledTimes(3);
});
