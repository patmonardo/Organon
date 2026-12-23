import { expect, it, vi } from 'vitest';
import {
  baseFrame, checkReadings, initialDesign, markTokens, matchTokens, metaFrame, readings,
} from '../examples/studio/app/model/metaframe-sets';

it('uses Token identity for observations and spelling for their image', () => {
  expect(() => baseFrame.parse([readings[0], readings[0]])).toThrow(/unique/);
  const study = metaFrame(initialDesign).process(readings);
  expect(study.current?.result).toEqual(new Set(['t1']));
  expect(study.image).toEqual(new Set(['concept']));
  expect(study.words).toEqual(new Set(['concept', 'judgment']));
  expect(study.differences.map(m => m.value)).toEqual(['judgment']);
  const changed = metaFrame({ ...initialDesign, minimum: 1 }).process(readings);
  expect(changed.differences).toEqual([]);
});

it('distinguishes an ill-typed Plan from a well-typed empty result', () => {
  const mixed = metaFrame({ ...initialDesign, model: 'Mixed' });
  expect(mixed.refusal).toContain('Set<Token> ∩ Set<Word>');
  expect(mixed.process(readings).current).toBeNull();
  const empty = metaFrame(initialDesign).process(readings.slice(1));
  expect(empty.current?.result.size).toBe(0);
  expect(empty.words).toEqual(new Set(['judgment']));
});

it.each([
  ['intersection', ['concept'], ['concept', 'judgment']],
  ['union', ['concept', 'judgment', 'syllogism', 'form'], ['concept', 'judgment', 'syllogism', 'form']],
  ['difference', ['judgment', 'syllogism'], ['syllogism']],
  ['symmetric', ['judgment', 'syllogism', 'form'], ['syllogism', 'form']],
] as const)('compares the two orders of %s and image', (plan, after, before) => {
  const model = metaFrame({ ...initialDesign, model: 'Word', plan });
  const stage = model.process(readings);
  expect(stage.image).toEqual(new Set(after));
  expect(stage.current?.result).toEqual(new Set(before));
  expect(model.rsx).toContain('(' + plan + ' (image word A) (image word B))');
});

it('binds the matched rows by identity and rejects a changed observation or Feature', async () => {
  const reversed = [...readings].reverse();
  const rows = metaFrame(initialDesign).process(readings).rows.map(t => ({ ...t, selected: t.a && t.b }));
  const plan = { authored: 'test', optimized: 'test' };
  const collectBase = vi.fn(async () => ({ ok: true as const, output: {
    table: { rows: reversed, plan, columns: [] }, bindings: reversed.map(t => ({ t: t.id })),
  } }));
  const images = [
    { predicate: 'a', values: ['concept', 'judgment', 'syllogism'], preimage: ['t1', 't2', 't3', 't4'] },
    { predicate: 'b', values: ['form', 'judgment', 'concept'], preimage: ['t5', 't3', 't2', 't1'] },
    { predicate: 'selected', values: ['concept'], preimage: ['t1'] },
  ];
  const collect = vi.fn(async () => ({ ok: true as const, output: {
    images, admitted: ['a', 'b', 'selected'], refused: [], table: { rows, plan, columns: [] },
  } }));
  const run = () => checkReadings({ collectBase, collect }, readings, initialDesign);
  await run();
  expect(collectBase).toHaveBeenCalledWith(matchTokens(readings));
  expect(collect).toHaveBeenCalledWith(markTokens(reversed, 2, 'intersection'));
  images[0].preimage.splice(2, 1);
  await expect(run()).rejects.toThrow(/preimage/);
  images[0].preimage.push('t3');
  rows[0].selected = false;
  await expect(run()).rejects.toThrow(/disagree/);
  rows[0].selected = true;
  rows[0].a = false;
  await expect(run()).rejects.toThrow(/disagree/);
  reversed.pop();
  await expect(run()).rejects.toThrow(/different observations/);
  expect(collect).toHaveBeenCalledTimes(4);
});
