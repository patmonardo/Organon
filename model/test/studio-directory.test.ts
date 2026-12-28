import { expect, it, vi } from 'vitest';
import { fileURLToPath } from 'node:url';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { ApplicationHost } from '../src/execution/application-host';
import { applicationScope } from '../src/execution/application-rest';
import { createAgentApi } from '../src/sdsl/agent.generated';
import { applicationDirectory } from '../src/execution/application-directory';
import { framePort } from '../examples/studio/app/server/frame-port';
import { studioDataset, verifyDataset, type StudioDataset } from '../examples/studio/app/data/directory/dataset';
import { studioApi } from '../examples/studio/app/server/plugin-api';
import { readImage, runImage } from '../examples/studio/app/data/directory/identity';
import { browseCatalog } from '../examples/studio/app/data/directory/hubs';
import { browseHubs } from '../examples/studio/app/data/directory/bibframe';
import { apiName } from '../src/sdsl/plugin-api';
import { formCatalogSchema } from '../src/sdsl/form-catalog';
import { formOperator } from '../src/sdsl/shell-component';
import { parseGql, parseScript } from '../src/sdsl/baseframe';
import { directorySources, findMethods, methodGroups, relatedMethods } from '../examples/studio/app/graphics/catalog/entries';
import { examples, frameExample, methodCatalog } from '../examples/studio/app/data/directory/methods';
import { runtimeContract } from '../examples/studio/app/data/directory/runtime-contract';
import { operations } from '../examples/studio/plugin-api';
import { catalogCoverage, registry } from '../examples/studio/app/data/directory';
import { directoryEntries } from '../examples/studio/app/data/directory/entries';
import { grammarProgram, parseName, directoryLexicon } from '../examples/studio/app/data/directory/grammar';
import { coverageStudy, entryStudy, registrationStudy, sharedMethods, sharedMethodsStudy } from '../examples/studio/app/data/directory/baseframe';
import recording from '../../gds/fixtures.old/collections/shell/shell_components.json';

const catalog = {
  source: 'saved' as const,
  entries: formCatalogSchema.parse({
    version: 1,
    entries: recording.map(row => ({
      ...row, type: 'operation', defaults: null,
      operator: formOperator(row.kind === 'algorithm' ? 'algorithm' : 'pipeline', row.name),
    })),
  }).entries,
};

it('identifies every installed method by its API name and keeps the Plugin id', () => {
  const expected = Object.entries(operations).flatMap(([plugin, methods]) =>
    Object.keys(methods).map(key => ({ plugin, method: apiName(plugin) + '.' + key })));
  expect(registry.flatMap(p => p.methods.map(m => ({ plugin: p.id, method: m.id })))).toEqual(expected);
  const study = registrationStudy(registry);
  expect(parseScript(study.script)).toEqual(study.program);
  study.verify(expected.reverse());
  expect(() => study.verify([...expected.slice(1), expected[1]])).toThrow(/different/);
});

it('inspects Studio through model.inspect and keeps local Components under their owner', async () => {
  const remote = studioApi({ host: 'example.org' }).model;
  expect(await remote.inspect({ plugin: 'unknown' })).toBeNull();
  const unverified = await remote.inspect({ plugin: 'model' });
  expect(unverified?.mvc.every(c => c.symbol === null && c.generated === null)).toBe(true);
  const cwd = vi.spyOn(process, 'cwd').mockReturnValue(fileURLToPath(new URL('../examples/studio/', import.meta.url)));
  try {
    const { model } = studioApi({ host: 'localhost' });
    const self = await model.inspect({ plugin: 'model' });
    expect(self?.methods.map(m => m.id)).toEqual(['model.inspect']);
    expect(self?.mvc.map(c => [c.role, c.symbol, c.generated])).toEqual([
      ['Model', 'ModelerModel', false], ['View', 'ModelerView', true], ['Controller', 'ModelerController', false],
    ]);
    const catalog = await model.inspect({ plugin: 'catalog' });
    expect(catalog?.components).toContainEqual(expect.objectContaining({ id: 'catalog.grammar', href: '/catalog/grammar' }));
    expect(await model.inspect({ plugin: 'suppliers' })).toBeNull();
  } finally {
    cwd.mockRestore();
  }
});

