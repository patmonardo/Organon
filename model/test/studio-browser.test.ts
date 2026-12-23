import { resolve } from 'node:path';
import { expect, it } from 'vitest';
import { runtimeContract } from '../examples/studio/app/model/runtime-contract';
import { topics } from '../examples/studio/app/model/code-map';
import { locate, workspace } from '../examples/studio/app/model/source';
import { application } from '../examples/studio/app/components';
import { studioApi } from '../examples/studio/app/model/plugin-api';

const studio = resolve(__dirname, '../examples/studio');

it('maps each installed Plugin and its actual Generator methods', async () => {
  const plugins = topics.filter(t => t.href);
  expect(new Set(topics.map(t => t.id)).size).toBe(topics.length);
  expect(plugins.map(t => t.href)).toEqual(application.components.map(p => p.href));
  const methods = await studioApi().generator.list({});
  for (const topic of plugins) {
    expect(topic.methods).toEqual(methods.filter(m => m.plugin === topic.id).map(m => m.id));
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

it('links a Monitor model to the map and registered contracts without guessing its caller', async () => {
  const methods = (await studioApi().generator.list({})).map(m => m.id);
  for (const [model, topic, related] of [
    ['gds.collections.baseframeCollect', 'baseframe', ['baseframe.collect']],
    ['gds.algorithms.degree_centrality', 'algorithms', ['algorithms.degreeCentrality']],
    ['gds.form_eval.preview', 'form', ['formCatalog.preview', 'analytics.preview', 'analytics.query']],
    ['gds.form_eval.evaluate', 'form', ['formCatalog.evaluate', 'analytics.query']],
  ] as const) {
    expect(runtimeContract(model)).toEqual({ model, topic, methods: related });
    expect(topics.some(t => t.id === topic)).toBe(true);
    for (const id of related) expect(methods).toContain(id);
  }
  expect(runtimeContract('gds.other.sample')).toBeUndefined();
});
