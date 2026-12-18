// Declarative input and evidence for the token recognition study.
import { z } from 'zod';

export const rules = ['lowercase', 'strip_period', 'trim'] as const;
const rule = z.enum(rules);
export type Rule = z.infer<typeof rule>;
const setting = z.enum(['vary', 'on', 'off']);
const field = z.string().max(64).refine(s => s.trim().length > 0);
const token = field.refine(s => s === s.trim());
const occurrence = z.strictObject({ token, spelling: field, expected: field });
export const RecognitionStudy = z.strictObject({
  rules: z.record(rule, setting), test: rule,
  tokens: z.array(occurrence).min(1).max(24),
}).refine(s => s.rules[s.test] === 'vary' && new Set(s.tokens.map(t => t.token)).size === s.tokens.length);
export type RecognitionStudy = z.infer<typeof RecognitionStudy>;

const index = z.int().min(0).max(7);
export const RecognitionReview = z.object({
  study: RecognitionStudy, unit: z.literal('token'), response: z.literal('correct'),
  controls: z.tuple([z.literal('spelling'), z.literal('expected')]),
  trials: z.array(z.object({
    settings: z.record(rule, z.boolean()), admitted: z.array(z.string()).min(1).max(7),
  })).min(2).max(8),
});
export type RecognitionReview = z.infer<typeof RecognitionReview>;

const stage = z.literal('metaframe.sml.stage');
export const RecognitionReceipt = z.object({
  analysis: stage, artifactIds: z.tuple([stage]), input: z.null(), frame: z.literal('MetaFrame'),
  rowCount: z.int().min(1).max(24),
  facts: z.object({ mode: z.literal('Fit'), admitted: z.int(), refused: z.literal(0) }),
  experiment: z.object({
    study: RecognitionStudy, publishedTrial: index,
    factor: rule, verdict: z.enum(['Supported', 'Refuted', 'Undetermined']),
    observations: z.array(z.array(z.object({ token, candidate: z.string(), correct: z.boolean() })).min(1).max(24)).min(2).max(8),
    effects: z.array(z.object({ factors: z.array(rule).min(1).max(3), estimate: z.number().min(-1).max(1) })).min(1).max(7),
    comparisons: z.array(z.object({ token, from: index, to: index, changed: z.boolean() })).min(1).max(96),
  }),
});
export type RecognitionReceipt = z.infer<typeof RecognitionReceipt>;

// Display the proposed settings before connecting. Fit requires the Kernel
// to confirm the same complete crossing, with the first factor varying fastest.
export function draftMatrix(study: RecognitionStudy) {
  const varied = rules.filter(r => study.rules[r] === 'vary');
  return Array.from({ length: 2 ** varied.length }, (_, i) => ({
    settings: Object.fromEntries(rules.map(r => [r, study.rules[r] === 'vary'
      ? Boolean(i & (1 << varied.indexOf(r))) : study.rules[r] === 'on'])) as Record<Rule, boolean>,
  }));
}
