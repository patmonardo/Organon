import { existsSync } from 'node:fs';
import { resolve } from 'node:path';
import { expect, it, vi } from 'vitest';
import { readHubCorpus, type CorpusQuery } from '../examples/studio/app/data/directory/hub-corpus';
import { studioApi } from '../examples/studio/app/server/plugin-api';

const cli = resolve('../target/debug/tsjson_cli');
const root = resolve('examples/studio');
const api = studioApi({ host: 'localhost' });
const all: CorpusQuery = { word: 'Hegel', fields: ['titles', 'variants', 'headings', 'citations'], english: false, page: 0 };

it('requires a single word and at least one distinct field', async () => {
  await expect(readHubCorpus(api, { ...all, word: 'logic and language' })).rejects.toThrow(/whole word/);
  await expect(readHubCorpus(api, { ...all, fields: [] })).rejects.toThrow();
  await expect(readHubCorpus(api, { ...all, fields: ['titles', 'titles'] })).rejects.toThrow();
});

it.skipIf(!existsSync(cli))('traces Kernel word spans to original fields and counts distinct Hubs separately', async () => {
  const cwd = vi.spyOn(process, 'cwd').mockReturnValue(root);
  vi.stubEnv('ORGANON_TSJSON_CLI', cli);
  try {
    const page = await readHubCorpus(api, all);
    expect(page).toMatchObject({ documents: 72565, matches: 3, hubs: 2 });
    expect(page.rows.map(r => [r.id, r.field, r.match])).toEqual([
      ['n187579', 'titles', 'Hegel'], ['n187579', 'headings', 'Hegel'], ['n316074', 'citations', 'Hegel'],
    ]);
    expect(page.rows[0].before).toContain('Filosofía');
    expect(Buffer.byteLength(page.rows[0].before)).toBe(page.rows[0].start);
    const math = await readHubCorpus(api, { ...all, word: 'mathematics' });
    expect(math).toMatchObject({ matches: 28, hubs: 13 });
    expect(math.rows).toHaveLength(6);
    const headings = await readHubCorpus(api, { ...all, fields: ['headings'], word: 'MATHEMATICS' });
    expect(headings.matches).toBe(10);
    const next = await readHubCorpus(api, { ...all, word: 'mathematics', page: 4 });
    expect(next.rows).toHaveLength(4);
    const english = await readHubCorpus(api, { ...all, fields: ['titles'], english: true });
    expect(english.documents).toBe(1616);
    const [word, count] = english.frequent[0];
    expect((await readHubCorpus(api, { ...english.query, word })).matches).toBe(count);
  } finally {
    cwd.mockRestore();
    vi.unstubAllEnvs();
  }
}, 40000);
