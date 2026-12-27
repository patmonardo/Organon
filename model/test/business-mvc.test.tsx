import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { renderToStaticMarkup } from 'react-dom/server';
import { afterEach, expect, it, vi } from 'vitest';
import { bindRecord, scaffoldRecord, type RecordStore, type Row } from '../src/generator';
import { form as supplierForm } from '../workbench/app/model/suppliers';
import { workbench } from '../workbench/idea';
import { jsonStore } from '../src/generator/component/json-store';

vi.mock('next/navigation', () => ({
  usePathname: () => '/suppliers',
  useSearchParams: () => new URLSearchParams(),
  useRouter: () => ({ replace: vi.fn() }),
}));

const spec = supplierForm.record;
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
  const detail = renderToStaticMarkup(<View page={controller.open(['alpha'])!} handlers={handlers} />);
  const back = detail.split('</a>').find(link => link.includes('Back to Suppliers'));
  expect(back).toContain('href="/suppliers"');
  expect(store.replace).not.toHaveBeenCalled();
});

it('honors the declared search fields, order, page size and missing mutation Plans', () => {
  const store = { read: () => rows, replace: vi.fn() };
  const { View, controller, design, context } = sample(store, [
    { id: 'list', modelId: 'supplier', label: 'List', pageSize: 1, orderBy: { featureId: 'name', direction: 'desc' } },
    { id: 'search', modelId: 'supplier', label: 'Search', featureIds: ['name'] },
  ]);
  const search = design.controller.bindings.find(b => b.plan === 'search');
  expect(search?.access).toEqual({ effect: 'reads', featureIds: ['name'] });
  expect(design.view.table.columns.filter(c => c.filterable).map(c => c.key)).toEqual(['name']);
  expect(design.view.table.actions).toEqual([]);
  expect(design.view.table.layout.addButton).toBeUndefined();
  expect(context().dependencies?.filter(d => d.from.endsWith('.search'))).toEqual([
    { from: 'sdsl.PlanSpec:supplier.search', to: 'sdsl.FeatureSpec:supplier.name', type: 'reads' },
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

it('checks a directly bound Form before creating a View or accessing data', () => {
  const store = { read: vi.fn(), replace: vi.fn() };
  expect(() => bindRecord({
    ...supplierForm, view: { primary: 'missing', columns: 'single' },
  }, store)).toThrow(/Unknown primary Feature/);
  expect(store.read).not.toHaveBeenCalled();
});

it('previews a Prisma Component against a local store without changing its declaration', () => {
  const record = workbench.components[0];
  if (record.kind !== 'record') throw new Error('Expected a Workbench record.');
  const suppliers = { ...record, store: { provider: 'prisma' as const, initial: record.store.initial } };
  const store = { read: vi.fn(() => suppliers.store.initial), replace: vi.fn() };
  const preview = bindRecord(suppliers, store);
  expect(preview.route).toBe(suppliers.route);
  expect(preview.design.view.table.layout.addButton?.href).toBe('/samples/suppliers/create');
  expect(preview.context().schema.id).toBe(suppliers.record.id);
  expect(store.read).not.toHaveBeenCalled();
  expect(preview.controller.open([], 'orders@alder')).toMatchObject({ count: 1 });
  expect(suppliers.store.provider).toBe('prisma');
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

it('binds independent Models to the declared record Forms', () => {
  const first = supplierForm;
  const other = {
    route: '/archive',
    record: { ...first.record, id: 'archive', title: 'Archive', plans: [spec.plans[0]] },
  };
  const live = { read: vi.fn(() => rows), replace: vi.fn() };
  const archive = { read: vi.fn(() => [rows[1]]), replace: vi.fn() };
  const original = bindRecord(first, live);
  const form = bindRecord(other, archive);
  expect(original.design.id).toBe(spec.id);
  expect(form.design).toMatchObject({
    model: { origin: 'Being', features: spec.features },
    view: { origin: 'Essence', primary: 'name' },
    controller: { origin: 'Concept', plans: [spec.plans[0]] },
  });
  expect(JSON.parse(JSON.stringify(form.design))).toEqual(form.design);
  expect(form.context().facts).toHaveLength(spec.features.length + 1);
  expect(live.read).not.toHaveBeenCalled();
  expect(archive.read).not.toHaveBeenCalled();
  expect(form.controller.render({ path: ['create'] }, handlers)).toBeNull();
  expect(() => form.controller.remove('alpha')).toThrow(/delete/);
  const page = renderToStaticMarkup(form.controller.render({}, handlers));
  expect(page).toContain('href="/archive/alpha"');
  expect(page).not.toContain('Beta');
  expect(live.read).not.toHaveBeenCalled();
  expect(archive.replace).not.toHaveBeenCalled();
});

it('rebinds the View and Controller together without mutating the previous Component', () => {
  const stores = { [spec.id]: { read: () => rows, replace: vi.fn() } };
  const original = bindRecord(supplierForm, stores[spec.id]);
  const revised = bindRecord({
    route: original.route,
    view: { primary: 'email', columns: 'double' },
    record: { ...spec, plans: spec.plans.filter(p => p.id !== 'delete') },
  }, stores[spec.id]);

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
