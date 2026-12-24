import { expect, it } from 'vitest';
import { example, functionExample } from '../examples/studio/app/data/metaframe';
import { evaluateStudy } from '../examples/studio/app/data/metaframe/rsx';
import { metaFrame, readings } from '../examples/studio/app/data/metaframe/sets';

it('reads the two definitions independently and accepts typed operator shortcuts', () => {
  const source = example('intersection');
  const run = (text: string) => evaluateStudy(text, readings);
  expect(run(source).differences).toEqual(['judgment']);
  const edited = run(source.replace('w[A ∩ B]', 'w[A] & w[B]').replace('together', 'shared'));
  expect(edited.results[0].name).toBe('shared');
  expect(edited.differences).toEqual([]);
  expect(run(source.replace('>= 2', '≥ 1')).differences).toEqual([]);
  expect(run(source.replace('∩', '|')).differences).toEqual(['syllogism', 'form']);
});

it.each([
  ['intersection', '&'], ['union', '|'], ['difference', '-'], ['symmetric', '^'],
] as const)('matches the %s example to its keyboard version', (plan, key) => {
  const preset = evaluateStudy(example(plan), readings);
  const typed = evaluateStudy(example('intersection').replaceAll('∩', key), readings);
  expect(typed.rsx).toEqual(preset.rsx);
  for (const minimum of [1, 2] as const) {
    const reference = metaFrame({ model: 'Token', minimum, plan }).process(readings);
    const study = evaluateStudy(example(plan, minimum), readings);
    expect(study.results.map(r => r.values)).toEqual([reference.image, reference.words]);
  }
});

it('withholds a comparison for broken source or an unknown expression', () => {
  const source = example('intersection');
  for (const text of [source.slice(0, -1), source.replace('>= 2', '>= 3'),
    source.replace('vocabulary', 'together'), source.replace('w[A ∩ B]', 'w[A] ∩ B'),
    source + '\nalert(1)', source.replace('w[A ∩ B]', 'process.exit()')]) {
    expect(() => evaluateStudy(text, readings)).toThrow();
  }
});

it('shows exactly where projection occurs in the two RSX expressions', () => {
  const { rsx } = evaluateStudy(example('intersection'), readings);
  expect(rsx.replace(/\s+/g, ' ')).toBe(
    '(study Agreement (mark (>= score 2)) (define together (image w (intersection A B))) ' +
    '(define vocabulary (intersection (image w A) (image w B))))',
  );
});

it('holds the expression fixed when the readers come to agree on the first occurrence', () => {
  const source = example('intersection');
  const shared = readings.map(r => r.id === 't2' ? { ...r, second: 2 as const } : r);
  const study = evaluateStudy(source, shared);
  expect(study.rsx).toBe(evaluateStudy(source, readings).rsx);
  expect(study.differences).toEqual([]);
  expect(study.results[0].values).toEqual(new Set(['concept', 'judgment']));
});

it('uses earlier names, intersection precedence and explicit grouping', () => {
  const source = example('intersection').replace('w[A] ∩ w[B]', 'w[A] | w[B] & together');
  const study = evaluateStudy(source, readings);
  expect(study.results[1].values).toEqual(new Set(['concept', 'judgment', 'syllogism']));
  expect(study.results[1].term).toEqual(['union', ['image', 'w', 'A'], ['intersection', ['image', 'w', 'B'], 'together']]);
  const grouped = source.replace('w[A] | w[B]', '(w[A] | w[B])');
  expect(evaluateStudy(grouped, readings).differences).toEqual([]);
});

it('identifies the definition with a type error, unknown name or unbalanced group', () => {
  const source = example('intersection');
  for (const formula of ['w[A] ∩ B', 'w[together]', 'vocabulary', 'missing', 'A & B', 'w[A', '(w[A]', 'w[A] w[B]']) {
    expect(() => evaluateStudy(source.replace('w[A] ∩ w[B]', formula), readings)).toThrow(/Line 5/);
  }
  expect(() => evaluateStudy(source.replace('together', 'A'), readings)).toThrow(/already in use/);
});

it('infers one polymorphic set function and preserves the tokens behind the projection', () => {
  const study = evaluateStudy(functionExample(), readings);
  expect(study.signature).toBe('Set<α> × Set<α> → Set<α>');
  expect(study.rsx.replace(/\s+/g, ' ')).toContain(
    '(define one (lambda (x y) (difference (union x y) (intersection x y))))',
  );
  expect(study.rsx).toContain('(image w (one A B))');
  expect(study.rsx).toContain('(one (image w A) (image w B))');
  expect(study.results[0].tokens).toEqual(['t2', 't3', 't4', 't5']);
  expect(study.results[1].tokens).toBeUndefined();
  expect(study.differences).toEqual(['judgment']);
});

it('infers constraints from the function body, including independent types and nested calls', () => {
  const program = functionExample();
  const body = '(x ∪ y) ∖ (x ∩ y)';
  const projection = program.replace(body, 'w[x] & y').replace('w[one(A,B)]', 'one(A,w[B])')
    .replace('one(w[A],w[B])', 'one(B,w[A])');
  expect(evaluateStudy(projection, readings).signature).toBe('Set<Token> × Set<Word> → Set<Word>');
  const independent = program.replace(body, 'x').replace('one(A,B)', 'one(one(A,B),w[B])');
  expect(evaluateStudy(independent, readings).signature).toBe('Set<α> × Set<β> → Set<α>');
  expect(evaluateStudy(independent, readings).differences).toEqual([]);
});

it('rejects ill-typed or recursive functions and prevents capture of a later name', () => {
  const program = functionExample();
  for (const body of ['x & w[x]', 'one(x,y)', 'x & byToken']) {
    expect(() => evaluateStudy(program.replace('(x ∪ y) ∖ (x ∩ y)', body), readings)).toThrow(/Line 3/);
  }
  for (const call of ['one(A,w[B])', 'other(A,B)', 'one(A)', 'one(A,B,A)']) {
    expect(() => evaluateStudy(program.replace('one(A,B)', call), readings)).toThrow(/Line 5/);
  }
  expect(() => evaluateStudy(program.replace('one(x,y)', 'one(x,x)'), readings)).toThrow(/distinct/);
});

it.each([
  ['intersection', 2], ['union', 0], ['difference', 4], ['symmetric', 6],
] as const)('checks all 16 marking patterns against MetaFrame for %s', (plan, different) => {
  for (const minimum of [1, 2] as const) {
    const study = evaluateStudy(functionExample(minimum, plan), readings);
    const variants = study.vary('judgment');
    expect(variants.filter(v => v.current).map(v => v.base)).toEqual([readings]);
    expect(new Set(variants.map(v => [v.a, v.b].join('/'))).size).toBe(16);
    expect(variants.filter(v => v.differences.length)).toHaveLength(different);
    for (const { base, differences } of variants) {
      expect(base.filter(r => r.word !== 'judgment')).toEqual(readings.filter(r => r.word !== 'judgment'));
      const reference = metaFrame({ model: 'Token', minimum, plan }).process(base);
      expect(differences).toEqual(reference.differences.map(m => m.value));
      const replay = evaluateStudy(functionExample(minimum, plan), base);
      expect(replay.results.map(r => r.values)).toEqual([reference.image, reference.words]);
    }
  }
});
