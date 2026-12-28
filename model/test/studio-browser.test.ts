import { resolve } from 'node:path';
import { expect, it, vi } from 'vitest';
import { runtimeContract } from '../examples/studio/app/data/directory/runtime-contract';
import { studioHref, studioSection, widgetHref, widgetQuery } from '../examples/studio/app/data/directory/studio-links';
import { studioCatalog } from '../examples/studio/app/data/directory/studio-catalog';
import { methodCatalog } from '../examples/studio/app/data/directory/methods';
import { topics } from '../examples/studio/app/data/directory/code-map';
import { codeMap, runtimeOverview } from '../examples/studio/app/server/runtime';
import { locate, workspace } from '../examples/studio/app/server/source';
import { application } from '../examples/studio/app/components';
import { apiName } from '../src/sdsl/plugin-api';
import { operations } from '../examples/studio/plugin-api';

const studio = resolve(__dirname, '../examples/studio');

const methods = Object.entries(operations).flatMap(([plugin, calls]) =>
  Object.keys(calls).map(method => apiName(plugin) + '.' + method));

it('maps each installed Plugin and its registered methods', () => {
  const plugins = topics.filter(t => t.href);
  expect(new Set(topics.map(t => t.id)).size).toBe(topics.length);
  expect(plugins.map(t => t.href)).toEqual(application.components.map(p => p.href));
  for (const topic of plugins) {
    expect(topic.methods).toEqual(methods.filter(id => id.startsWith(apiName(topic.id) + '.')));
  }
});

it('resolves every mapped source anchor in this checkout, including generated files', async () => {
  const repo = await workspace(studio);
  const failures: string[] = [];
  for (const topic of topics) for (const section of topic.sections) for (const { file, anchor } of section.steps) {
    if (!locate(await repo.read(file), anchor)?.line) failures.push(topic.id + ' ' + file + ' ' + anchor);
  }
  expect(failures).toEqual([]);
  expect(locate(await repo.read('model/examples/studio/app/components.ts'), 'const application')).toEqual({ generated: true, line: 2 });
  expect(locate('const other = 1;', 'missing')?.line).toBeNull();
});

it('only reads exact source paths from the workspace index', async () => {
  const repo = await workspace(studio);
  expect(repo.paths).toContain('model/examples/studio/app/server/source.ts');
  for (const path of ['.git/config', 'model/examples/studio/.env', '../Cargo.toml', '/etc/passwd', 'model/../Cargo.toml', 'Cargo.lock']) {
    expect(await repo.read(path)).toBeNull();
  }
});

it('links a Monitor model to the map and registered contracts without guessing its caller', () => {
  for (const [model, topic, related] of [
    ['gds.collections.baseframe.collect', 'baseframe', ['baseframe.collect']],
    ['gds.collections.language.tokenize', 'logicframe', ['logicframe.tokenize']],
    ['gds.collections.language.parse', 'logicframe', ['logicframe.parse']],
    ['gds.collections.corpus.wordIndex', 'logicframe', ['logicframe.wordIndex']],
    ['gds.algorithms.degree_centrality', 'algorithms', ['algorithms.degreeCentrality']],
    ['gds.form_eval.preview', 'form', ['catalog.preview', 'analytics.preview', 'analytics.query']],
    ['gds.form_eval.evaluate', 'form', ['catalog.evaluate', 'analytics.query']],
  ] as const) {
    expect(runtimeContract(model)).toMatchObject({ model, topic, methods: related });
    expect(topics.some(t => t.id === topic)).toBe(true);
    for (const id of related) expect(methods).toContain(id);
    expect(methodCatalog().methods.filter(m => m.contracts.some(c => c.model === model)).map(m => m.id).sort())
      .toEqual([...related].sort());
  }
  expect(runtimeContract('gds.other.sample')).toBeUndefined();
});

it('routes the Studio catalogs and preserves legacy Widget bookmarks', () => {
  for (const section of ['frames', 'widgets', 'actions'] as const) {
    const url = new URL(studioHref(section), 'http://localhost');
    expect(url.pathname).toBe('/catalog');
    expect(studioSection(url.searchParams.get('view'), url.searchParams.get('section'))).toBe(section);
  }
  expect(studioSection('widgets', null)).toBe('widgets');
  expect(studioSection('studio', 'missing')).toBe('frames');
  expect(studioSection('form', 'widgets')).toBeUndefined();
});

