import { resolve } from 'node:path';
import { expect, it } from 'vitest';
import { runtimeContract } from '../examples/studio/app/model/runtime-contract';
import { widgetCatalog } from '../examples/studio/app/model/widgets';
import { methodCatalog } from '../examples/studio/app/data/pinakes/methods';
import { topics } from '../examples/studio/app/model/code-map';
import { locate, workspace } from '../examples/studio/app/model/source';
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
  expect(repo.paths).toContain('model/examples/studio/app/model/source.ts');
  for (const path of ['.git/config', 'model/examples/studio/.env', '../Cargo.toml', '/etc/passwd', 'model/../Cargo.toml', 'Cargo.lock']) {
    expect(await repo.read(path)).toBeNull();
  }
});

it('links a Monitor model to the map and registered contracts without guessing its caller', () => {
  for (const [model, topic, related] of [
    ['gds.collections.baseframeCollect', 'baseframe', ['baseframe.collect']],
    ['gds.algorithms.degree_centrality', 'algorithms', ['algorithms.degreeCentrality']],
    ['gds.form_eval.preview', 'form', ['catalog.preview', 'analytics.preview', 'analytics.query']],
    ['gds.form_eval.evaluate', 'form', ['catalog.evaluate', 'analytics.query']],
  ] as const) {
    expect(runtimeContract(model)).toEqual({ model, topic, methods: related });
    expect(topics.some(t => t.id === topic)).toBe(true);
    for (const id of related) expect(methods).toContain(id);
  }
  expect(runtimeContract('gds.other.sample')).toBeUndefined();
});

it('locates every indexed widget and keeps the links to Pinakes methods reciprocal', async () => {
  const { widgets } = await widgetCatalog(await workspace(studio));
  const catalog = methodCatalog();
  expect(new Set(widgets.map(w => w.id)).size).toBe(widgets.length);
  expect(new Set(widgets.map(w => w.owner))).toEqual(new Set(application.components
    .filter(p => 'section' in p && p.section === 'Design').map(p => p.id)));
  for (const widget of widgets) {
    expect(widget.line, widget.file + ' ' + widget.component).toBeGreaterThan(0);
    expect(widget.href.split('?')[0]).toBe(application.components.find(p => p.id === widget.owner)?.href);
    for (const id of widget.related) {
      expect(catalog.methods.find(m => m.id === id)?.widgets).toContainEqual({ id: widget.id, name: widget.name });
    }
  }
  expect(widgets.find(w => w.id === 'hol')).toMatchObject({ mode: 'Export', related: [] });
  expect((await widgetCatalog(null)).widgets.every(w => !w.line)).toBe(true);
});
