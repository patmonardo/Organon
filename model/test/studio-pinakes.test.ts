import { expect, it } from 'vitest';
import { apiName } from '../src/sdsl/plugin-api';
import { formCatalogSchema } from '../src/sdsl/form-catalog';
import { formOperator } from '../src/sdsl/shell-component';
import { parseScript } from '../src/sdsl/baseframe';
import { operations } from '../examples/studio/plugin-api';
import { pinakes, registry } from '../examples/studio/app/data/pinakes';
import { coverageStudy, registrationStudy } from '../examples/studio/app/data/pinakes/baseframe';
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
  const study = registrationStudy();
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
