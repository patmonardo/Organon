import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';
import { buddhaWitness } from '../examples/studio/app/data/logicframe/dhatu';
import { ruleFor } from '../examples/studio/app/data/logicframe/grammar';
import { dhatuSource, runDhatu, parseDhatu } from '../examples/studio/app/server/dhatu';

const root = fileURLToPath(new URL('../../', import.meta.url));
const { draft } = dhatuSource(root);

it('parses the normalized verse and proves a common witness from the root semantics', async () => {
  const reply = await runDhatu(root, 'localhost', draft);
  if (!reply.ok) throw new Error(reply.error);
  expect(reply.result).toMatchObject({
    spans: [{ label: 'RELCL', start: 0, end: 6 }, { label: 'HOMAGE', start: 6, end: 9 },
      { label: 'ANNOUNCE', start: 9, end: 12 }],
    verseMatches: true, proved: true, goalTrue: true, semTrue: true,
  });
  expect(reply.result.trace).toContain('CLOSED');
  expect(reply.result.checks.map(c => c.truth)).toEqual([true, true, false, false]);
  expect(reply.result.checks.every(c => c.expected === c.truth)).toBe(true);
}, 12000);

it('keeps the commentary out of the tableau when the valuation changes', async () => {
  const request = { ...draft, goal: buddhaWitness };
  const before = await runDhatu(root, 'localhost', request);
  expect(before).toMatchObject({ ok: true, result: { proved: false, goalTrue: true } });
  const valuation = draft.valuation.replace('IsBuddha => {teacher}', 'IsBuddha => {}');
  const after = await runDhatu(root, 'localhost', { ...request, valuation });
  if (!after.ok) throw new Error(after.error);
  expect(after.result).toMatchObject({ proved: false, goalTrue: false, semTrue: true });
  expect(after.result.checks.filter(c => c.truth !== c.expected).map(c => c.name)).toEqual(['prose_identities']);
}, 20000);

it('rejects failed agreement, missing predicates and requests outside the local study', async () => {
  const grammar = draft.grammar.replace('REL[CASE=nom,NUM=sg', 'REL[CASE=nom,NUM=pl');
  expect(await runDhatu(root, 'localhost', { ...draft, grammar })).toMatchObject({ ok: false, error: /No complete parse/ });
  expect(await runDhatu(root, 'localhost', { ...draft, goal: 'Missing(teacher)' })).toMatchObject({ ok: false, error: /Missing in valuation/ });
  expect(await runDhatu(root, 'localhost', { ...draft, path: 'other.md' })).toMatchObject({ ok: false });
  expect(await runDhatu(root, 'example.org', draft)).toMatchObject({ ok: false });
}, 20000);

it('reads each branch of the feature grammar without a model, theories or proof goal', async () => {
  const { tokens, grammar } = draft;
  const words = tokens.split(/\s+/);
  const reply = await parseDhatu(root, 'localhost', { tokens, grammar });
  if (!reply.ok) throw new Error(reply.error);
  const { nodes, edges } = reply.result;
  expect(edges).toBeGreaterThan(nodes.length);
  expect(nodes).toHaveLength(18);
  expect(nodes[0]).toMatchObject({ label: 'S', start: 0, end: 12, sem: expect.stringContaining('BowedTo(speaker,x)') });
  const rules = nodes.map((_, i) => ruleFor(grammar, words, nodes, i)?.number);
  expect(rules.sort((a, b) => a! - b!)).toEqual(Array.from({ length: 18 }, (_, i) => i + 1));
  expect(nodes.find(n => n.label === 'REL')).toMatchObject({ start: 0, features: { CASE: 'nom', GEN: 'm', NUM: 'sg' } });
  expect(nodes.find(n => n.label === 'CORR')).toMatchObject({ start: 6, features: { CASE: 'dat', GEN: 'm', NUM: 'sg' }, sem: null });
  expect(nodes.filter(n => n.label === 'V').map(n => n.features.TENSE)).toEqual(['perfect', 'future']);
  expect(ruleFor(grammar + '\n' + grammar.split('\n')[1], words, nodes, 0)).toBeUndefined();
  expect(dhatuSource(root).lexicon.map(l => l.word)).toEqual(words);
}, 10000);
