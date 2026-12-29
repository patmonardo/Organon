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
    const theory = '/schemas/LogicFrame/logic/theory';
    expect(reader.inspect(theory)?.selected.optional).toBe(false);
    expect(reader.inspect(theory)?.fields.map(f => f.field)).toEqual(['id', 'logic_id', 'formula_count']);
    expect(reader.component(theory, 'data')).toEqual({ state: 'absent' });
    const roots = reader.schemas.filter(s => s.specRoot);
    expect(roots.map(s => s.name)).toEqual(['model_spec', 'plan_spec', 'corpus_spec', 'logic_spec']);
    expect(roots.every(s => s.optional === false)).toBe(true);
    const structures = '/schemas/LogicFrame/language/structures';
    const saved = reader.component(path, 'data', page.limit);
    if (saved.state !== 'data') throw new Error('Missing Directory nodes');
    const nodes = [...page.rows, ...saved.rows];
    expect(nodes).toHaveLength(page.total);
    expect(nodes.some(([id]) => id === '/schemas/LogicFrame/language')).toBe(true);
    expect(nodes.some(([id]) => id === structures)).toBe(false);
    const view = typeSystemView(reader, new URL(structures, 'http://localhost'));
    const navigation = renderToStaticMarkup(view.navigation);
    expect(navigation).toContain('href="' + structures + '"');
    for (const root of roots) expect(navigation).toContain('href="' + root.path + '"');
    expect(renderToStaticMarkup(view.body)).toContain('Live Rust declaration');
    expect(reader.inspect(structures)?.selected).toMatchObject({ open: false, optional: true });
    expect(reader.inspect(structures)?.fields.map(f => f.field))
      .toEqual(['id', 'model', 'feature', 'stage_end', 'data_type']);
    expect(reader.component(structures, 'data')).toEqual({ state: 'absent' });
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
      expect(openRustDirectory(dir).component('/schemas/MetaFrame/model/model_spec', 'data')).toEqual({ state: 'absent' });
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
      const table = read('model/model_spec');
      expect(table.columns.map(c => c.name)).toEqual(['id', 'plan_id', 'kind', 'input', 'output', 'description', 'has_schema']);
      expect(table.total).toBe(3);
      const models = typeSystemView(reader, new URL('/models', 'http://localhost'));
      expect(renderToStaticMarkup(models.body)).toContain('data-table="model_spec"');
      const logic = '/schemas/LogicFrame/logic/';
      const logicId = 'logic:over_corpus:directory.oculus';
      const theoryId = logicId + '/theory';
      expect(reader.component(logic + 'logic_spec', 'data')).toMatchObject({
        rows: [[logicId, 'over_corpus', 'directory.oculus', expect.any(String)]],
      });
      expect(reader.component(logic + 'theory', 'data')).toMatchObject({
        rows: [[theoryId, logicId, '0']],
      });
      expect(reader.component(logic + 'theory', 'object')).toMatchObject({
        facts: { logic_id: logicId, theory_id: theoryId, formulas: 0 },
      });
      expect(reader.component(logic + 'formulas', 'data')).toMatchObject({
        columns: ['theory_id', 'position', 'kind', 'text', 'source'].map(name => ({ name })),
        rows: [],
      });
      const ids = ['/schemas/Schema', '/schemas/Field', '/schemas/Directory'];
      expect(table.rows.map(row => row[0])).toEqual(ids);
      expect(read('model/model_spec', 1).rows).toEqual(table.rows.slice(1));
      const attributes = read('model/form_attributes');
      expect(attributes.columns[0].name).toBe('model_id');
      expect(attributes.rows).toContainEqual(['/schemas/Schema', 'form', 'atoms', 'object']);
      expect(attributes.rows).toContainEqual(['/schemas/Field', 'position', 'number', null]);
      const links = read('model/model_features');
      const features = read('feature/features');
      const plans = read('plan/plan_spec');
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
        const detail = typeSystemView(reader, new URL(id, 'http://localhost'));
        const html = renderToStaticMarkup(detail.body);
        const spec = html.split('<h2 id="model-spec">Saved ModelSpec</h2>')[1]?.split('</dl>')[0];
        for (const key of ['id', 'kind', 'input', 'output', 'description']) {
          const value = table.rows[i][table.columns.findIndex(c => c.name === key)];
          expect(spec).toContain('<dt>' + key + '</dt>');
          expect(spec).toContain(value);
        }
        expect(spec).not.toContain(planId);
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
      for (const [path, total] of [
        ['corpus/documents', 9], ['corpus/corpus_spec', 1],
        ['language/modules', 4], ['language/structures', 1], ['language/structure_nodes', 2],
        ['language/structure_edges', 1], ['language/structure_values', 9],
        ['language/module_structures', 1], ['logic/admitted', 4],
      ]) {
        expect(reader.component('/schemas/LogicFrame/' + path, 'data')).toMatchObject({ total });
      }
      const language = '/schemas/LogicFrame/language/';
      const structure = reader.component(language + 'structures', 'data');
      if (structure.state !== 'data') throw new Error('Missing Structure');
      expect(reader.component(language + 'module_structures', 'data')).toMatchObject({
        rows: [['Oculus.language_driver', structure.rows[0][0]]],
      });
      const view = typeSystemView(reader, new URL(language + 'modules?view=data', 'http://localhost'));
      expect(renderToStaticMarkup(view.body)).toContain('href="' + language + 'structures?view=data"');
      expect(snapshot()).toEqual(before);
      expect(readdirSync(join(dir, '.frame/history')).filter(f => f.endsWith('.instance.parquet'))).toEqual([]);
      for (const root of reader.schemas.filter(s => s.specRoot)) {
        const [, , frame, component] = root.path.split('/');
        const level = frame === 'MetaFrame' ? 'mf' : 'lf';
        rmSync(join(dir, '.frame', level, component, 'base.' + root.name + '.parquet'));
        expect(reader.inspect(root.path)?.selected.optional).toBe(false);
        expect(() => reader.component(root.path, 'object')).toThrow(/missing/);
      }
      expect(() => reader.model('/schemas/Field')).toThrow(/missing/);
      expect(() => reader.model('/schemas/Schema')).toThrow(/missing/);
      expect(read('feature/features').total).toBe(6);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  }, 20000);
