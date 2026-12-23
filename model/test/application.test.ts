import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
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

it('scaffolds an Application before the first Component is installed', () => {
  const empty = { id: 'studio', name: 'Studio', components: [] };
  generateApplication(empty, root);
  const home = read('app/page.tsx');
  expect(home).toContain('No components installed.');
  expect(read('app/components.ts')).toContain('components: []');
  expect(existsSync(join(root, 'app/(controller)'))).toBe(false);
  installComponents({ ...empty, components: [relation] }, root);
  expect(read('app/page.tsx')).toBe(home);
  expect(read('app/components.ts')).toContain(relation.route);
});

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
  expect(() => build([record, record])).toThrow(/Duplicate Component id/);
  expect(() => build([record, { ...relation, route: record.route }])).toThrow(/Overlapping/);
  expect(() => build([{ ...relation, id: '../unsafe' }])).toThrow();
  expect(() => build([{ ...record, view: { ...record.view, primary: 'missing' } }])).toThrow(/Unknown primary/);
  expect(() => build([{ ...record, store: { ...record.store, initial: [record.store.initial[0], record.store.initial[0]] } }])).toThrow(/Duplicate/);
  expect(readdirSync(root)).toEqual([]);
});

it('installs, relocates and removes a specialized Plugin while preserving authored sources', () => {
  const samples = { id: 'studio', name: 'Studio', components: [] };
  const plugin = { kind: 'specialized' as const, id: 'study', name: 'Study', route: '/study', section: 'Workspace' };
  const installed = { ...samples, components: [plugin] };
  expect(() => generateApplication(installed, root)).toThrow(/specialized Plugins/);
  expect(readdirSync(root)).toEqual([]);
  generateApplication(samples, root);
  const before = read('app/components.ts');
  const model = 'app/model/study.ts';
  const graphic = 'app/graphics/study/index.tsx';
  expect(() => installComponents(installed, root)).toThrow(/model\/study/);
  mkdirSync(join(root, 'app/model'));
  writeFileSync(join(root, model), 'export const load = async () => ({ count: 42 });');
  expect(() => installComponents(installed, root)).toThrow(/graphics\/study/);
  expect(read('app/components.ts')).toBe(before);
  mkdirSync(join(root, 'app/graphics/study'), { recursive: true });
  mkdirSync(join(root, 'app/view'));
  writeFileSync(join(root, graphic), 'export default function Study() { return null; }');
  const oldView = join(root, 'app/view/study.tsx');
  writeFileSync(oldView, '// legacy View');
  expect(() => installComponents(installed, root)).toThrow(/Conflicting Plugin/);
  expect(read('app/components.ts')).toBe(before);
  rmSync(oldView);

  installComponents(installed, root);
  expect(read('app/components.ts')).toContain('section: "Workspace"');
  expect(read('app/controller/study.ts')).toContain('View(await load(request))');
  expect(read('app/view/study.ts')).toContain("from '@/graphics/study'");
  expect(read('app/(controller)/study/page.ts')).toContain("from '@/controller/study'");
  expect(installComponents(installed, root, true)).toEqual([]);
  const moved = { ...samples, components: [{ ...plugin, route: '/library' }] };
  installComponents(moved, root);
  expect(existsSync(join(root, 'app/(controller)/study/page.ts'))).toBe(false);
  expect(read('app/(controller)/library/page.ts')).toContain('render({ host');
  expect(read('app/view/study.ts')).toContain('route: "/library"');
  expect(read('app/components.ts')).toContain('href: "/library"');

  installComponents(samples, root);
  expect(read('app/components.ts')).toBe(before);
  expect(existsSync(join(root, 'app/(controller)/library/page.ts'))).toBe(false);
  expect(existsSync(join(root, 'app/controller/study.ts'))).toBe(false);
  expect(existsSync(join(root, 'app/view/study.ts'))).toBe(false);
  expect(read(model)).toContain('count: 42');
  expect(read(graphic)).toContain('function Study');
});

it('regenerates a Plugin page without taking ownership of its Controller', () => {
  const empty = { id: 'studio', name: 'Studio', components: [] };
  const plugin = {
    kind: 'specialized' as const, id: 'study', name: 'Study', route: '/study', controller: 'StudyController',
  };
  const installed = { ...empty, components: [plugin] };
  generateApplication(empty, root);
  for (const dir of ['model', 'graphics/study', 'controller']) {
    mkdirSync(join(root, 'app', dir), { recursive: true });
  }
  writeFileSync(join(root, 'app/model/study.ts'), 'export const data = [];');
  writeFileSync(join(root, 'app/graphics/study/index.tsx'), 'export default function Study() { return null; }');
  const path = 'app/controller/study.ts';
  expect(() => installComponents(installed, root)).toThrow(/controller\/study/);
  writeFileSync(join(root, path), 'export class StudyController {}');
  installComponents(installed, root);
  const edit = 'export class StudyController { static display() { return null; } }';
  writeFileSync(join(root, path), edit);
  installComponents({ ...empty, components: [{ ...plugin, route: '/lesson' }] }, root);
  expect(read('app/(controller)/lesson/page.ts')).toContain('return StudyController.display(');
  expect(read('app/view/study.ts')).toContain('export class StudyView');
  expect(read(path)).toBe(edit);
  installComponents(empty, root);
  expect(read(path)).toBe(edit);
});
