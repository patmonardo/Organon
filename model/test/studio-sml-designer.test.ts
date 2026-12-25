import { spawnSync } from 'node:child_process';
import { prepareMaxima, checkMaxima, fromMaxima, type Operation } from '../examples/studio/app/data/metaframe/maxima';
import { runMaxima } from '../examples/studio/app/data/metaframe/maxima-server';
import { expect, it } from 'vitest';
import { examples, calculate, inspectSchema, readSchema, sampleAt } from '../examples/studio/app/data/metaframe/sml';
import { at, derivative, difference, format } from '../examples/studio/app/data/metaframe/polynomial';

it('separates a symbolic identity from its illustrations and its HOL goal', () => {
  const d = readSchema(examples.pairs.source);
  expect(d.identical).toBe(true);
  expect(d.rsx).toContain('(lambda (x:real) (div (mul x (sub x 1)) 2))');
  expect(d.hol).toContain('!v_n:real. v_n >= &0 ==> ');
  expect(d.hol).toContain('CONV_TAC REAL_FIELD');
  expect(d.samples).toHaveLength(13);
  expect(d.samples[5]).toEqual({ x: 5, left: '5', right: '5', matches: true });
  const pairs = calculate(d, 'pairs n');
  expect(format(difference(pairs), 'n')).toBe('n');
  expect(format(derivative(pairs), 'n')).toBe('n − 1/2');
  expect(format(calculate(d, 'pairs(n+2) - pairs(n)'), 'n')).toBe('2n + 1');
  expect(at(calculate(d, '1/3 + 1/6'), 0).text).toBe('1/2');
  expect(at(calculate(d, 'n / (-2)'), 3).text).toBe('-3/2');
  expect(at(calculate(d, '-n² + 3 × n'), 4).text).toBe('-4');
});

it('shares a case across views and rebuilds both readings on a schema edit', () => {
  const source = examples.pairs.source;
  const original = inspectSchema(source).design!;
  const rsx = original.rsx;
  expect(sampleAt(original, 5)).toBe(original.samples[5]);
  expect(sampleAt(original, 6)).toMatchObject({ left: '6', right: '6' });
  expect(original.rsx).toBe(rsx);
  const changed = source.replace('n + 1', 'n + 2');
  const trial = inspectSchema(changed).design!;
  expect(trial.rsx).toContain('(pairs (add n 2))');
  expect(sampleAt(trial, 5)).toEqual({ x: 5, left: '11', right: '5', matches: false });
  const repaired = inspectSchema(changed.replace('= n', '= 2*n + 1')).design!;
  expect(repaired.identical).toBe(true);
  expect(sampleAt(repaired, 5)).toMatchObject({ left: '11', right: '11' });
  expect(sampleAt(readSchema(source.replace('≥ 0', '≥ 8')), 5)?.x).toBe(8);
  expect(sampleAt(readSchema(source.replace('≥ 0', '≥ 13')), 5)).toBeUndefined();
  expect(inspectSchema(source + ' +')).toEqual({ error: expect.stringContaining('Line 7') });
});

it('composes definitions and independently expands their bodies for HOL', () => {
  const d = readSchema(examples.cubes.source);
  expect(d.identical).toBe(true);
  expect(format(d.left.poly, d.name)).toBe('n³ + 3n² + 3n + 1');
  expect(d.hol).toContain('pow 3');
  expect(d.hol).not.toContain('triangle');
  const ascii = examples.squares.source.replace('→', '->').replace('λ', '\\').replace('≥', '>=');
  expect(readSchema(ascii).rsx).toEqual(readSchema(examples.squares.source).rsx);
});

