import { z } from 'zod';

// The first interpretation has one unary predicate over document IDs.
export const Formula = z.enum(['all x.Long(x)', 'exists x.Long(x)']);
export const Program = z.strictObject({
  documents: z.array(z.string().max(4096)).min(1).max(256),
  threshold: z.int().min(0).max(4096),
  formulas: z.array(Formula).min(1).max(2),
});
export type Program = z.infer<typeof Program>;

export const Result = z.strictObject({
  rows: z.array(z.strictObject({
    id: z.string(), text: z.string(), length: z.int().nonnegative(), long: z.boolean(),
  })),
  claims: z.array(z.strictObject({ formula: Formula, truth: z.boolean() })),
});
export type Result = z.infer<typeof Result>;
