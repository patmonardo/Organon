import { operations, type Design } from './sets';

// SML sources for the RSX Designer. Keep observations separate from the design.
export const examples = {
  intersection: 'Both',
  union: 'Either',
  difference: 'A only',
  symmetric: 'Exactly one',
} satisfies Record<Design['plan'], string>;

export function example(plan: Design['plan'], minimum = 2) {
  const { symbol } = operations[plan];
  return `(study Agreement
  (mark score >= ${minimum})

  (define together   := w[A ${symbol} B])
  (define vocabulary := w[A] ${symbol} w[B]))`;
}

export function functionExample(minimum = 2, plan: Design['plan'] = 'symmetric') {
  const name = { intersection: 'both', union: 'either', difference: 'onlyA', symmetric: 'one' }[plan];
  const body = plan === 'symmetric' ? '(x ∪ y) ∖ (x ∩ y)' : `x ${operations[plan].symbol} y`;
  return `(study TwoReadings
  (mark score >= ${minimum})
  (fun ${name}(x,y) := ${body})

  (define byToken := w[${name}(A,B)])
  (define byWord := ${name}(w[A],w[B])))`;
}
