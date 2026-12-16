import { z } from 'zod';

// Doctrine 034 has two independent populations. Token IDs are local to each one.
const id = z.string().min(1);
const fingerprint = z.string().regex(/^[a-f0-9]{64}$/);
const plan = z.object({
  authored: id, optimized: id, result: fingerprint, replay: fingerprint,
});
const walks = z.object({
  nodes: z.array(z.object({ id, label: z.enum(['Token', 'Lemma']), form: id })).length(3),
  links: z.array(z.object({ id, source: id, target: id, kind: z.literal('HAS_LEMMA') })).length(3),
  rows: z.array(z.object({ token: id, first: id, lemma: id, second: id })).length(2),
  plan,
}).refine(({ rows, nodes, links }) => {
  const graph = new Map(nodes.map(n => [n.id, n]));
  const edges = new Map(links.map(l => [l.id, l]));
  return graph.size === 3 && edges.size === 3 && graph.get('t1')?.form === 'runs' &&
    new Set(links.map(l => l.source)).size === 2 && new Set(rows.map(r => r.first)).size === 2 &&
    links.every(l => graph.get(l.source)?.label === 'Token' && graph.get(l.target)?.label === 'Lemma') &&
    rows.every(r => r.token === 't1' && r.first !== r.second && [r.first, r.second].every(key =>
      edges.get(key)?.source === r.token && edges.get(key)?.target === r.lemma));
}, 'A walk must use distinct Links between the same Token and Lemma.');

const surprisal = z.object({
  tokens: z.array(z.object({ id, word: id })).length(8),
  rows: z.array(z.object({
    word: id, count: z.number().int().positive(), probability: z.number().positive().max(1),
    bits: z.number().nonnegative(), ids: z.array(id),
  })).min(1),
  plan,
}).refine(({ rows, tokens }) => {
  const words = new Map(tokens.map(t => [t.id, t.word]));
  const ids = rows.flatMap(r => r.ids);
  return words.size === tokens.length && new Set(ids).size === tokens.length && ids.length === tokens.length &&
    new Set(rows.map(r => r.word)).size === rows.length &&
    rows.every(r => r.count === r.ids.length && r.ids.every(key => words.get(key) === r.word)
      && r.probability === r.count / tokens.length && r.bits === Number((-Math.log2(r.probability)).toFixed(3)));
}, 'Each Token must contribute exactly once to the recorded unigram estimate.');

export const BaseFrameStudies = z.object({ walks, surprisal });
export type Studies = z.infer<typeof BaseFrameStudies>;
export type Study = keyof Studies;