it('keeps Widget selection, search and design when opening and leaving the sheets', () => {
  const state = { widget: 'tokens', q: 'café + & #योग', frame: 'logicframe', design: true };
  const sheets = new URL(widgetHref({ ...state, sheets: true }), 'http://localhost');
  const query = widgetQuery(sheets.searchParams);
  expect(query).toEqual({ ...state, sheets: true });
  expect(widgetHref({ ...query, sheets: false })).toBe(widgetHref(state));
  expect(widgetHref({ q: '', frame: '', design: false })).toBe(studioHref('widgets'));
});

it('locates every indexed widget and keeps the links to Directory methods reciprocal', async () => {
  const repo = await workspace(studio);
  const { frames, widgets, serverActions } = await studioCatalog(repo);
  expect(frames.map(f => f.id)).toEqual(application.components
    .filter(p => 'section' in p && p.section === 'Design').map(p => p.id));
  expect(new Set(serverActions.map(a => a.target)).size).toBe(serverActions.length);
  expect(serverActions.flatMap(a => a.bindings.map(b => [a.target, b.id, b.event])).sort()).toEqual(
    widgets.flatMap(w => w.controller.filter(c => c.target !== 'local').map(c => [c.target, w.id, c.event])).sort());
  const catalog = methodCatalog();
  expect(new Set(widgets.map(w => w.id)).size).toBe(widgets.length);
  expect(new Set(widgets.map(w => w.owner))).toEqual(new Set([...frames.map(p => p.id), 'catalog', 'model', 'agent']));
  for (const [id, owner, family] of [
    ['widget-browser', 'catalog', 'Studio'], ['tokens', 'logicframe', 'LogicFrame'],
    ['plugin-inspector', 'model', 'Model'], ['claim-review', 'agent', 'Agent'],
  ]) expect(widgets.find(w => w.id === id)).toMatchObject({ owner, family });
  expect(widgets.find(w => w.id === 'tokens')?.href).toBe('/logicframe?study=tokens');
  for (const widget of widgets) {
    expect(new Set(widget.controller.map(c => c.event)).size).toBe(widget.controller.length);
    for (const { target } of widget.controller) {
      if (target === 'local') continue;
      const [plugin, action] = target.split('.');
      const file = await repo.read('model/examples/studio/app/(controller)/' + plugin + '/actions.ts');
      expect(file, target).toContain('export async function ' + action + '(');
    }
    expect(widget.line, widget.file + ' ' + widget.view.component).toBeGreaterThan(0);
    expect(widget.href.split('?')[0]).toBe(application.components.find(p => p.id === widget.owner)?.href);
    for (const id of widget.related) {
      expect(catalog.methods.find(m => m.id === id)?.widgets).toContainEqual({ id: widget.id, name: widget.name });
    }
  }
  expect(widgets.find(w => w.id === 'hol')).toMatchObject({ model: { mode: 'Export' }, related: [] });
  expect((await studioCatalog(null)).widgets.every(w => !w.line)).toBe(true);
});

it('locates the selected generated API binding and the Studio bootstrap in the checkout', async () => {
  const cwd = vi.spyOn(process, 'cwd').mockReturnValue(studio);
  try {
    const overview = await runtimeOverview('agent.claim', 'localhost');
    expect(overview.selected?.id).toBe('agent.claim');
    expect(overview.steps.every(step => step.line)).toBe(true);
    const { file, line } = overview.binding!;
    const repo = await workspace(studio);
    expect((await repo.read(file))?.split('\n')[line - 1]).toContain('bindOperation(operations["agent"].claim,');
    const shared = await codeMap({ model: 'gds.form_eval.preview' }, 'localhost');
    expect(shared.related).toEqual(['catalog.preview', 'analytics.preview', 'analytics.query']);
  } finally {
    cwd.mockRestore();
  }
  expect((await runtimeOverview('agent.claim', 'example.org')).binding).toBeNull();
  expect((await runtimeOverview('../agent', null)).selected).toBeUndefined();
});
