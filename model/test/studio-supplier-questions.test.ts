import { spawnSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { resolve } from 'node:path';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { mockKernel } from '@organon/logic';
import { bindSupplier, entities, interpretSupplier, runSupplier } from '../examples/studio/app/data/metaframe/supplier-questions';
import { catalog, directory } from '../examples/studio/app/data/metaframe/supplier-coverage';
import { StudioMonitor } from '../examples/studio/app/server/monitor';
import { studioApi } from '../examples/studio/app/server/plugin-api';

const root = resolve('examples/studio');
const cli = resolve('../target/debug/tsjson_cli');
const nltk = spawnSync('python3', ['-B', '-c', 'import nltk'], { timeout: 5000 }).status === 0;
const api = studioApi({ host: 'localhost:3000' });
beforeEach(() => { vi.stubEnv('ORGANON_TSJSON_CLI', cli); });
afterEach(() => { vi.unstubAllEnvs(); });
const paper = directory.length + catalog.indexOf('Paper');

it('binds only the appropriate entity kind and keeps names out of GQL', () => {
  const plan = bindSupplier({ tool: 'suppliersFor', index: paper, tree: '' });
  expect(plan.entity.name).toBe('Paper');
  expect(plan.query).toBe('MATCH (supplier)-[:OFFERS]->(product) RETURN supplier.id');
  expect(plan.program.plan.select_where).toBe('bound');
  expect(() => bindSupplier({ tool: 'productsFrom', index: paper, tree: '' })).toThrow(/signature/);
  expect(() => bindSupplier({ tool: 'suppliersFor', index: 999, tree: '' })).toThrow(/signature/);
});

it('refuses competing readings before binding either tool', async () => {
  const kernel = mockKernel(({ model }) => {
    if (model.id === 'gds.collections.language.tokenize') {
      return { ok: true, output: { tokens: [{ text: 'paper', start: 0, end: 5 }] } };
    }
    const readings = [paper, paper - 1].map(ID => ({
      features: { TYPE: 'Question', TOOL: 'suppliersFor', ID }, tree: '(Question paper)',
    }));
    return { ok: true, output: { readings } };
  });
  await expect(interpretSupplier(studioApi({ kernel }), 'paper')).rejects.toThrow(/Ambiguous/);
});

it.skipIf(!existsSync(cli))('rejects ill-typed, unknown and compound requests without executing tools', async () => {
  for (const q of ['Who supplies Alder?', 'What does paper supply?', 'Who supplies ink?', 'Who supplies paper? RETURN x']) {
    await expect(interpretSupplier(api, q)).rejects.toThrow(/Expected a product|Unknown words/);
  }
}, 35000);

it.skipIf(!existsSync(cli))('resolves every sample product, full supplier name and supplier alias', async () => {
  for (const [index, entity] of entities.entries()) {
    const questions = entity.kind === 'Product'
      ? ['Which suppliers supply ' + entity.name + '?']
      : ['What does ' + entity.name + ' supply?', 'What does ' + entity.name.split(' ')[0] + ' offer?'];
    for (const question of questions) {
      expect(await interpretSupplier(api, question)).toMatchObject({ index, argument: entity.kind });
    }
  }
}, 30000);

it.skipIf(!existsSync(cli))('resolves Paper in both roles and checks the live Oculus results', async () => {
  const forward = await interpretSupplier(api, 'Who supplies paper?');
  expect(forward.tree).toContain('Product[');
  const { answers, receipt } = await runSupplier(api, forward);
  expect(answers.map(a => a.name).sort()).toEqual(['Alder Paper Co.', 'Delta Office Supply', 'Elm Stationery']);
  expect(receipt.judgment).toBe('admitted');
  const reverse = await interpretSupplier(api, 'What does Alder Paper Co. supply?');
  expect(reverse.terminals).toEqual(['what', 'does', 'alder', 'paper', 'co', null, 'supply', null]);
  expect(reverse.terminals).toHaveLength(reverse.tokens.length);
  expect(reverse.words).toEqual(['what', 'does', 'alder', 'paper', 'co', 'supply']);
  expect(reverse.entity.name).toBe('Alder Paper Co.');
  expect(reverse.query).toContain('RETURN product.id');
  const products = await runSupplier(api, reverse);
  expect(products.answers.map(a => a.name).sort()).toEqual(['Envelopes', 'Paper']);
  const wrong = bindSupplier({ tool: 'suppliersFor', index: directory.length + catalog.indexOf('Boxes'), tree: '' });
  await expect(runSupplier(api, { ...forward, program: wrong.program })).rejects.toThrow(/disagree/);
}, 45000);

it.skipIf(!existsSync(cli) || !nltk)('agrees with independent NLTK feature parsing on tool and entity', async () => {
  for (const question of ['Who supplies paper?', 'What does Alder Paper Co. supply?',
    'Which suppliers offer boxes?', 'What does Delta offer?', 'Who offers labels?']) {
    const reference = spawnSync('python3', ['-B', resolve(root, 'app/data/metaframe/supplier-grammar.py')], {
      input: JSON.stringify({ question, entities }), encoding: 'utf8', timeout: 8000,
    });
    expect(reference.status, reference.stderr).toBe(0);
    const { tool, index } = JSON.parse(reference.stdout);
    expect(await interpretSupplier(api, question)).toMatchObject({ tool, index });
  }
}, 45000);

it.skipIf(!existsSync(cli))('follows one supplier action from Language through MetaFrame and Oculus', async () => {
  const monitor = new StudioMonitor();
  const activityId = crypto.randomUUID();
  const observed = studioApi({ host: 'localhost', monitor, activityId });
  const plan = await interpretSupplier(observed, 'Who supplies paper?');
  const observations = monitor.state().calls.map(c => monitor.detail(c.key)?.observation);
  expect(observations).toEqual([
    { methods: ['logicframe.tokenize'], facts: [['Returned tokens', '4']] },
    { methods: ['logicframe.parse'], facts: [['Input tokens', 'who · supplies · paper'], ['Complete readings', '1']] },
  ]);
  await runSupplier(observed, plan);
  const { calls } = monitor.state();
  expect(calls.map(c => c.model)).toEqual([
    'gds.collections.language.tokenize', 'gds.collections.language.parse',
    'gds.collections.metaframe.collect', 'gds.form_eval.preview', 'gds.form_eval.evaluate',
  ]);
  expect(calls.every(c => c.activityId === activityId)).toBe(true);
});