it('distinguishes the PageRank mode needed by referrals from the one used by Studio', () => {
  const baseline = catalogCoverage(catalog);
  expect(baseline.missing).toEqual([]);
  const variant = catalogCoverage(catalog, 'pagerank@mutate');
  expect(variant.missing.map(r => r.id)).toEqual(['workflow:referrals:1']);
  expect(variant.calls).toContainEqual(expect.objectContaining({
    consumer: 'algorithms.pageRank', capability: 'pagerank@stream', listed: true,
  }));
  expect(catalogCoverage(catalog)).toEqual(baseline);
  const study = coverageStudy(variant);
  expect(parseScript(study.script)).toEqual(study.program);
  expect(study.script).toContain('simulation without pagerank@mutate');
  expect(study.script).not.toContain('lists:pagerank@mutate');
  const rows = baseline.calls.map(call => ({
    consumer: call.name, requirement: call.id, capability: call.capability,
  }));
  expect(() => study.verify(rows)).toThrow(/different/);
  study.verify(rows.filter(r => r.requirement !== 'workflow:referrals:1'));
});

it('keeps both consumers of one capability and preserves the observed source', () => {
  const saved = catalogCoverage({ ...catalog, source: 'saved' }, 'wcc@stream');
  expect(saved.missing.map(r => r.consumer)).toEqual(['workflow:referrals', 'algorithms.wcc']);
  expect(coverageStudy(saved).script).toContain('catalog:saved');
  expect(() => catalogCoverage(catalog, 'pagerank@typo')).toThrow(/listed requirement/);
});

it.each(['offline', 'unavailable', 'empty', 'unreadable'] as const)('does not turn %s evidence into missing capabilities', source => {
  expect(() => catalogCoverage({ source, entries: [] })).toThrow(/No Catalog observation/);
});

it('keeps the GQL pattern fixed when a Directory listing is omitted', () => {
  const baseline = catalogCoverage(catalog);
  const study = coverageStudy(baseline);
  expect(study.gql).toContain('MATCH (c)-[r:REQUIRES]->(a:Capability)<-[l:LISTS]-(k:Catalog)');
  for (const capability of new Set(baseline.calls.filter(r => r.listed).map(r => r.capability))) {
    const variant = coverageStudy(catalogCoverage(catalog, capability));
    expect(variant.gql).toEqual(study.gql);
    expect(variant.expected).toEqual(study.expected.filter(row => row.capability !== capability));
    expect(() => variant.verify(study.expected)).toThrow(/different/);
  }
});

it('walks the installed Directory one level at a time in either direction', () => {
  const tree = directoryEntries(registry);
  const root = entryStudy(tree, '/');
  expect(root.expected).toEqual([{ entry: 'applications', path: '/applications' }]);
  expect(entryStudy(tree, '/applications').expected).toEqual([{ entry: 'studio', path: '/applications/studio' }]);
  expect(entryStudy(tree, '/applications/studio').expected).toEqual(registry.map(p => ({ entry: p.id, path: '/applications/studio/' + p.id })));
  expect(root.program.path.links[0]).toMatchObject({ kind: 'CONTAINS', direction: 'outgoing' });
  const plugin = entryStudy(tree, '/applications/studio/catalog');
  expect(plugin.expected).toContainEqual({ entry: 'catalog.grammar', path: '/applications/studio/catalog/grammar' });
  const owner = entryStudy(tree, '/applications/studio/catalog/grammar');
  expect(owner.program.path.links[0].direction).toBe('incoming');
  expect(owner.expected).toEqual([{ entry: 'catalog', path: '/applications/studio/catalog' }]);
  expect(parseScript(owner.script)).toEqual(owner.program);
  expect(owner.program.nodes).toEqual(root.program.nodes);
  expect(owner.program.links).toEqual(root.program.links);
  expect(() => owner.verify(plugin.expected)).toThrow(/different/);
});

it('derives each installed Plugin, Component and method under both chart strategies', () => {
  const words = directoryLexicon(registry);
  for (const entry of directoryEntries(registry).entries.values()) {
    if (!('plugin' in entry)) continue;
    for (const mode of ['Bottom up', 'Top down'] as const) {
      const chart = parseName(words, entry.id, mode);
      expect(chart.readings, entry.id).toHaveLength(1);
      expect(chart.readings[0]).toMatchObject({
        category: 'Entry', start: 0, end: chart.tokens.length,
        features: { KIND: entry.label, OWNER: entry.plugin.id, NAME: entry.label === 'Plugin' ? entry.id : entry.name },
      });
      if (entry.label === 'Component') expect(chart.target?.href).toBe(entry.href);
    }
  }
});

