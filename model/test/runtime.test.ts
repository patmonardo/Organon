import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { renderToStaticMarkup } from 'react-dom/server';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { generateApplication, installComponents } from '../src/generator/application/idea';
import { generateRuntime } from '../src/generator/application/runtime';
import { runtimeSources } from '../src/generator/template/runtime';
import { logic } from '../examples/studio/logic';
import { model } from '../examples/studio/model';
import { agent } from '../examples/studio/agent';
import { workbench } from '../workbench/idea';
import { shell } from '../examples/studio/shell';
import { dataframe } from '../examples/studio/dataframe';
import { baseframe } from '../examples/studio/baseframe';
import { metaframe } from '../examples/studio/metaframe';
import { logicframe } from '../examples/studio/logicframe';
import { algorithms } from '../examples/studio/algorithms';
import { automation } from '../examples/studio/automation';
import { analytics } from '../examples/studio/analytics';
import { graphframe } from '../examples/studio/graphframe';
import { catalog } from '../examples/studio/catalog';
import { monitor } from '../examples/studio/monitor';
import { operations } from '../examples/studio/plugin-api';
import { application } from '../examples/studio/app/components';
import { runtimeModules } from '../examples/studio/app/runtime';
import { MockFactStore } from '../examples/studio/app/runtime/data';
import { FactSchema } from '../examples/studio/app/runtime/schema';
import { defineModel, count } from '../examples/studio/app/runtime/sdsl';
import { SqlEngine } from '../examples/studio/app/runtime/execution';
import Home from '../examples/studio/app/page';
import RuntimePage from '../examples/studio/app/(host)/runtime/page';

vi.mock('next/navigation', () => ({ useRouter: () => ({ push: vi.fn() }) }));
vi.mock('next/headers', () => ({ headers: async () => new Headers({ host: 'example.org' }) }));

let root: string;
beforeEach(() => { root = mkdtempSync(join(tmpdir(), 'organon-runtime-')); });
afterEach(() => rmSync(root, { recursive: true, force: true }));
const empty = { id: 'studio', name: 'Studio', components: [] };
const read = (path: string) => readFileSync(join(root, path), 'utf8');

it('checks and installs independently of the Application and its Plugin selection', () => {
  expect(() => generateRuntime(root)).toThrow(/Application/);
  generateApplication(empty, root);
  const catalog = read('app/components.ts');
  writeFileSync(join(root, 'app/page.tsx'), '// researcher home');
  const plan = runtimeSources();
  expect(() => generateRuntime(root, { check: true })).toThrow(/Stale/);
  expect(existsSync(join(root, 'app/runtime'))).toBe(false);
  expect(generateRuntime(root)).toEqual(Object.keys(plan));
  expect(generateRuntime(root)).toEqual([]);
  expect(read('app/components.ts')).toBe(catalog);
  expect(read('app/page.tsx')).toBe('// researcher home');
  expect(existsSync(join(root, 'app/(controller)'))).toBe(false);
  for (const [path, source] of Object.entries(plan)) {
    expect(read(path)).toContain(source);
    expect(source).not.toContain('@sdk/generator');
  }

  const installed = { ...empty, components: [{
    kind: 'relation' as const, id: 'study', name: 'Study', title: 'Study', route: '/study',
    edges: [['A', 'B'] as [string, string]], candidate: ['A', 'C'] as [string, string],
    sections: ['Witnesses' as const],
  }] };
  installComponents(installed, root);
  expect(generateRuntime(root, { check: true })).toEqual([]);
  expect(generateRuntime(root)).toEqual([]);
  expect(read('app/(controller)/study/page.ts')).toContain('controller/study');
});

it('protects edits before replacing any missing runtime file', () => {
  generateApplication(empty, root);
  generateRuntime(root);
  rmSync(join(root, 'app/runtime/schema.ts'));
  writeFileSync(join(root, 'app/runtime/execution.ts'), '// custom execution');
  expect(() => generateRuntime(root)).toThrow(/edited source/);
  expect(existsSync(join(root, 'app/runtime/schema.ts'))).toBe(false);
  expect(read('app/runtime/execution.ts')).toBe('// custom execution');
});

const record = workbench.components[0];
if (record.kind !== 'record') throw new Error('Expected a Workbench record.');
const fixture = { ...empty, components: [{
  ...record, route: '/suppliers', controller: 'SupplierController', store: { provider: 'prisma' as const, initial: [] },
}] };

function addSupplierController() {
  mkdirSync(join(root, 'app/controller'));
  writeFileSync(join(root, 'app/controller/suppliers.ts'), 'export class SupplierController {}');
}

