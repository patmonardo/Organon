import { expect, it } from 'vitest';
import { apiName } from '../src/sdsl/plugin-api';
import { formCatalogSchema } from '../src/sdsl/form-catalog';
import { formOperator } from '../src/sdsl/shell-component';
import { parseGql, parseScript } from '../src/sdsl/baseframe';
import { operations } from '../examples/studio/plugin-api';
import { pinakes, registry } from '../examples/studio/app/data/pinakes';
import { directoryEntries } from '../examples/studio/app/data/pinakes/entries';
import { coverageStudy, entryStudy, registrationStudy } from '../examples/studio/app/data/pinakes/baseframe';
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