it('retains competing owners until unification and requires full coverage', () => {
  const words = directoryLexicon(registry);
  const result = parseName(words, 'baseframe.collect', 'Bottom up');
  expect(result.edges.filter(e => e.category === 'Method')).toHaveLength(5);
  expect(result.conflicts).toHaveLength(4);
  expect(result.readings[0].features.OWNER).toBe('baseframe');
  expect(parseName(words, 'baseframe.collect', 'Top down').cells).toBeLessThan(result.cells);
  for (const mode of ['Bottom up', 'Top down'] as const) {
    const wrong = parseName(words, 'baseframe.grammar', mode);
    expect(wrong.conflicts).toEqual([{ expected: 'baseframe', actual: 'catalog' }]);
    for (const name of ['baseframe.grammar', 'grammar', 'catalog-grammar', 'catalog..grammar',
      'catalog.grammar.', 'Catalog', 'catalog1', 'catalog ', 'catalog/grammar', '']) {
      expect(parseName(words, name, mode).readings, name).toEqual([]);
    }
  }
});

it('loads the installed Directory and distinguishes a Widget action from the same-named API method', () => {
  const graph = studioDataset();
  const ids = new Set(graph.nodes.map(n => n.id));
  expect(ids.size).toBe(graph.nodes.length);
  for (const path of directoryEntries(registry).entries.keys()) expect(ids.has(path), path).toBe(true);
  expect(graph.nodes.filter(n => n.label === 'MVC')).toHaveLength(3 * registry.length);
  expect(graph.nodes.filter(n => n.key === 'baseframe.collect').map(n => n.label)).toEqual(['Method', 'Action']);
  expect(ids.has('/applications/studio/baseframe/widgets/directory')).toBe(false);
  const links = graph.links.filter(l => l.source === '/applications/studio/catalog/widgets/directory');
  expect(links).toContainEqual(expect.objectContaining({ kind: 'HANDLES', target: '/applications/studio/baseframe/actions/collect' }));
  expect(links).toContainEqual(expect.objectContaining({ kind: 'RELATED', target: '/applications/studio/baseframe/collect' }));
  expect(new Set(graph.links.map(l => l.id)).size).toBe(graph.links.length);
  for (const link of graph.links) {
    expect(ids.has(link.source) && ids.has(link.target), link.id).toBe(true);
  }
});

