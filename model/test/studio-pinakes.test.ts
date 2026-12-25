import { expect, it, vi } from 'vitest';
import { fileURLToPath } from 'node:url';
import { readImage, runImage } from '../examples/studio/app/data/pinakes/identity';
import { browseCatalog } from '../examples/studio/app/data/pinakes/hubs';
import { browseHubs } from '../examples/studio/app/data/pinakes/bibframe';
import { apiName } from '../src/sdsl/plugin-api';
import { formCatalogSchema } from '../src/sdsl/form-catalog';
import { formOperator } from '../src/sdsl/shell-component';
import { parseGql, parseScript } from '../src/sdsl/baseframe';
import { directorySources, findMethods, methodGroups, relatedMethods } from '../examples/studio/app/graphics/catalog/entries';
import { examples, frameExample, methodCatalog } from '../examples/studio/app/data/pinakes/methods';
import { runtimeContract } from '../examples/studio/app/data/pinakes/runtime-contract';
import { operations } from '../examples/studio/plugin-api';
import { pinakes, registry } from '../examples/studio/app/data/pinakes';
import { directoryEntries } from '../examples/studio/app/data/pinakes/entries';
import { coverageStudy, entryStudy, registrationStudy, sharedMethods, sharedMethodsStudy } from '../examples/studio/app/data/pinakes/baseframe';
import recording from '../../gds/fixtures/collections/shell/shell_components.json';