it('reports a witness only inside the bounds, never promotes a passing sample to an identity', () => {
  const d = readSchema(examples.falseClaim.source);
  expect(d.counterexample).toEqual({ x: 2, left: '4', right: '2', matches: false });
  expect(d.hol.startsWith('g ')).toBe(true);
  for (const bound of ['t < 2', 't < 0']) {
    const trial = readSchema(examples.falseClaim.source.replace('claim', '  ' + bound + '\nclaim'));
    expect(trial.samples.every(s => s.matches)).toBe(true);
    expect(trial.counterexample).toBeUndefined();
    expect(trial.identical).toBe(false);
  }
});

it('validates declarations and rejects invalid, partial or excessively large arithmetic', () => {
  const d = readSchema(examples.pairs.source);
  for (const s of ['unknown(n)', 'n(n)', 'n/0', '1/n', 'n^25', 'n^-1', 'n^2^2', 'n.', 'pairs(n', 'n; bad',
    'n + ', '3'.repeat(33), 'n'.repeat(501), 'n^20 * n^20', '(9999999999^24)']) {
    expect(() => calculate(d, s), s).toThrow();
  }
  expect(() => readSchema(examples.pairs.source.replace('x *', 'n *'))).toThrow(/Line 3/);
  expect(() => readSchema(examples.pairs.source.replace('x *', 'pairs(x) *'))).toThrow(/Unknown/);
  expect(() => readSchema(examples.pairs.source.replace('n : real', 'n : bool'))).toThrow(/Line 2/);
  expect(() => readSchema(examples.pairs.source.replace('n ≥', 'z ≥'))).toThrow(/Line 5/);
  expect(() => readSchema(examples.pairs.source + '\nmore')).toThrow(/Line 8/);
});

it('keeps the original tree and inlines only validated arithmetic for Maxima', () => {
  const cmd = prepareMaxima(examples.pairs.source, 'pairs(n+1)-pairs(n)', 'ratsimp');
  expect(cmd.input).toBe('(sub (pairs (add n 1)) (pairs n))');
  expect(cmd.command).not.toContain('pairs');
  expect(checkMaxima(cmd, '$N')).toMatchObject({ matches: true, normalized: 'n' });
  expect(checkMaxima(cmd, '1').matches).toBe(false);
  const renamed = prepareMaxima(examples.falseClaim.source, 'square(t)', 'diff');
  expect(renamed.command).toContain('n^2');
  expect(checkMaxima(renamed, '((MTIMES SIMP) 2 $N)')).toMatchObject({ matches: true, reading: '(mul 2 t)' });
  expect(() => prepareMaxima(examples.pairs.source, 'n; quit()', 'factor')).toThrow();
  expect(() => prepareMaxima(examples.pairs.source, 'n', 'toString' as Operation)).toThrow();
});

it('reads Maxima operator headers, exact fractions and n-ary products without evaluating Lisp', () => {
  const expr = fromMaxima('((MTIMES SIMP FACTORED) ((RAT SIMP) 1 2) ((MPLUS SIMP IRREDUCIBLE) -1 $N) $N)', 'n');
  expect(expr.poly).toEqual(calculate(readSchema(examples.pairs.source), 'pairs(n)'));
  for (const s of ['((OTHER SIMP) $N)', '$X', '$N 1', '((MPLUS) 1)', '((RAT) 1 0)', '((RAT) $N 1)',
    '((MEXPT SIMP) $N 25)', '((MEXPT) $N -1)', '((MTIMES SIMP) 2 $N']) {
    expect(() => fromMaxima(s, 'n'), s).toThrow();
  }
});

it.skipIf(spawnSync('maxima', ['--version'], { timeout: 5000 }).status !== 0)(
  'checks real Maxima transformations against Studio arithmetic', async () => {
    for (const [op, formula] of [
      ['ratsimp', 'total(n+1) - total(n)'], ['expand', '-(n+1)^2/3'], ['factor', 'n^2-1'], ['diff', 'triangle(n)'],
    ] as const) {
      const result = await runMaxima(examples.cubes.source, formula, op);
      expect(result).toMatchObject({ matches: true });
    }
  }, 36000);
