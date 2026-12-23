import { z } from 'zod';
import { Expression, Program as DataFrame, Result as Table, expressionType, name, schemaOf as source } from './dataframe';

export const Pos = z.enum(['noun', 'verb']);
export type Pos = z.infer<typeof Pos>;
export const Tagger = z.strictObject({ id: name, pos: Pos });
export const SetOperation = z.enum(['intersection', 'union', 'difference', 'symmetric']);
export type SetOperation = z.infer<typeof SetOperation>;
export const Feature = z.strictObject({
  name,
  expr: z.union([
    z.strictObject({ len_chars: name }),
    z.strictObject({ set_op: SetOperation, left: name, right: name }),
    Expression.omit({ alias: true }),
  ]),
  pos: Pos.optional(),
});
export type Feature = z.infer<typeof Feature>;
export const Plan = z.strictObject({
  select_where: name.optional(),
  image: z.strictObject({
    input: name, output: name, relation: z.literal(true).optional(),
    predicates: z.array(name).min(1).max(16),
  }).optional(),
  project: z.array(name).min(1).max(32),
});
const program = z.strictObject({
  columns: DataFrame.shape.columns,
  model: z.union([Tagger, z.strictObject({ id: name })]),
  features: z.array(Feature).min(1).max(16),
  plan: Plan,
});
export type Program = z.infer<typeof program>;

// Prediction only. The Kernel decides which proposed Features appear.
export function schemaOf({ columns, model, features, plan }: Program) {
  const fields = new Map(source({ columns, steps: [] }).map(f => [f.name, f.dtype]));
  for (const { name, expr, pos } of features) {
    if (pos && !('pos' in model)) throw new Error('A part-of-speech mark requires a tagger');
    if (fields.has(name)) throw new Error('Features must add new columns · ' + name);
    if ('len_chars' in expr) {
      // An absent text source is a meaningful admission experiment.
      if (fields.has(expr.len_chars) && fields.get(expr.len_chars) !== 'str') {
        throw new Error('len_chars requires a string column');
      }
      fields.set(name, 'i64');
    } else if ('set_op' in expr) {
      if (fields.get(expr.left) !== 'bool' || fields.get(expr.right) !== 'bool') {
        throw new Error('set_op requires two Boolean columns');
      }
      fields.set(name, 'bool');
    } else fields.set(name, expressionType(fields, expr));
  }
  if (plan.select_where && fields.get(plan.select_where) !== 'bool') {
    throw new Error('select_where requires a Boolean column');
  }
  if (new Set(plan.project).size !== plan.project.length) throw new Error('Duplicate projection');
  if (plan.image) {
    const { input, output, predicates } = plan.image;
    if (input === output || [input, output].some(key =>
      key === 'is_member' || !plan.project.includes(key) || fields.get(key) !== 'str')) {
      throw new Error('image requires distinct projected text columns other than is_member');
    }
    if (new Set(predicates).size !== predicates.length ||
      predicates.some(key => !plan.project.includes(key) || fields.get(key) !== 'bool')) {
      throw new Error('image requires distinct projected Boolean predicates');
    }
  }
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
  images: z.array(z.strictObject({
    predicate: name,
    values: z.array(z.string().max(256)).max(1000),
    preimage: z.array(z.string().max(256)).max(1000),
  })).min(1).max(16).optional(),
  admitted: z.array(name).max(16),
  refused: z.array(z.strictObject({
    feature: name, reason: z.string().min(1), ground: z.string(),
  })).max(16),
});
export type Result = z.infer<typeof Result>;