const catalog = {
  source: 'offline' as const,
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

it('distinguishes the PageRank mode needed by referrals from the one used by Studio', () => {
  const baseline = pinakes(catalog);
  expect(baseline.missing).toEqual([]);
  const variant = pinakes(catalog, 'pagerank@mutate');
  expect(variant.missing.map(r => r.id)).toEqual(['workflow:referrals:1']);
  expect(variant.calls).toContainEqual(expect.objectContaining({
    consumer: 'algorithms.pageRank', capability: 'pagerank@stream', listed: true,
  }));
  expect(pinakes(catalog)).toEqual(baseline);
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
  const saved = pinakes({ ...catalog, source: 'saved' }, 'wcc@stream');
  expect(saved.missing.map(r => r.consumer)).toEqual(['workflow:referrals', 'algorithms.wcc']);
  expect(coverageStudy(saved).script).toContain('catalog:saved');
  expect(() => pinakes(catalog, 'pagerank@typo')).toThrow(/listed requirement/);
});

it.each(['empty', 'unreadable'] as const)('does not turn %s evidence into missing capabilities', source => {
  expect(() => pinakes({ source, entries: [] })).toThrow(/No Catalog observation/);
});

it('keeps the GQL pattern fixed when a Directory listing is omitted', () => {
  const baseline = pinakes(catalog);
  const study = coverageStudy(baseline);
  expect(study.gql).toContain('MATCH (c)-[r:REQUIRES]->(a:Capability)<-[l:LISTS]-(k:Catalog)');
  for (const capability of new Set(baseline.calls.filter(r => r.listed).map(r => r.capability))) {
    const variant = coverageStudy(pinakes(catalog, capability));
    expect(variant.gql).toEqual(study.gql);
    expect(variant.expected).toEqual(study.expected.filter(row => row.capability !== capability));
    expect(() => variant.verify(study.expected)).toThrow(/different/);
  }
});

it('walks the installed Directory one level at a time in either direction', () => {
  const tree = directoryEntries(registry);
  const root = entryStudy(tree, '/studio');
  expect(root.expected).toEqual(registry.map(p => ({ entry: p.id, path: '/studio/' + p.id })));
  expect(root.program.path.links[0]).toMatchObject({ kind: 'CONTAINS', direction: 'outgoing' });
  const plugin = entryStudy(tree, '/studio/supplier-dashboard');
  expect(plugin.expected).toEqual([{ entry: 'supplierDashboard.overview', path: '/studio/supplier-dashboard/overview' }]);
  const owner = entryStudy(tree, '/studio/supplier-dashboard/overview');
  expect(owner.program.path.links[0].direction).toBe('incoming');
  expect(owner.expected).toEqual([{ entry: 'supplier-dashboard', path: '/studio/supplier-dashboard' }]);
  expect(parseScript(owner.script)).toEqual(owner.program);
  expect(owner.program.nodes).toEqual(root.program.nodes);
  expect(owner.program.links).toEqual(root.program.links);
  expect(() => owner.verify(plugin.expected)).toThrow(/different/);
});

it('rejects unknown and duplicate Directory paths', () => {
  expect(() => entryStudy(directoryEntries(registry), '/studio/unknown')).toThrow(/Unknown Directory path/);
  expect(() => directoryEntries([...registry, registry[0]])).toThrow(/Duplicate Directory path/);
});

it('compiles editable Directory GQL to the same programs as the original BF scripts', () => {
  const entries = directoryEntries(registry);
  for (const study of [
    entryStudy(entries, '/studio'), entryStudy(entries, '/studio/algorithms/pageRank'),
    registrationStudy(registry), coverageStudy(pinakes(catalog)), coverageStudy(pinakes(catalog, 'wcc@stream')),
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
    for (const model of method.models) expect(runtimeContract(model)?.methods).toContain(method.id);
    if (method.direct) expect(frameExample(method.id)).toEqual(JSON.parse(method.example));
    else expect(frameExample(method.id)).toBeUndefined();
  }
  expect(examples.map(e => e.id)).toEqual(['dataframe.collect', 'baseframe.collect', 'metaframe.collect',
    'logicframe.collect', 'graphframe.collect']);
  expect(frameExample('unknown.collect')).toBeUndefined();
  expect(methods.find(m => m.id === 'supplierDashboard.overview')?.path).toBe('/studio/supplier-dashboard/overview');
  expect(methods.find(m => m.id === 'baseframe.compile')?.models).toEqual([]);
  expect(methods.find(m => m.id === 'analytics.query')?.models).toContain('gds.form_eval.preview');
});

it('accounts for each declared method once on both axes of the Catalog map and matrix', () => {
  const { plugins, methods, root } = methodCatalog();
  const sources = directorySources(methods);
  expect(plugins.map(p => p.path)).toEqual(registry.map(p => root.path + '/' + p.id));
  expect(sources.reduce((n, source) => n + source.count, 0)).toBe(methods.length);
  for (const plugin of plugins) {
    const owned = methods.filter(m => m.plugin === plugin.id);
    for (const source of sources) {
      const count = source.links.find(l => l.plugin === plugin.id)?.count ?? 0;
      expect(findMethods(owned, '', source.name)).toHaveLength(count);
    }
  }
  // Full text includes the MetaFrame method that reads BaseFrame evidence.
  expect(findMethods(methods, 'BaseFrame', 'Recording').map(m => m.id)).toEqual([
    'baseframe.walks', 'baseframe.surprisal', 'metaframe.rows',
  ]);
  const base = methods.filter(m => m.plugin === 'baseframe');
  expect(findMethods(base, '', 'Recording').map(m => m.id)).toEqual(['baseframe.walks', 'baseframe.surprisal']);
  expect(findMethods(methods, '/studio/supplier-dashboard/overview', '').map(m => m.id)).toEqual(['supplierDashboard.overview']);
});

it('separates a shared method name from a shared Kernel contract', () => {
  const { methods } = methodCatalog();
  const resolve = (id: string) => relatedMethods(methods, methods.find(m => m.id === id)!);
  const collect = resolve('baseframe.collect');
  expect(collect.peers).toHaveLength(4);
  expect(collect.contracts).toEqual([{ model: 'gds.collections.baseframeCollect', shared: [] }]);
  const preview = resolve('catalog.preview');
  expect(preview.contracts[0].shared.map(m => m.id)).toEqual(['analytics.preview', 'analytics.query']);
  const groups = methodGroups(methods);
  expect(groups.find(g => g.id === 'shared')?.items.map(m => m.id)).toEqual([
    'catalog.preview', 'catalog.evaluate', 'analytics.preview', 'analytics.query',
  ]);
  expect(groups.find(g => g.id === 'direct')?.items.map(m => m.id)).toEqual(examples.map(e => e.id));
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
