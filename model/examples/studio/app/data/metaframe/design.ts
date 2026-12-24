import type { Studies } from '@/schema/baseframe';

// Two thought experiments over the projected rows of Doctrine 034.
// These rules belong to the study. They do not issue Kernel judgments.
export type Walks = Studies['walks']['rows'];
export type Estimates = Studies['surprisal']['rows'];

export type WalkDesign = {
  unit: 'token' | 'walk';
  minimum: 1 | 2;
  plan: 'group' | 'keep';
};

export const initialWalk: WalkDesign = { unit: 'token', minimum: 2, plan: 'group' };

export function countWalks(rows: Walks, { unit, minimum, plan }: WalkDesign) {
  const keys = rows.map(r => unit === 'token' ? r.token : `${r.token} · ${r.first} → ${r.lemma} ← ${r.second}`);
  const groups = new Map<string, number[]>();
  keys.forEach((key, i) => {
    const group = groups.get(key);
    if (group) group.push(i);
    else groups.set(key, [i]);
  });

  // A window preserves each witness. A grouping returns one row per key.
  const output = (plan === 'group' ? [...groups.keys()] : keys).map(key => {
    const sources = groups.get(key)!;
    return { key, sources, count: sources.length, supported: sources.length >= minimum };
  });
  const repeated = plan === 'keep' && output.find(row => row.count > 1);
  const refusal = repeated
    ? `The key ${repeated.key} occurs ${repeated.count} times. The Model requires one row per key.`
    : null;
  return { output: refusal ? [] : output, refusal };
}

export type MeasureDesign = {
  measure: 'bits' | 'p';
  field: 'bits' | 'p';
  plan: 'read' | 'log';
};

export const initialMeasure: MeasureDesign = { measure: 'bits', field: 'p', plan: 'log' };

export function measureWords(rows: Estimates, { measure, field, plan }: MeasureDesign) {
  const outputUnit = plan === 'log' ? 'bits' : field;
  // The logarithm here is defined on probabilities. Even 1 bit is not a probability.
  const refusal = plan === 'log' && field !== 'p'
    ? 'The input to −log₂ must be a probability. The bits column already holds surprisal.'
    : outputUnit !== measure
      ? measure === 'bits'
        ? 'The Plan returns probabilities. The Model requires surprisal in bits.'
        : 'The Plan returns bits. The Model requires a probability.'
      : null;
  const output = refusal ? [] : rows.map((row, i) => {
    const x = field === 'p' ? row.probability : row.bits;
    const value = plan === 'log' ? Number((-Math.log2(x)).toFixed(3)) : x;
    return { key: row.word, sources: [i], value };
  });
  return { output, refusal };
}
