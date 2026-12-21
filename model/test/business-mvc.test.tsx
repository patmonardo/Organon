import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { renderToStaticMarkup } from 'react-dom/server';
import { afterEach, expect, it, vi } from 'vitest';
import { generateApplication, scaffoldRecord, type RecordStore, type Row } from '../src/generator';
import { supplierIdea } from '../examples/business-mvc/idea';
import { suppliers } from '../examples/business-mvc/suppliers';
import { jsonStore } from '../examples/business-mvc/json-store';

vi.mock('next/navigation', () => ({
  usePathname: () => '/suppliers',
  useSearchParams: () => new URLSearchParams(),
  useRouter: () => ({ replace: vi.fn() }),
}));

const spec = suppliers.model.specification;
const rows = [
  { id: 'beta', name: 'Beta', email: 'beta@example.org', address: 'West' },
  { id: 'alpha', name: 'Alpha', email: 'alpha@example.org', address: 'East' },
];
const form = (name: string, email: string) => {
  const data = new FormData();
  data.set('name', name);
  data.set('email', email);
  data.set('id', 'alpha');
  return data;
};
const handlers = { save: vi.fn(), cancel: vi.fn(), remove: vi.fn() };
const dirs: string[] = [];
afterEach(() => { for (const path of dirs.splice(0)) rmSync(path, { recursive: true, force: true }); });

function sample(store: RecordStore, plans = spec.plans) {
  return scaffoldRecord({ ...spec, plans }, '/suppliers', store);
}

it('binds one declaration to Features, Plans, an Agent context and a shared React editor', () => {
  const store = { read: vi.fn(() => rows), replace: vi.fn() };
  const { View, controller, context, bindings } = sample(store);
  expect(bindings.map(b => b.plan)).toEqual(['list', 'search', 'create', 'edit', 'delete']);
  expect(context().facts.map(f => f.value)).toEqual([...spec.features, ...spec.plans]);
  expect(store.read).not.toHaveBeenCalled();
  const editor = renderToStaticMarkup(<View page={controller.open(['create'])!} handlers={handlers} />);
  expect(editor).toContain('type="email"');
  expect(editor).toContain('maxLength="254"');
  expect(editor).toContain('Address (optional)');
  expect(store.read).not.toHaveBeenCalled();
  const table = renderToStaticMarkup(<View page={controller.open()!} handlers={handlers} />);
  expect(table).toContain('aria-label="Search suppliers"');
  expect(table).toContain('href="/suppliers/alpha/edit"');
  expect(table).toContain('href="/suppliers/alpha/delete"');
  expect(table.indexOf('>Alpha<')).toBeLessThan(table.indexOf('>Beta<'));
  expect(store.replace).not.toHaveBeenCalled();
});

it('honors the declared search fields, order, page size and missing mutation Plans', () => {
  const store = { read: () => rows, replace: vi.fn() };
  const { View, controller } = sample(store, [
    { id: 'list', modelId: 'supplier', label: 'List', pageSize: 1, orderBy: { featureId: 'name', direction: 'desc' } },
    { id: 'search', modelId: 'supplier', label: 'Search', featureIds: ['name'] },
  ]);
  expect(controller.open()).toMatchObject({ rows: [rows[0]], totalPages: 2 });
  expect(controller.open([], '', '2')).toMatchObject({ rows: [rows[1]] });
  expect(controller.open([], 'WEST')).toMatchObject({ count: 0 });
  expect(controller.open([], '  ALP ')).toMatchObject({ count: 1 });
  expect(controller.open(['alpha'])).toMatchObject({ screen: 'detail', row: rows[1] });
  for (const path of [['create'], ['alpha', 'edit'], ['alpha', 'delete'], ['unknown'], ['alpha', 'oops']]) {
    expect(controller.open(path)).toBeNull();
  }
  expect(() => controller.save(null, form('Ada', 'a@example.org'))).toThrow(/create/);
  expect(() => controller.save('alpha', form('Ada', 'a@example.org'))).toThrow(/edit/);
  expect(() => controller.remove('alpha')).toThrow(/delete/);
  const table = renderToStaticMarkup(<View page={controller.open()!} handlers={handlers} />);
  expect(table).not.toMatch(/href="[^"]*\/(edit|delete|create)"/);
  expect(store.replace).not.toHaveBeenCalled();
});

it('checks unique normalized email and preserves identity across create, edit and confirmed delete', () => {
  let data: Row[] = [...rows];
  const { controller } = sample({ read: () => data, replace: next => { data = next; } });
  expect(controller.save(null, form(' ', 'bad'))).toMatchObject({ ok: false, draft: {
    errors: { name: expect.any(Array), email: expect.any(Array) },
  } });
  expect(controller.save(null, form('Test', ' ALPHA@EXAMPLE.ORG '))).toMatchObject({
    ok: false, draft: { errors: { email: expect.any(Array) }, values: { name: 'Test' } },
  });
  expect(data).toEqual(rows);
  const result = controller.save(null, form(' Gamma ', 'GAMMA@example.org'));
  if (!result.ok) throw new Error('Create failed');
  expect(result.id).not.toBe('alpha');
  expect(controller.open([result.id])).toMatchObject({ row: { name: 'Gamma', email: 'gamma@example.org' } });
  expect(controller.save(result.id, form('Gamma 2', 'gamma@example.org'))).toEqual(result);
  expect(controller.open([result.id, 'delete'])).toMatchObject({ screen: 'delete', row: { name: 'Gamma 2' } });
  expect(data).toHaveLength(3);
  expect(controller.remove(result.id)).toBe(true);
  expect(controller.save(result.id, form('Stale', 'gamma@example.org')).ok).toBe(false);
  expect(controller.remove(result.id)).toBe(false);
  expect(data).toEqual(rows);
});

