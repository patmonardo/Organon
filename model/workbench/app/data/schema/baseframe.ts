import { z } from 'zod';

// Doctrine 034 has two independent populations. Token IDs are local to each one.
const id = z.string().min(1);
const fingerprint = z.string().regex(/^[a-f0-9]{64}$/);
const field = z.object({ name: id, dtype: id });
const profile = z.array(field.extend({
  nulls: z.number().int().nonnegative(), distinct: z.number().int().nonnegative(),
})).min(1);
export type Profile = z.infer<typeof profile>;
const operations = z.array(z.object({
  kind: id, reads: z.array(id), fields: z.array(field),
})).min(1);
const plan = z.object({
  columns: profile,
  lazy: z.array(z.object({ kind: id, reads: z.array(id), expressions: z.array(id) })).min(1),
  resolvedOps: operations, optimizedOps: operations,
  authored: id, optimized: id, result: fingerprint, replay: fingerprint,
}).refine(({ columns, resolvedOps, optimizedOps }) => [resolvedOps, optimizedOps].every(([root]) =>
  root && root.fields.length === columns.length && root.fields.every((f, i) =>
    f.name === columns[i].name && f.dtype === columns[i].dtype)),
'Both Polars output schemas must agree with the collected DataFrame.');

const estimate = z.object({
  word: id, count: z.number().int().positive(), probability: z.number().positive().max(1),
  bits: z.number().nonnegative(), ids: z.array(id),
});

// The recording uses descriptive aliases for two projected columns and keeps
// the contributing Token IDs separately from the public DataFrame.
export function projectEstimate(row: z.infer<typeof estimate>) {
  return { word: row.word, n: row.count, p: row.probability, bits: row.bits };
}

function describes(columns: Profile, rows: Record<string, unknown>[]) {
  return rows.length > 0 && columns.length === Object.keys(rows[0]).length &&
    new Set(columns.map(c => c.name)).size === columns.length &&
    columns.every(c => {
      const values = rows.map(row => row[c.name]);
      return !values.includes(undefined) && c.nulls === values.filter(v => v === null).length &&
        c.distinct === new Set(values).size;
    });
}
const walks = z.object({
  sources: z.object({ nodes: profile, links: profile }),
  nodes: z.array(z.object({ id, label: z.enum(['Token', 'Lemma']), form: id })).length(3),
  links: z.array(z.object({ id, source: id, target: id, kind: z.literal('HAS_LEMMA') })).length(3),
  rows: z.array(z.object({ token: id, first: id, lemma: id, second: id })).length(2),
  plan,
}).refine(({ rows, nodes, links, sources, plan }) => {
  const graph = new Map(nodes.map(n => [n.id, n]));
  const edges = new Map(links.map(l => [l.id, l]));
  return describes(sources.nodes, nodes) && describes(sources.links, links) && describes(plan.columns, rows) &&
    graph.size === 3 && edges.size === 3 && graph.get('t1')?.form === 'runs' &&
    new Set(links.map(l => l.source)).size === 2 && new Set(rows.map(r => r.first)).size === 2 &&
    links.every(l => graph.get(l.source)?.label === 'Token' && graph.get(l.target)?.label === 'Lemma') &&
    rows.every(r => r.token === 't1' && r.first !== r.second && [r.first, r.second].every(key =>
      edges.get(key)?.source === r.token && edges.get(key)?.target === r.lemma));
}, 'A walk must use distinct Links between the same Token and Lemma.');

const surprisal = z.object({
  sources: z.object({ nodes: profile }),
  tokens: z.array(z.object({ id, label: z.literal('Token'), word: id })).length(8),
  rows: z.array(estimate).min(1),
  plan,
}).refine(frame => {
  const { rows, tokens, sources, plan } = frame;
  const words = new Map(tokens.map(t => [t.id, t.word]));
  const ids = rows.flatMap(r => r.ids);
  return describes(sources.nodes, tokens) &&
    describes(plan.columns, rows.map(projectEstimate)) &&
    words.size === tokens.length && new Set(ids).size === tokens.length && ids.length === tokens.length &&
    new Set(rows.map(r => r.word)).size === rows.length &&
    rows.every(r => r.count === r.ids.length && r.ids.every(key => words.get(key) === r.word)
      && r.probability === r.count / tokens.length && r.bits === Number((-Math.log2(r.probability)).toFixed(3)));
}, 'Each Token must contribute exactly once to the recorded unigram estimate.');

export const BaseFrameStudies = z.object({ walks, surprisal });
export type Studies = z.infer<typeof BaseFrameStudies>;
export type Study = keyof Studies;
