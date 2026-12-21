import { z } from 'zod';
import { FeatureProposal } from '@organon/model/sdsl/analytics-sml';

const name = z.enum(['double', 'quad', 'plus', 'report']);
export type FeatureName = z.infer<typeof name>;
export const FeatureConflict = name.nullable();
const run = z.object({
  conflict: FeatureConflict,
  proposal: FeatureProposal,
  blockedBy: z.partialRecord(name, name),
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

// These checks protect selection and the integrity of repeated records.
// The Rust study verifies the Plan and the live Shell independently fits each proposal.
export const FeatureStudy = z.object({
  seed: z.string().min(1), conflictingMark: z.string().min(1),
  authored: z.array(name).length(4), order: z.array(name).length(4),
  links: z.array(z.object({ provider: name, feature: name, column: name })),
  cases: z.array(run).length(5),
}).refine(({ authored, order, cases }) => {
  if (new Set(authored).size !== authored.length || new Set(order).size !== order.length ||
      new Set(cases.map(c => c.conflict)).size !== cases.length) return false;
  const values = new Map<string, number[]>();
  return cases.every(({ proposal, downstream, blockedBy, columns }) => {
    if (proposal.features.length !== authored.length || proposal.features.some((f, i) => f.name !== authored[i]) ||
        columns[0].name !== 'value' || columns[0].values.join() !== proposal.values.join() ||
        new Set(downstream).size !== downstream.length ||
        downstream.length !== Object.keys(blockedBy).length || downstream.some(n => !blockedBy[n])) return false;
    return columns.every(c => {
      const previous = values.get(c.name);
      values.set(c.name, c.values);
      return !previous || previous.every((v, i) => v === c.values[i]);
    });
  });
}, 'Expected complete Feature selections and consistent copies of each recorded column.');
export type FeatureStudy = z.infer<typeof FeatureStudy>;

export function featureCase(study: FeatureStudy, key: string) {
  return study.cases.find(c => (c.conflict ?? 'none') === key);
}

export function featureRow(run: FeatureRun, index: number) {
  return Object.fromEntries(run.columns.map(c => [c.name, c.values[index]]));
}