it('reopens local JSON, keeps an empty collection and refuses to overwrite damaged records', () => {
  const root = mkdtempSync(join(tmpdir(), 'business-mvc-'));
  dirs.push(root);
  const file = join(root, 'suppliers.json');
  const open = () => sample(jsonStore(file, rows)).controller;
  open().remove('alpha');
  expect(open().open()).toMatchObject({ rows: [rows[0]] });
  open().remove('beta');
  expect(open().open()).toMatchObject({ rows: [] });
  writeFileSync(file, 'broken');
  expect(() => open().save(null, form('Ada', 'a@example.org'))).toThrow();
  expect(readFileSync(file, 'utf8')).toBe('broken');
});

it('generates two independent MVC Forms from one data-only Idea', () => {
  const first = supplierIdea.forms[0];
  const other = {
    route: '/archive',
    record: { ...first.record, id: 'archive', title: 'Archive', plans: [spec.plans[0]] },
  };
  const source = { ...supplierIdea, forms: [first, other] };
  const live = { read: vi.fn(() => rows), replace: vi.fn() };
  const archive = { read: vi.fn(() => [rows[1]]), replace: vi.fn() };
  const app = generateApplication(JSON.parse(JSON.stringify(source)), { [spec.id]: live, archive });

  expect(app.design.forms.map(f => f.id)).toEqual([spec.id, 'archive']);
  const form = app.form('archive');
  expect(form.design).toMatchObject({
    model: { origin: 'Being', features: spec.features },
    view: { origin: 'Essence', primary: 'name' },
    controller: { origin: 'Concept', plans: [spec.plans[0]] },
  });
  expect(JSON.parse(JSON.stringify(app.design))).toEqual(app.design);
  expect(form.context().facts).toHaveLength(spec.features.length + 1);
  expect(live.read).not.toHaveBeenCalled();
  expect(archive.read).not.toHaveBeenCalled();
  expect(() => app.form('unknown')).toThrow(/Unknown Form/);
  expect(form.controller.render({ path: ['create'] }, handlers)).toBeNull();
  expect(() => form.controller.remove('alpha')).toThrow(/delete/);
  const page = renderToStaticMarkup(form.controller.render({}, handlers));
  expect(page).toContain('href="/archive/alpha"');
  expect(page).not.toContain('Beta');
  expect(live.read).not.toHaveBeenCalled();
  expect(archive.replace).not.toHaveBeenCalled();
});

it('rebinds the View and Controller together without mutating the previous Application', () => {
  const stores = { [spec.id]: { read: () => rows, replace: vi.fn() } };
  const original = generateApplication(supplierIdea, stores).form(spec.id);
  const revised = generateApplication({ ...supplierIdea, forms: [{
    route: original.route,
    view: { primary: 'email', columns: 'double' },
    record: { ...spec, plans: spec.plans.filter(p => p.id !== 'delete') },
  }] }, stores).form(spec.id);

  const request = { path: ['alpha', 'delete'] };
  expect(revised.controller.render(request, handlers)).toBeNull();
  expect(() => revised.controller.remove('alpha')).toThrow(/delete/);
  expect(original.controller.render(request, handlers)).not.toBeNull();
  const editor = renderToStaticMarkup(revised.controller.render({ path: ['alpha', 'edit'] }, handlers));
  expect(editor).toContain('md:grid-cols-2');
  const detail = renderToStaticMarkup(revised.controller.render({ path: ['alpha'] }, handlers));
  expect(detail).toMatch(/<a[^>]*href="\/samples\/suppliers\/alpha"[^>]*>alpha@example.org<\/a>/);
  expect(revised.design.view.primary).toBe('email');
  expect(original.design.view.primary).toBe('name');
  expect(stores[spec.id].replace).not.toHaveBeenCalled();
});

it('rejects ambiguous Forms, unknown Features and missing stores before reading data', () => {
  const first = supplierIdea.forms[0];
  const store = { read: vi.fn(), replace: vi.fn() };
  const stores = { [spec.id]: store };
  expect(() => generateApplication({ ...supplierIdea, forms: [] }, stores)).toThrow();
  expect(() => generateApplication({ ...supplierIdea, forms: [first, first] }, stores)).toThrow(/Duplicate Form id/);
  expect(() => generateApplication({ ...supplierIdea, forms: [
    first, { ...first, record: { ...spec, id: 'second' } },
  ] }, stores)).toThrow(/Duplicate Form route/);
  expect(() => generateApplication({ ...supplierIdea, forms: [
    { ...first, view: { primary: 'missing' } },
  ] }, stores)).toThrow(/Unknown primary Feature/);
  expect(() => generateApplication(supplierIdea, {})).toThrow(/Missing store/);
  expect(store.read).not.toHaveBeenCalled();
});
