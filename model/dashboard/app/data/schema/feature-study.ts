import { z } from 'zod';

const name = z.enum(['double', 'quad', 'plus', 'report']);
export type FeatureName = z.infer<typeof name>;
const run = z.object({
  conflict: name.nullable(),
  downstream: z.array(name),
  admitted: z.array(name),
  refusals: z.array(z.object({
    feature: name, reason: z.enum(['contradicts-essence', 'depends-on-refused']), ground: z.string().min(1),
  })),
  columns: z.array(z.object({
    name: z.union([name, z.literal('value')]), values: z.array(z.number().int()).length(3),
  })).min(1),
});

export type FeatureRun = z.infer<typeof run>;

// Check the five recorded fits as one experiment. Only Rust computes
// dependencies, decides admission and evaluates the Feature expressions.
export const FeatureStudy = z.object({
  seed: z.string().min(1), conflictingMark: z.string().min(1),
  authored: z.array(name).length(4), order: z.array(name).length(4),
  links: z.array(z.object({ provider: name, feature: name, column: name })).length(3),
  cases: z.array(run).length(5),
}).refine(({ authored, order, links, cases }) => {
  if (new Set(authored).size !== 4 || new Set(order).size !== 4 ||
      new Set(cases.map(c => c.conflict)).size !== 5) return false;
  const edges = new Set(links.map(l => l.provider + '/' + l.feature));
  if (!['double/quad', 'quad/report', 'plus/report'].every(edge => edges.has(edge)) ||
      links.some(l => l.provider !== l.column || order.indexOf(l.provider) >= order.indexOf(l.feature))) return false;
  const baseline = cases.find(c => c.conflict === null)!;
  if (baseline.columns[0].values.join() !== '1,2,3') return false;
  return cases.every(({ conflict, admitted, downstream, refusals, columns }) => {
    const blocked = refusals.map(r => r.feature);
    const results = columns.map(c => c.name);
    return admitted.length + blocked.length === 4 && new Set([...admitted, ...blocked]).size === 4 &&
      (conflict === null ? !blocked.length : blocked.includes(conflict)) &&
      refusals.every(r => (r.feature === conflict) === (r.reason === 'contradicts-essence')) &&
      downstream.length === blocked.length - Number(conflict !== null) &&
      new Set(downstream).size === downstream.length && downstream.every(f => f !== conflict && blocked.includes(f)) &&
      links.every(l => !blocked.includes(l.provider) || blocked.includes(l.feature)) &&
      results.join() === ['value', ...order.filter(f => admitted.includes(f))].join() &&
      columns.every(c => c.values.join() === baseline.columns.find(b => b.name === c.name)?.values.join());
  });
}, 'The dependency graph, predicted impact, refusal grounds and surviving columns must agree.');
export type FeatureStudy = z.infer<typeof FeatureStudy>;

export function featureCase(study: FeatureStudy, key: string) {
  return study.cases.find(c => (c.conflict ?? 'none') === key);
}

export function featureRow(run: FeatureRun, index: number) {
  return Object.fromEntries(run.columns.map(c => [c.name, c.values[index]]));
}
