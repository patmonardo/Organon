import { existsSync, mkdtempSync, readdirSync, rmSync, statSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { addonPath, openRustDirectory } from '../examples/type-system/rust-directory';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';
const writer = fileURLToPath(new URL('../../target/debug/examples/dataset_directory', import.meta.url));
it.skipIf(!existsSync(writer) || !existsSync(addonPath))('reads a Rust-written BaseFrame without creating or changing the Dataset', () => {
  const dir = mkdtempSync(join(tmpdir(), 'type-system-'));
  const folder = join(dir, 'Directory');
  try {
    expect(() => openRustDirectory(folder)).toThrow(/missing/);
    expect(existsSync(folder)).toBe(false);
    execFileSync(writer, [folder]);
    const listing = () => readdirSync(folder, { recursive: true, encoding: 'utf8' }).sort()
      .map(file => [file, statSync(join(folder, file)).mtimeMs]);
    const before = listing();
    expect(existsSync(join(folder, '.frame/bf/node/base.properties.parquet'))).toBe(true);
    expect(readdirSync(join(folder, '.frame/history')).filter(f => f.endsWith('.instance.parquet'))).toEqual([]);
    const reader = openRustDirectory(folder);
    expect(reader.model().object).toBeNull();
    const path = '/schemas/BaseFrame/node/properties';
    const page = reader.component(path, 'data');
    expect(page).toMatchObject({ state: 'data', offset: 0, limit: 20 });
    if (page.state !== 'data') throw new Error('Expected saved rows');
    expect(page.rows).toHaveLength(20);
    expect(page.columns.map(c => c.name)).toEqual(['id', 'label', 'name', 'form', 'position']);
    expect(reader.component(path, 'data', 1)).toMatchObject({ rows: [...page.rows.slice(1), expect.any(Array)] });
    expect(reader.component(path, 'data', page.total)).toMatchObject({ rows: [] });
    expect(reader.component(path, 'object')).toMatchObject({ state: 'object', facts: { rows: page.total } });
    expect(reader.component('/schemas/BaseFrame/path/steps', 'data')).toEqual({ state: 'omitted' });
    expect(reader.component('/schemas/BaseFrame/path/plan', 'data')).toMatchObject({ rows: [[expect.stringMatching(/^\d+ bytes$/)]] });
    expect(reader.component('/schemas/MetaFrame/feature/features', 'data')).toEqual({ state: 'absent' });
    expect(reader.component('/schemas/LogicFrame/logic/proofs', 'object')).toEqual({ state: 'absent' });
    expect(() => reader.component('/schemas/Schema', 'data')).toThrow();
    expect(() => reader.component('/schemas/BaseFrame/node/../link', 'data')).toThrow();
    expect(() => reader.component(path, 'data', -1)).toThrow();
    expect(reader.inspect('/schemas/Schema')?.fields.map(f => f.field)).toEqual(['id', 'name', 'form']);
    expect(reader.inspect('/schemas/BaseFrame/link/properties')?.fields.map(f => f.field))
      .toEqual(['id', 'source', 'target']);
    expect(reader.inspect('/schemas/BaseFrame/node/properties')?.fields).toEqual([]);
    expect(reader.inspect('/schemas/absent')).toBeUndefined();
    const reopened = openRustDirectory(folder);
    expect(reopened.schemas).toEqual(reader.schemas);
    for (const { path } of reopened.schemas) {
      expect(reopened.inspect(path)?.selected.path).toBe(path);
    }
    expect(listing()).toEqual(before);
    const missing = join(folder, '.frame/bf/node/base.properties.parquet');
    rmSync(missing);
    expect(() => openRustDirectory(folder)).toThrow(/missing/);
    expect(existsSync(missing)).toBe(false);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

const populate = fileURLToPath(new URL('../../target/debug/directory_populate', import.meta.url));
it.skipIf(![writer, populate, addonPath].every(file => existsSync(file)))(
  'reads the three Model records and each Model’s own Features and Plan without writing a stage', () => {
    const dir = mkdtempSync(join(tmpdir(), 'type-system-'));
    const snapshot = () => readdirSync(dir, { recursive: true, encoding: 'utf8' }).sort()
      .map(file => [file, statSync(join(dir, file)).mtimeMs]);
    try {
      execFileSync(writer, [dir]);
      expect(openRustDirectory(dir).modelTable()).toEqual({ state: 'absent' });
      execFileSync(populate, [dir]);
      const before = snapshot();
      execFileSync(populate, [dir]);
      const reader = openRustDirectory(dir);
      const table = reader.modelTable();
      if (table.state !== 'data') throw new Error('Missing Model data');
      expect(table.columns.map(c => c.name)).toEqual(['id', 'kind', 'input', 'output', 'description', 'has_schema', 'seed_force']);
      expect(table.total).toBe(3);
      expect(table.rows.map(row => row[0])).toEqual(['/schemas/Schema', '/schemas/Directory', '/schemas/Field']);
      for (const [key, feature, count] of [[undefined, 'is_table', 4], ['Field', 'is_first_field', 1], ['Directory', 'is_frame', 1]] as const) {
        const id = '/schemas/' + (key ?? 'Schema');
        const read = (path: string) => reader.component('/schemas/MetaFrame/' + path, 'data', 0, key);
        expect(reader.model(undefined, key).object?.id).toBe(id);
        expect(read('model/model')).toMatchObject({ total: 1, rows: [table.rows.find(row => row[0] === id)] });
        expect(read('feature/features')).toMatchObject({ total: count, rows: expect.arrayContaining([expect.arrayContaining([feature, 'admitted'])]) });
        expect(read('plan/steps')).toMatchObject({ rows: [['0', 'select_where', feature], ['1', 'project', null]] });
      }
      const attributes = '/schemas/MetaFrame/model/form_attributes';
      expect(reader.component(attributes, 'data')).toMatchObject({ rows: expect.arrayContaining([['form', 'atoms', 'object']]) });
      expect(reader.component(attributes, 'object')).toMatchObject({ facts: { model_id: '/schemas/Schema' } });
      expect(reader.model('[form=object]').object).toMatchObject({ seed: '[form=object]', seedForce: 'focus', check: { grounds: [] } });
      expect(reader.model('[form=bogus]').object?.check).toMatchObject({ grounds: [expect.stringContaining('bogus')] });
      expect(reader.model('[bad').object?.check).toMatchObject({ error: expect.any(String) });
      expect(reader.model('[position=0]', 'Field').object?.check).toMatchObject({ grounds: [] });
      expect(reader.model('[position=bad]', 'Field').object?.check).toMatchObject({ grounds: [expect.stringContaining('position')] });
      expect(() => reader.model(undefined, '../Field')).toThrow(/invalid Model key/);
      for (const [path, total] of [['corpus/documents', 9], ['language/modules', 3], ['logic/admitted', 3]]) {
        expect(reader.component('/schemas/LogicFrame/' + path, 'data')).toMatchObject({ total });
      }
      expect(snapshot()).toEqual(before);
      expect(readdirSync(join(dir, '.frame/history')).filter(f => f.endsWith('.instance.parquet'))).toEqual([]);
      rmSync(join(dir, '.frame/mf/model/Field/base.model.parquet'));
      expect(() => reader.model(undefined, 'Field')).toThrow(/missing/);
      expect(() => reader.modelTable()).toThrow(/missing/);
      expect(reader.model().object?.id).toBe('/schemas/Schema');
      expect(reader.component('/schemas/MetaFrame/feature/features', 'data', 0, 'Field')).toMatchObject({ total: 1 });
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  }, 20000);
