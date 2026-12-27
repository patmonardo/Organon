import { Collect as RawCollect, Program as RawProgram } from '@organon/logic/dist/schema/metaframe.js';
import { expressionType, schemaOf as source } from '../dataframe/schema';
export * from '@organon/logic/dist/schema/metaframe.js';

export { ModelInput as Model, FeatureInput as Feature, PlanInput as Plan } from '@organon/logic/dist/schema/metaframe.js';

// The SDK can author and reuse a design independently of an inline source.
const design = RawProgram.omit({ columns: true });
export type Logic = Omit<RawProgram, 'columns'>;
export type Program = RawProgram;

function checkLogic({ model, features, plan }: Logic) {
  if (!('pos' in model) && features.some(f => f.pos)) throw new Error('A part-of-speech mark requires a tagger');
  if (new Set(features.map(f => f.name)).size !== features.length) throw new Error('Duplicate Feature');
  if (new Set(plan.project).size !== plan.project.length) throw new Error('Duplicate projection');
  if (plan.image) {
    const { input, output, predicates } = plan.image;
    if (input === output || [input, output].some(key => key === 'is_member' || !plan.project.includes(key))) {
      throw new Error('image requires distinct projected text columns other than is_member');
    }
    if (new Set(predicates).size !== predicates.length || predicates.some(key => !plan.project.includes(key))) {
      throw new Error('image requires distinct projected Boolean predicates');
    }
  }
}

export const Logic = design.superRefine((input, ctx) => {
  try { checkLogic(input); }
  catch (error) { ctx.addIssue({ code: 'custom', message: error instanceof Error ? error.message : 'Invalid Logic' }); }
});

// Source fields and earlier proposals visible at a Feature or at the Plan.
// The Kernel decides which proposals actually appear.
export function fieldsOf({ columns, features }: Pick<Program, 'columns' | 'features'>, before = features.length) {
  if (!Number.isInteger(before) || before < 0 || before > features.length) throw new Error('Unknown Feature position');
  const fields = new Map(source({ columns, steps: [] }).map(f => [f.name, f.dtype]));
  for (const { name, expr } of features.slice(0, before)) {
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
  return fields;
}

export function schemaOf(input: Program) {
  checkLogic(input);
  const { plan } = input;
  const fields = fieldsOf(input);
  if (plan.select_where && fields.get(plan.select_where) !== 'bool') {
    throw new Error('select_where requires a Boolean column');
  }
  if (plan.image) {
    const { input, output, predicates } = plan.image;
    if ([input, output].some(key => fields.get(key) !== 'str')) {
      throw new Error('image requires distinct projected text columns other than is_member');
    }
    if (predicates.some(key => fields.get(key) !== 'bool')) {
      throw new Error('image requires distinct projected Boolean predicates');
    }
  }
  return plan.project.map(name => {
    const dtype = fields.get(name);
    if (!dtype) throw new Error('Unknown projection ' + name);
    return { name, dtype };
  });
}

export const Program = RawProgram.superRefine((input, ctx) => {
  try { schemaOf(input); }
  catch (error) { ctx.addIssue({ code: 'custom', message: error instanceof Error ? error.message : 'Invalid Plan' }); }
});

// Validate authoring constraints even when an Agent submits TSJSON directly.
export const Collect = { ...RawCollect, call: RawCollect.call.extend({ program: Program }) };
