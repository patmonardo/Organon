import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { afterEach, beforeEach, expect, it } from 'vitest';
import { generateApplication, installComponents } from '../src/generator/application/idea';
import { workbench } from '../workbench/idea';

let root: string;
beforeEach(() => { root = mkdtempSync(join(tmpdir(), 'organon-application-')); });
afterEach(() => rmSync(root, { recursive: true, force: true }));
const read = (file: string) => readFileSync(join(root, file), 'utf8');
const [record, relation] = workbench.components;

it('scaffolds once and emits MVC source consumed by the installed Workbench', () => {
  const files = generateApplication(workbench, root);
  expect(JSON.parse(read('package.json')).name).toBe('workbench');
  expect(read('app/layout.tsx')).toContain('application.components.map');
  expect(files).toContain('app/(controller)/samples/suppliers/[[...path]]/page.ts');
  expect(read('app/model/suppliers.ts')).toContain('email: string;');
  expect(read('app/graphics/relation-study.tsx')).toContain('<Figures ');
  expect(read('app/controller/suppliers.ts')).toContain('recordController(model, View)');
  expect(read('app/view/suppliers.ts')).toContain('createElement(RecordPage');
  expect(() => generateApplication(workbench, root)).toThrow(/empty directory/);
  expect(installComponents(workbench, root)).toEqual([]);
  expect(installComponents(workbench, join(__dirname, '../workbench'), true)).toEqual([]);
});

it('updates the actual JSX and routes, preserving the shell and unrelated source', () => {
  generateApplication(workbench, root);
  writeFileSync(join(root, 'app/layout.tsx'), '// my layout');
  const updated = { ...workbench, components: [{ ...relation, route: '/study', sections: ['Witnesses', 'Experiment'] as ('Witnesses' | 'Experiment')[] }] };
  expect(() => installComponents(updated, root, true)).toThrow(/Stale/);
  expect(read('app/graphics/relation-study.tsx')).toContain('<Figures ');
  installComponents(updated, root);
  const jsx = read('app/graphics/relation-study.tsx');
  expect(jsx).not.toContain('Figures');
  expect(jsx.indexOf('<Witnesses ')).toBeLessThan(jsx.indexOf('<Experiment '));
  expect(read('app/(controller)/study/page.ts')).toContain('@/controller/relation-study');
  expect(existsSync(join(root, 'app/(controller)/samples/graphics/page.ts'))).toBe(false);
  expect(existsSync(join(root, 'app/model/suppliers.ts'))).toBe(false);
  expect(read('app/layout.tsx')).toBe('// my layout');
});

it('preserves hand edits before writing any other changes', () => {
  generateApplication(workbench, root);
  const before = read('app/components.ts');
  writeFileSync(join(root, 'app/model/suppliers.ts'), '// edited');
  expect(() => installComponents({ ...workbench, name: 'Revision' }, root)).toThrow(/edited source/);
  expect(read('app/model/suppliers.ts')).toBe('// edited');
  expect(read('app/components.ts')).toBe(before);
});

it('checks names, paths, Features and seed rows before scaffolding', () => {
  const build = (components: typeof workbench.components) => generateApplication({ ...workbench, components }, root);
  expect(() => build([])).toThrow();
  expect(() => build([record, record])).toThrow(/Duplicate Component id/);
  expect(() => build([record, { ...relation, route: record.route }])).toThrow(/Overlapping/);
  expect(() => build([{ ...relation, id: '../unsafe' }])).toThrow();
  expect(() => build([{ ...record, view: { ...record.view, primary: 'missing' } }])).toThrow(/Unknown primary/);
  expect(() => build([{ ...record, store: { ...record.store, initial: [record.store.initial[0], record.store.initial[0]] } }])).toThrow(/Duplicate/);
  expect(readdirSync(root)).toEqual([]);
});
