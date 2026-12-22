import { z } from 'zod';
import { Expression, Program as DataFrame, Result as Table, expressionType, name, schemaOf as source } from './dataframe';

export const Pos = z.enum(['noun', 'verb']);
export type Pos = z.infer<typeof Pos>;
export const Tagger = z.strictObject({ id: name, pos: Pos });
export const Feature = z.strictObject({
  name,
  expr: z.union([z.strictObject({ len_chars: name }), Expression.omit({ alias: true })]),
  pos: Pos.optional(),
});
export type Feature = z.infer<typeof Feature>;
export const Plan = z.strictObject({
  select_where: name.optional(),
  project: z.array(name).min(1).max(32),
});
const program = z.strictObject({
  columns: DataFrame.shape.columns,
  model: Tagger,
  features: z.array(Feature).min(1).max(16),
  plan: Plan,
});
export type Program = z.infer<typeof program>;

// Prediction only. The Kernel decides which proposed Features appear.
export function schemaOf({ columns, features, plan }: Program) {
  const fields = new Map(source({ columns, steps: [] }).map(f => [f.name, f.dtype]));
  for (const { name, expr } of features) {
    if (fields.has(name)) throw new Error('Features must add new columns · ' + name);
    if ('len_chars' in expr) {
      // An absent text source is a meaningful admission experiment.
      if (fields.has(expr.len_chars) && fields.get(expr.len_chars) !== 'str') {
        throw new Error('len_chars requires a string column');
      }
      fields.set(name, 'i64');
    } else fields.set(name, expressionType(fields, expr));
  }
  if (plan.select_where && fields.get(plan.select_where) !== 'bool') {
    throw new Error('select_where requires a Boolean column');
  }
  if (new Set(plan.project).size !== plan.project.length) throw new Error('Duplicate projection');
  return plan.project.map(name => {
    const dtype = fields.get(name);
    if (!dtype) throw new Error('Unknown projection ' + name);
    return { name, dtype };
  });
}

export const Program = program.superRefine((input, ctx) => {
  try { schemaOf(input); }
  catch (error) { ctx.addIssue({ code: 'custom', message: error instanceof Error ? error.message : 'Invalid Plan' }); }
});

export const Result = z.strictObject({
  table: Table,
  admitted: z.array(name).max(16),
  refused: z.array(z.strictObject({
    feature: name, reason: z.string().min(1), ground: z.string(),
  })).max(16),
});
export type Result = z.infer<typeof Result>;
