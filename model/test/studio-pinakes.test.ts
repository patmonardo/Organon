import { expect, it } from 'vitest';
import { apiName } from '../src/sdsl/plugin-api';
import { formCatalogSchema } from '../src/sdsl/form-catalog';
import { formOperator } from '../src/sdsl/shell-component';
import { parseGql, parseScript } from '../src/sdsl/baseframe';
import { directorySources, findMethods, methodGroups, relatedMethods } from '../examples/studio/app/graphics/catalog/entries';
import { examples, frameExample, methodCatalog } from '../examples/studio/app/data/pinakes/methods';
import { runtimeContract } from '../examples/studio/app/model/runtime-contract';
import { operations } from '../examples/studio/plugin-api';
import { pinakes, registry } from '../examples/studio/app/data/pinakes';
import { directoryEntries } from '../examples/studio/app/data/pinakes/entries';
import { coverageStudy, entryStudy, registrationStudy, sharedMethodsStudy } from '../examples/studio/app/data/pinakes/baseframe';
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
