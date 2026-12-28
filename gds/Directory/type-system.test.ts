import { existsSync, mkdtempSync, readdirSync, rmSync, statSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { addonPath, openRustDirectory } from './rust-directory.js';
import { renderToStaticMarkup } from 'react-dom/server';
import { typeSystemView } from './view.js';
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
    expect(reader.model('/schemas/Schema').object).toBeNull();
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
    const documents = '/schemas/LogicFrame/corpus/documents';
    expect(reader.component(documents, 'schema')).toEqual({ state: 'absent' });
    const html = renderToStaticMarkup(typeSystemView(reader, new URL(documents, 'http://localhost')).body);
    expect(html).toContain('<code>source</code>');
    expect(html).not.toContain('Additional saved column');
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
  'reads shared Model, Feature and Plan tables without writing a stage', () => {
    const dir = mkdtempSync(join(tmpdir(), 'type-system-'));
    const snapshot = () => readdirSync(dir, { recursive: true, encoding: 'utf8' }).sort()
      .map(file => [file, statSync(join(dir, file)).mtimeMs]);
    try {
      execFileSync(writer, [dir]);
      expect(openRustDirectory(dir).component('/schemas/MetaFrame/model/model', 'data')).toEqual({ state: 'absent' });
      execFileSync(populate, [dir]);
      const before = snapshot();
      execFileSync(populate, [dir]);
      const reader = openRustDirectory(dir);
      const read = (path: string, offset = 0) => {
        const result = reader.component('/schemas/MetaFrame/' + path, 'data', offset);
        if (result.state !== 'data') throw new Error('Missing ' + path);
        return result;
      };
      for (const name of ['model', 'feature', 'plan']) {
        const files = readdirSync(join(dir, '.frame/mf', name), { withFileTypes: true });
        expect(files.every(f => f.isFile() && f.name.startsWith('base.'))).toBe(true);
      }
      const table = read('model/model');
      expect(table.columns.map(c => c.name)).toEqual(['id', 'plan_id', 'kind', 'input', 'output', 'description', 'has_schema']);
      expect(table.total).toBe(3);
      const ids = ['/schemas/Schema', '/schemas/Field', '/schemas/Directory'];
      expect(table.rows.map(row => row[0])).toEqual(ids);
      expect(read('model/model', 1).rows).toEqual(table.rows.slice(1));
      const attributes = read('model/form_attributes');
      expect(attributes.columns[0].name).toBe('model_id');
      expect(attributes.rows).toContainEqual(['/schemas/Schema', 'form', 'atoms', 'object']);
      expect(attributes.rows).toContainEqual(['/schemas/Field', 'position', 'number', null]);
      const links = read('model/model_features');
      const features = read('feature/features');
      const plans = read('plan/plan');
      const steps = read('plan/steps');
      expect(links.total).toBe(6);
      expect(features.total).toBe(6);
      expect(plans.total).toBe(3);
      expect(steps.total).toBe(6);
      for (const [i, feature] of ['is_table', 'is_first_field', 'is_frame'].entries()) {
        const id = ids[i];
        const planId = table.rows[i][1];
        const seeded = id !== '/schemas/Directory';
        expect(reader.model(id).object).toMatchObject({
          id, planId, seedFeature: seeded ? feature : null, seedForce: seeded ? 'focus' : null,
        });
        expect(links.rows).toContainEqual([id, feature, seeded ? 'seed' : 'uses', seeded ? 'focus' : null]);
        expect(features.rows).toContainEqual(expect.arrayContaining([feature, 'admitted']));
        expect(plans.rows).toContainEqual([planId, planId]);
        expect(steps.rows.filter(row => row[0] === planId)).toEqual([
          [planId, '0', 'select_where', feature], [planId, '1', 'project', null],
        ]);
      }
      const nodes = read('feature/featstruct_nodes');
      expect(nodes.columns[0].name).toBe('featstruct_id');
      expect(new Set(nodes.rows.map(row => row[0]))).toEqual(new Set(['is_table', 'is_first_field']));
      expect(read('feature/featstruct_edges').total).toBe(2);
      expect(reader.component('/schemas/MetaFrame/model/form_attributes', 'object')).toMatchObject({ facts: { model_ids: ids } });
      expect(reader.model('/schemas/Schema', '[form=object]').object).toMatchObject({ seed: '[form=object]', seedForce: 'focus', check: { grounds: [] } });
      expect(reader.model('/schemas/Schema', '[form=bogus]').object?.check).toMatchObject({ grounds: [expect.stringContaining('bogus')] });
      expect(reader.model('/schemas/Schema', '[bad').object?.check).toMatchObject({ error: expect.any(String) });
      expect(reader.model('/schemas/Field', '[position=0]').object?.check).toMatchObject({ grounds: [] });
      expect(reader.model('/schemas/Field', '[position=bad]').object?.check).toMatchObject({ grounds: [expect.stringContaining('position')] });
      expect(reader.model('Field').object).toBeNull();
      const documents = '/schemas/LogicFrame/corpus/documents';
      const schema = reader.component(documents, 'schema');
      expect(schema).toEqual({
        state: 'schema', component: 'corpus', table: 'documents',
        columns: [{ name: 'fileid', dtype: 'str' }, { name: 'source', dtype: 'str' }],
      });
      const html = renderToStaticMarkup(typeSystemView(reader, new URL(documents, 'http://localhost')).body);
      expect(html).toMatch(/Declared field.*<code>source<\/code>.*Additional saved column.*<code>fileid<\/code>/);
      for (const [path, total] of [['corpus/documents', 9], ['language/modules', 3], ['logic/admitted', 3]]) {
        expect(reader.component('/schemas/LogicFrame/' + path, 'data')).toMatchObject({ total });
      }
      expect(snapshot()).toEqual(before);
      expect(readdirSync(join(dir, '.frame/history')).filter(f => f.endsWith('.instance.parquet'))).toEqual([]);
      rmSync(join(dir, '.frame/mf/model/base.model.parquet'));
      expect(() => reader.model('/schemas/Field')).toThrow(/missing/);
      expect(() => reader.model('/schemas/Schema')).toThrow(/missing/);
      expect(read('feature/features').total).toBe(6);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  }, 20000);