it('reserves Studio MVC classes for installed Plugins', () => {
  const app = join(__dirname, '../examples/studio/app');
  const ids = application.components.map(p => p.id).sort();
  for (const directory of ['model', 'view', 'controller']) {
    const files = readdirSync(join(app, directory), { recursive: true, encoding: 'utf8' }).filter(file => /\.tsx?$/.test(file));
    expect(files.sort(), directory).toEqual(ids.map(id => id + '.ts').sort());
  }
  for (const id of ids) {
    const source = (role: string) => readFileSync(join(app, role, id + '.ts'), 'utf8');
    const controller = source('controller');
    const name = controller.match(/export class (\w+)Controller\b/)?.[1];
    expect(name, id).toBeDefined();
    expect(controller, id).not.toContain('// Generated by');
    expect(controller, id).not.toMatch(/export type \w+Model\b/);
    expect(source('model'), id).not.toMatch(/export (async )?function load\b/);
    expect(source('model'), id).toContain('export class ' + name + 'Model ');
    expect(source('view'), id).toContain('export class ' + name + 'View ');
  }
});

it('keeps Data and Graphics independent of runtime imports of Plugin MVC classes', () => {
  const app = join(__dirname, '../examples/studio/app');
  for (const directory of ['data', 'graphics']) {
    const base = join(app, directory);
    for (const file of readdirSync(base, { recursive: true, encoding: 'utf8' })) {
      if (!/\.tsx?$/.test(file)) continue;
      const source = readFileSync(join(base, file), 'utf8');
      expect(source, file).not.toMatch(/^import (?!type )[^;]*? from ['"][^'"]*\/(model|view|controller)\//m);
      if (directory === 'graphics') expect(source, file).not.toMatch(/from ['"][^'"]*\/controller\//);
    }
  }
});

it('keeps Plugin Next pages, actions and route handlers at the Controller boundary', () => {
  const app = join(__dirname, '../examples/studio/app');
  const routes = readdirSync(join(app, '(controller)'), { recursive: true, encoding: 'utf8' })
    .filter(path => /\.(ts|tsx)$/.test(path)).map(path => '(controller)/' + path);
  expect(new Set(routes.map(path => path.split('/')[1]))).toEqual(new Set(application.components.map(p => p.id)));
  for (const file of routes) {
    const source = readFileSync(join(app, file), 'utf8');
    const handlers = source.split(/export (?:default )?(?:async )?function /).slice(1);
    expect(handlers.length, file).toBeGreaterThan(0);
    for (const fn of handlers) {
      expect(fn, file).toMatch(/return \w+Controller\.\w+\(/);
    }
    expect(source, file).not.toMatch(/\/(model|view|graphics)\/|createElement\(|\bnew \w+View\(/);
  }
});

it('installs Suppliers through the Runtime and removes only its generated files', () => {
  generateApplication(empty, root);
  const shell = read('app/page.tsx');
  const catalog = read('app/components.ts');
  expect(() => installComponents(fixture, root, { runtime: true })).toThrow(/Stale/);
  expect(read('app/components.ts')).toBe(catalog);
  generateRuntime(root);
  expect(() => installComponents(fixture, root, { runtime: true })).toThrow(/controller\/suppliers/);
  addSupplierController();
  const files = installComponents(fixture, root, { runtime: true });
  expect(files).toContain('app/(controller)/suppliers/page.ts');
  expect(read('app/(controller)/suppliers/[id]/edit/page.ts')).toContain('SupplierController.editForm');
  expect(read('app/(controller)/suppliers/context/route.ts')).toContain('SupplierController.context');
  for (const file of files) expect(read(file)).not.toContain('@sdk/');
  expect(read('app/model/suppliers.ts')).toContain('../runtime/data');
  expect(read('prisma/schema.prisma')).toContain('model Supplier');
  expect(read('app/model/suppliers.ts')).toContain('class SupplierModel extends RepositoryModel');
  expect(read('app/model/suppliers.ts')).not.toContain('jsonStore');
  expect(read('app/(controller)/suppliers/actions.ts')).toContain('SupplierController.save(id, data)');
  expect(read('app/view/suppliers.ts')).toContain('../runtime/ui');
  const edit = 'export class SupplierController { static list() {} }';
  writeFileSync(join(root, 'app/controller/suppliers.ts'), edit);
  expect(installComponents(fixture, root, { runtime: true })).toEqual([]);
  installComponents(empty, root, { runtime: true });
  expect(read('app/controller/suppliers.ts')).toBe(edit);
  expect(read('app/page.tsx')).toBe(shell);
  expect(read('app/components.ts')).toBe(catalog);
  expect(existsSync(join(root, 'app/model/suppliers.ts'))).toBe(false);
  expect(existsSync(join(root, 'prisma/schema.prisma'))).toBe(false);
  expect(generateRuntime(root, { check: true })).toEqual([]);
});

it('protects an edited Prisma schema before updating or removing its application', () => {
  generateApplication(empty, root);
  generateRuntime(root);
  addSupplierController();
  installComponents(fixture, root, { runtime: true });
  const path = join(root, 'prisma/schema.prisma');
  writeFileSync(path, read('prisma/schema.prisma') + '// edited\n');
  for (const selection of [fixture, empty]) {
    expect(() => installComponents(selection, root, { runtime: true })).toThrow(/edited source/);
  }
  expect(read('app/model/suppliers.ts')).toContain('SupplierModel');
});

it('installs the Studio Plugins and puts studies and Design Frames on Home', () => {
  const installed = { ...empty, components: [monitor, catalog, logic, model, agent, shell, dataframe, baseframe, metaframe, logicframe, graphframe, algorithms, analytics, automation] };
  expect(installComponents(installed, join(__dirname, '../examples/studio'), { runtime: true, api: operations, check: true })).toEqual([]);
  expect(application.components).toEqual([
    { id: 'monitor', kind: 'specialized', name: 'Monitor', href: '/monitor', section: 'System' },
    { id: 'catalog', kind: 'specialized', name: 'Catalog', href: '/catalog', section: 'System',
      components: [
        { id: 'grammar', name: 'Catalog grammar', href: '/catalog/grammar' },
        { id: 'logic', name: 'Logic', href: '/catalog/logic' },
      ] },
    { id: 'logic', kind: 'specialized', name: 'Logic', href: '/logic', section: 'System' },
    { id: 'model', kind: 'specialized', name: 'Model', href: '/model', section: 'System' },
    { id: 'agent', kind: 'specialized', name: 'Agent', href: '/agent', section: 'System' },
    { id: 'shell', kind: 'specialized', name: 'Shell', href: '/shell', section: 'System' },
    { id: 'dataframe', kind: 'specialized', name: 'DataFrame', href: '/dataframe', section: 'Design' },
    { id: 'baseframe', kind: 'specialized', name: 'BaseFrame', href: '/baseframe', section: 'Design' },
    { id: 'metaframe', kind: 'specialized', name: 'MetaFrame', href: '/metaframe', section: 'Design' },
    { id: 'logicframe', kind: 'specialized', name: 'LogicFrame', href: '/logicframe', section: 'Design' },
    { id: 'graphframe', kind: 'specialized', name: 'GraphFrame', href: '/graphframe', section: 'Design' },
    { id: 'algorithms', kind: 'specialized', name: 'Algorithms', href: '/algorithms', section: 'Operations' },
    { id: 'analytics', kind: 'specialized', name: 'Analytics', href: '/analytics', section: 'Operations' },
    { id: 'automation', kind: 'specialized', name: 'Automation', href: '/automation', section: 'Operations' },
  ]);
  const html = renderToStaticMarkup(Home());
  expect(html).toMatch(/<h1[^>]*>Studio<\/h1>/);
  expect(html).toContain('href="/catalog?view=dataset"');
  const featured = html.match(/<nav [^>]*>(.*?)<\/nav>/s)?.[1] ?? '';
  expect([...featured.matchAll(/href="([^"]+)"/g)].map(match => match[1])).toEqual([
    '/logic', '/logic?study=concept/subject/syllogism/SYLLOGISM-PART-B-WORKBOOK.md',
    '/model', '/model?entry=kant-trans-principles-schema',
    '/agent', '/agent?verse=3.27&amp;study=inquiry',
  ]);
  for (const page of ['catalog', 'runtime', 'monitor', 'shell']) {
    expect(html).not.toContain('href="/' + page + '"');
  }
  expect(html).toContain('Design Frames');
  expect(html).toContain('href="/baseframe?component=path"');
  expect(html).toContain('href="/logicframe?study=dhatu&amp;mode=grammar"');
  expect(html).not.toContain('href="/generator"');
  expect(html).toContain('href="/dataframe"');
  expect(html).toContain('href="/baseframe"');
  expect(html).toContain('href="/metaframe"');
  expect(html).toContain('href="/logicframe"');
  expect(html).toContain('href="/graphframe"');
  expect(html).toContain('href="/algorithms"');
  expect(html).toContain('href="/analytics"');
  expect(html).toContain('href="/automation"');
  expect(html).not.toContain('href="/supplier-dashboard"');
  expect(html).not.toContain('href="/suppliers"');
  expect(html).not.toContain('>Examples<');
  expect(html).not.toContain('app/runtime/');
});

it('keeps Runtime navigation and contracts readable without checkout access', async () => {
  const html = renderToStaticMarkup(await RuntimePage({ searchParams: Promise.resolve({}) }));
  expect(html).toContain('Studio bootstrap');
  expect(html).toContain('Source location unavailable');
  expect(html).toContain('href="/runtime?method=agent.claim"');
  expect(html).toContain('href="/model?plugin=baseframe"');
  expect(html).toContain('/applications/studio/baseframe/collect');
  expect(html).toContain('gds.collections.baseframe.collect');
  expect(html).toContain('/monitor?method=baseframe.collect');
  for (const { path } of runtimeModules) expect(html).toContain(path);
});

it('binds local facts and SQL planning without a live database or Kernel', async () => {
  const store = new MockFactStore();
  const id = await store.createFact('studio', 'plugins', 0);
  expect(FactSchema.parse(await store.getFact(id))).toMatchObject({ predicate: 'plugins', value: 0 });
  const facts = defineModel({ name: 'Facts', source: 'facts', measures: { total: count() } });
  const view = facts.view({ aggregate: ['total'], filter: { ground: 'studio' } });
  expect(new SqlEngine().toSelect(view)).toEqual({
    text: 'SELECT COUNT(*) AS "total" FROM facts WHERE ground = $1', params: ['studio'],
  });
});