const native = fileURLToPath(new URL('../../target/debug/examples/dataset_pinakes', import.meta.url));
it.skipIf(!existsSync(native))('replays Directory in Oculus, saves its Frames and retains a counterexample to ownership', () => {
  const run = (graph: StudioDataset, path?: string) => JSON.parse(execFileSync(native, path ? [path] : [], {
    input: JSON.stringify(graph), encoding: 'utf8', timeout: 30000,
  }));
  const graph = studioDataset();
  const folder = mkdtempSync(join(tmpdir(), 'studio-directory-'));
  try {
    const reply = run(graph, folder);
    const actual = verifyDataset(graph, reply);
    expect(actual).toMatchObject({ dataset: 'pinakes', all: true, saved: 0, replayed: true });
    expect(existsSync(join(folder, '.frame', 'frame.parquet'))).toBe(true);
    expect(actual.rows).toHaveLength(graph.links.length);
    reply.rows.reverse();
    expect(verifyDataset(graph, reply)).toEqual(actual);
    reply.rows[0].witness = reply.rows[1].witness;
    expect(() => verifyDataset(graph, reply)).toThrow(/Inconsistent Directory binding/);
    const link = graph.links.find(l => l.kind === 'CONTAINS' && l.target === '/applications/studio/model/inspect')!;
    link.source = '/applications/studio/logic';
    const changed = verifyDataset(graph, run(graph));
    expect(changed.all).toBe(false);
    expect(changed.rows.filter(r => !r.agrees)).toMatchObject([{ declared: 'model', resolved: 'logic' }]);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
}, 30000);

const cli = fileURLToPath(new URL('../../target/debug/tsjson_cli', import.meta.url));
it.skipIf(!existsSync(cli))('shares one Directory activation across two real Frame lookups', async () => {
  vi.stubEnv('ORGANON_TSJSON_CLI', cli);
  vi.stubEnv('ORGANON_APP_TOKEN', '');
  try {
    const host = new ApplicationHost();
    const app = host.register(applicationDirectory(studioDataset));
    const { collections } = createAgentApi(framePort('localhost'));
    const resolve = (label: string) => app.run('Resolve name', api =>
      api.resolve(collections, applicationScope(), { key: 'baseframe.collect', label }));
    const requests = Promise.all([resolve('Method'), resolve('Action')]);
    await expect(app.deactivate()).rejects.toThrow(/busy/);
    const [method, action] = await requests;
    expect(method.matches).toEqual([{ kind: 'Method', path: '/applications/studio/baseframe/collect' }]);
    expect(action.matches).toEqual([{ kind: 'Action', path: '/applications/studio/baseframe/actions/collect' }]);
    expect(host.inspect()[0].events.filter(e => e.action === 'Activate' && e.outcome === 'completed')).toHaveLength(1);
    await app.deactivate();
    expect(app.status().state).toBe('inactive');
    expect((await resolve('Widget')).matches).toEqual([]);
    expect(app.status().state).toBe('active');
  } finally { vi.unstubAllEnvs(); }
}, 30000);

it.skipIf(!existsSync(cli))('checks the generated Directory grammar against Rust Language', async () => {
  vi.stubEnv('ORGANON_TSJSON_CLI', cli);
  vi.stubEnv('ORGANON_APP_TOKEN', '');
  try {
    const api = studioApi({ host: 'localhost' });
    const words = directoryLexicon(registry);
    const names = [...directoryEntries(registry).entries.values()].filter(e => 'plugin' in e).map(e => e.id);
    for (const text of [...names, 'catalog.unknown', 'catalog-grammar', 'baseframe.grammar']) {
      const chart = parseName(words, text, 'Bottom up');
      const result = await api.logicframe.parse(grammarProgram(words, text));
      if (!result.ok) throw new Error(JSON.stringify(result.error));
      expect(result.output.readings.map(r => r.features), text).toEqual(
        chart.readings.map(r => ({ TYPE: 'Entry', ...r.features })));
    }
  } finally { vi.unstubAllEnvs(); }
}, 30000);

it('rejects unknown and duplicate Directory paths', () => {
  expect(() => entryStudy(directoryEntries(registry), '/applications/studio/unknown')).toThrow(/Unknown Directory path/);
  expect(() => directoryEntries([...registry, registry[0]])).toThrow(/Duplicate Directory path/);
});

it('compiles editable Directory GQL to the same programs as the original BF scripts', () => {
  const entries = directoryEntries(registry);
  for (const study of [
    entryStudy(entries, '/'), entryStudy(entries, '/applications'),
    entryStudy(entries, '/applications/studio'), entryStudy(entries, '/applications/studio/algorithms/pageRank'),
    registrationStudy(registry), coverageStudy(catalogCoverage(catalog)), coverageStudy(catalogCoverage(catalog, 'wcc@stream')),
  ]) expect(parseGql(study.gql, study.program)).toEqual(study.program);

  const graph = registrationStudy(registry).program;
  const custom = parseGql('MATCH (p:Plugin)-[:PROVIDES]->(m:Method) RETURN p, m', graph);
  expect(custom.nodes).toEqual(graph.nodes);
  expect(custom.links).toEqual(graph.links);
  expect(custom.returns.map(p => p.alias)).toEqual(['p', 'm']);
});

it('admits the two-hop Directory query on the complete installed graph', () => {
  const tree = directoryEntries(registry);
  const graph = entryStudy(tree, tree.root.path).program;
  expect(graph.links[0].values.length).toBeGreaterThan(31);
  const query = parseGql(`MATCH (s:Application)-[:CONTAINS]->(p:Plugin)-[:CONTAINS]->(m:Method)
    RETURN p.name AS plugin, m.key AS method, m.id AS path`, graph);
  expect(query.path.links).toHaveLength(2);
  expect(query.links).toEqual(graph.links);
});

it('checks shared methods against Plugin declarations and keeps the two Method identities distinct', () => {
  const study = sharedMethodsStudy(registry);
  expect(parseScript(study.script)).toEqual(study.program);
  expect(parseGql(study.gql, study.program)).toEqual(study.program);
  expect(study.gql).toContain('WHERE a.name = b.name');
  expect(study.program.path.links.map(h => h.direction)).toEqual(['incoming', 'incoming', 'outgoing', 'outgoing']);
  const shared = ['DataFrame', 'MetaFrame', 'LogicFrame', 'GraphFrame'].flatMap(plugin =>
    ['collect', 'compile'].map(method => ({ plugin, method })));
  expect(study.expected).toEqual(expect.arrayContaining(shared));
  expect(study.expected.some(row => row.plugin === 'BaseFrame')).toBe(false);
  study.verify([...study.expected].reverse());
  expect(() => study.verify(study.expected.slice(1))).toThrow(/different Directory paths/);
});

it('orders distinct Directory Plugins before limiting and verifies the contributing methods', () => {
  const study = sharedMethodsStudy(registry, 'distinct');
  expect(parseGql(study.gql, study.program)).toEqual(study.program);
  expect(study.gql).toContain('RETURN DISTINCT q.name AS plugin\nORDER BY plugin ASC\nLIMIT 3');
  const names = [...new Set(sharedMethodsStudy(registry).expected.map(r => r.plugin))].sort().slice(0, 3);
  expect(study.expected).toEqual(names.map(plugin => ({ plugin })));
  expect(() => study.verify([...study.expected].reverse())).toThrow(/different Directory paths/);
  const tree = directoryEntries(registry);
  const bindings = names.map(plugin => [...tree.entries.values()].filter(e =>
    e.label === 'Method' && e.plugin.name === plugin && ['compile', 'collect'].includes(e.name)).map(e => ({ b: e.path })));
  const result = { bindings, table: { rows: study.expected, columns: [], plan: { authored: 'MATCH', optimized: 'MATCH' } } };
  study.verifyResult(result);
  bindings[0].pop();
  expect(() => study.verifyResult(result)).toThrow(/contributing methods/);
});

it('counts shared method pairs per Plugin from the same Directory walk', () => {
  const study = sharedMethodsStudy(registry, 'counts');
  expect(parseScript(study.script)).toEqual(parseGql(study.gql, study.program));
  expect(study.program.path).toEqual(sharedMethodsStudy(registry).program.path);
  expect(study.expected).toEqual(['DataFrame', 'GraphFrame', 'LogicFrame', 'MetaFrame']
    .map(plugin => ({ plugin, methods: 2 })));
  expect(() => study.verify([{ plugin: 'DataFrame', methods: 8 }])).toThrow(/different Directory paths/);
});

it('joins declared API methods to Directory paths and only runs installed DirectCollect examples', () => {
  const { methods } = methodCatalog();
  const entries = directoryEntries(registry).entries;
  expect(methods.map(m => m.id)).toEqual(registry.flatMap(p => p.methods.map(m => m.id)));
  for (const method of methods) {
    expect(entries.get(method.path)?.id).toBe(method.id);
    for (const { api, model } of method.contracts) {
      expect(runtimeContract(model)).toMatchObject({ api, methods: expect.arrayContaining([method.id]) });
    }
    if (method.frameCollector) expect(frameExample(method.id)).toEqual(JSON.parse(method.example));
    else expect(frameExample(method.id)).toBeUndefined();
  }
  expect(examples.map(e => e.id)).toEqual(['dataframe.collect', 'baseframe.collect', 'metaframe.collect',
    'logicframe.collect', 'graphframe.collect']);
  expect(frameExample('unknown.collect')).toBeUndefined();
  expect(methods.find(m => m.id === 'baseframe.collect')?.path).toBe('/applications/studio/baseframe/collect');
  expect(methods.find(m => m.id === 'baseframe.compile')?.contracts).toEqual([]);
  expect(methods.find(m => m.id === 'analytics.query')?.contracts).toContainEqual({
    api: 'Form Evaluation', model: 'gds.form_eval.preview',
  });
});

it('accounts for each declared method once on both axes of the Catalog map and matrix', () => {
  const { plugins, methods, application } = methodCatalog();
  const sources = directorySources(methods);
  expect(plugins.map(p => p.path)).toEqual(registry.map(p => application.path + '/' + p.id));
  expect(sources.reduce((n, source) => n + source.count, 0)).toBe(methods.length);
  for (const plugin of plugins) {
    const owned = methods.filter(m => m.plugin === plugin.id);
    for (const source of sources) {
      const count = source.links.find(l => l.plugin === plugin.id)?.count ?? 0;
      expect(findMethods(owned, '', source.name)).toHaveLength(count);
    }
  }
  expect(methods.filter(m => m.source === 'Recording')).toEqual([]);
  expect(methods.filter(m => m.plugin === 'baseframe').map(m => m.id)).toEqual(['baseframe.compile', 'baseframe.collect']);
  expect(findMethods(methods, '/applications/studio/baseframe/collect', '').map(m => m.id)).toEqual(['baseframe.collect']);
});

it('separates a shared method name from a shared Kernel contract', () => {
  const { methods } = methodCatalog();
  const resolve = (id: string) => relatedMethods(methods, methods.find(m => m.id === id)!);
  const collect = resolve('baseframe.collect');
  expect(collect.peers).toHaveLength(4);
  expect(collect.contracts).toEqual([{ api: 'Direct Collect', model: 'gds.collections.baseframe.collect', shared: [] }]);
  const preview = resolve('catalog.preview');
  expect(preview.contracts[0].shared.map(m => m.id)).toEqual(['analytics.preview', 'analytics.query']);
  const groups = methodGroups(methods);
  expect(groups.find(g => g.id === 'shared')?.items.map(m => m.id)).toEqual([
    'catalog.preview', 'catalog.evaluate', 'analytics.preview', 'analytics.query',
  ]);
  const members = (label: string) => groups.find(g => g.label === label)!.items.map(m => m.id);
  expect(members('Direct Compute')).toEqual(['algorithms.pageRank', 'algorithms.degreeCentrality', 'algorithms.wcc']);
  expect(members('Direct Collect').sort()).toEqual([
    ...examples.map(e => e.id), 'logicframe.tokenize', 'logicframe.parse', 'logicframe.wordIndex',
  ].sort());
  expect(members('Form Catalog')).toEqual(['catalog.catalog', 'catalog.savedCatalog', 'catalog.saveCatalog']);
  expect(members('Form Evaluation')).toEqual([
    'catalog.preview', 'catalog.evaluate', 'analytics.preview', 'analytics.query',
  ]);
  expect(findMethods(methods, 'Direct Collect language.tokenize', '').map(m => m.id)).toEqual(['logicframe.tokenize']);
});

it('evaluates a finite SML image and retains all witnesses of equal values', () => {
  const term = readImage('square[ P ]');
  expect(term).toEqual(['image', 'square', 'P']);
  const square = (x: number) => String(x * x);
  expect(runImage(term, [-2, 0, 2], String, { square })).toEqual([['4', [-2, 2]], ['0', [0]]]);
  expect(runImage(term, [0, 2], String, { square })).toHaveLength(2);
  expect(runImage(term, [], String, { square })).toEqual([]);
  expect(() => readImage('square[P] trailing')).toThrow();
  expect(() => runImage(readImage('constructor[P]'), [1], String, { square })).toThrow(/Unknown/);
  expect(() => runImage(term, [1, 1], String, { square })).toThrow(/Repeated/);
});

it('counts matching entries, method names and Plugins on the same domain', () => {
  const entries = sharedMethods(registry);
  const id = (e: typeof entries[number]) => e.id;
  const by = (name: string) => runImage(readImage(name + '[P]'), entries, id,
    { method: e => e.method, plugin: e => e.plugin, entry: id });
  expect(by('entry')).toHaveLength(8);
  expect(by('method')).toHaveLength(2);
  const counts = by('plugin').map(([plugin, group]) => ({ plugin, methods: group.length }));
  expect(counts.sort((a, b) => a.plugin.localeCompare(b.plugin)))
    .toEqual(sharedMethodsStudy(registry, 'counts').expected);
});

it('pages the BIBFRAME recording and keeps every witness when a title selects one path', () => {
  const cwd = vi.spyOn(process, 'cwd').mockReturnValue(fileURLToPath(new URL('../examples/studio/', import.meta.url)));
  try {
    const first = browseHubs('', 0);
    expect(first).toMatchObject({ nodes: 479847, links: 1143853, hubs: 21809, paths: 15974, agents: 13755 });
    expect(first.schemas[2][2]).toMatchObject({ name: 'contributions', dtype: 'UInt32', nulls: 0 });
    expect(first.script).toContain('Reducer::Count.of');
    expect(first).toMatchObject({ pairs: 15659, changed: 234 });
    expect(first.components.map(c => c.path.filter(k => k === 'GroupBy').length)).toEqual([1, 2]);
    expect(first.components.every(c => c.result === c.replay && c.rows === first.agents)).toBe(true);
    expect(first.rows.every(a => a.name && a.authority?.endsWith('/' + a.uri.split('/').at(-1)))).toBe(true);
    const bach = first.rows[2];
    expect(bach.name).toContain('Bach, Johann Sebastian');
    expect(bach.paths[0].title).toContain('So gehst du');
    expect(bach.paths[0].english).toContain('So You Depart');
    expect(browseHubs('so you depart', 0).rows).toContainEqual(bach);
    expect(browseHubs('johann sebastian', 0).rows).toContainEqual(bach);
    const [a, b] = first.rows;
    const hubs = runImage(readImage('hub[P]'), a.paths, p => JSON.stringify(p.links), { hub: p => p.hub });
    expect(hubs).toHaveLength(a.hubs);
    expect([a.paths.length, a.hubs, b.paths.length, b.hubs]).toEqual([134, 107, 109, 109]);
    expect(new Set(hubs[0][1].map(p => p.contribution)).size).toBe(8);
    const next = browseHubs('', 1);
    expect(next.start).toBe(first.rows.length);
    expect(next.rows.every(a => !first.rows.some(b => b.id === a.id))).toBe(true);
    const agent = first.rows[0];
    const found = browseHubs(agent.paths[1].title!, 0).rows.find(a => a.id === agent.id)!;
    expect(found.index).toBe(1);
    expect(found.paths).toEqual(agent.paths);
    const hegel = browseHubs('hegel', 0).rows[0];
    expect(hegel.paths[hegel.index].title).toContain('Filosofía política');
    expect(hegel.paths[hegel.index].english).toContain('Philosophy of Right');
    expect(browseHubs('philosophy of right', 0).rows).toContainEqual(hegel);
    expect(browseHubs('filosofía del derecho', 0).rows).toContainEqual(hegel);
    expect(browseHubs('definitely no such Hub here', 0).rows).toEqual([]);
    expect(() => browseHubs('', -1)).toThrow();
  } finally {
    cwd.mockRestore();
  }
});

it('browses the full catalog separately from the Agent projection and traverses both directions', () => {
  const cwd = vi.spyOn(process, 'cwd').mockReturnValue(fileURLToPath(new URL('../examples/studio/', import.meta.url)));
  try {
    const opening = browseCatalog({});
    expect(opening.total).toBe(6);
    const [buddha, english, hegel, , , bodin] = opening.records;
    expect(buddha.titles).toContain('Sagesse du Bouddha. English');
    expect(buddha.variants).toContain('Wisdom of the Buddha');
    expect(buddha.relations[0]).toMatchObject({ kind: 'translationof', id: undefined });
    expect(buddha.citations[0]).toContain('Boisselier');
    expect(hegel.translation).toContain('Philosophy of Right');
    expect(bodin.agents.map(a => a.name)).toEqual(['Bodin, Jean', 'Lê, Phương Quỳnh']);
    expect(browseCatalog({ shelf: 'all' }).total).toBe(21809);
    expect(browseCatalog({ shelf: 'english' }).total).toBe(1616);
    expect(browseCatalog({ term: 'Advances in mathematics of communications' }).records[0].agents).toEqual([]);
    expect(browseCatalog({ term: 'nagArjuna' }).records.map(r => r.id)).toContain(english.id);
    expect(browseCatalog({ term: 'no2017054443' }).records[0].id).toBe(buddha.id);
    expect(browseCatalog({ agent: english.agents[0].id }).total).toBe(4);
    const source = browseCatalog({ hub: english.relations[0].id }).records[0];
    expect(source.titles).toContain('Dharmasaṅgraha');
    expect(source.relations).toContainEqual(expect.objectContaining({ reverse: true, id: english.id }));
    expect(browseCatalog({ shelf: 'connected' }).records.every(h => h.relations.some(r => r.id))).toBe(true);
    expect(browseCatalog({ shelf: 'all', offset: 6 }).records).toHaveLength(6);
    expect(() => browseCatalog({ offset: -1 })).toThrow();
  } finally {
    cwd.mockRestore();
  }
});
