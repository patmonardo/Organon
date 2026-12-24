import { z } from 'zod';

export const name = z.string().max(64).regex(/^[A-Za-z_][A-Za-z_0-9]*$/).refine(n => n !== '__proto__', 'Reserved name');
const text = z.string().max(256);
const scalar = z.union([z.number(), text, z.boolean()]);
const cell = scalar.nullable();
export type Cell = z.infer<typeof cell>;

export const Field = z.object({ name: z.string().min(1), dtype: z.string().min(1) });
export const Profile = z.array(Field.extend({
  nulls: z.int().nonnegative(), distinct: z.int().nonnegative(),
})).min(1);
export type Profile = z.infer<typeof Profile>;

const column = <T extends string, S extends z.ZodType>(dtype: T, value: S) =>
  z.strictObject({ name, dtype: z.literal(dtype), values: z.array(value.nullable()).min(1).max(1000) });
export const Column = z.discriminatedUnion('dtype', [
  column('i64', z.int()), column('f64', z.number()), column('str', text), column('bool', z.boolean()),
]);
export type Column = z.infer<typeof Column>;
type DType = Column['dtype'];

export const Operator = z.enum(['eq', 'ne', 'gt', 'ge', 'lt', 'le', 'add', 'sub', 'mul', 'div']);
export type Operator = z.infer<typeof Operator>;
export const Expression = z.strictObject({
  column: name,
  ops: z.array(z.strictObject({ op: Operator, value: scalar })).max(8),
  alias: name.optional(),
});
export type Expression = z.infer<typeof Expression>;
const window = z.discriminatedUnion('op', [
  z.strictObject({ op: z.literal('mean'), by: name }),
  z.strictObject({ op: z.literal('count'), by: name }),
  z.strictObject({ op: z.literal('shift'), by: name, order: name, periods: z.int().min(-1000).max(1000) }),
]);
export const WindowProjection = z.strictObject({
  input: Expression.omit({ alias: true }), window, alias: name.optional(),
});
export type WindowProjection = z.infer<typeof WindowProjection>;
const projection = z.union([Expression, WindowProjection]);
const step = z.discriminatedUnion('op', [
  z.strictObject({ op: z.literal('filter'), predicate: Expression }),
  z.strictObject({ op: z.literal('select'), expressions: z.array(projection).min(1).max(32) }),
]);

const program = z.strictObject({ columns: z.array(Column).min(1).max(32), steps: z.array(step).max(16) });
export type Program = z.infer<typeof program>;

export function expressionType(fields: ReadonlyMap<string, DType>, expr: Expression): DType {
  let dtype = fields.get(expr.column);
  if (!dtype) throw new Error('Unknown column ' + expr.column);
  for (const { op, value } of expr.ops) {
    const numeric = dtype === 'i64' || dtype === 'f64';
    const scalarType = numeric ? 'number' : dtype === 'str' ? 'string' : 'boolean';
    if (typeof value !== scalarType || (!numeric && op !== 'eq' && op !== 'ne')) {
      throw new Error('Invalid ' + op + ' operand for ' + expr.column + ' (' + dtype + ')');
    }
    if (op === 'div' && value === 0) throw new Error('Division by zero');
    dtype = ['add', 'sub', 'mul', 'div'].includes(op) ? 'f64' : 'bool';
  }
  return dtype;
}

function projectionType(fields: ReadonlyMap<string, DType>, expr: z.infer<typeof projection>): DType {
  if (!('window' in expr)) return expressionType(fields, expr);
  const { window, input } = expr;
  const dtype = expressionType(fields, input);
  if (!fields.has(window.by)) throw new Error('Unknown window column ' + window.by);
  if (window.op === 'shift') {
    if (!fields.has(window.order)) throw new Error('Unknown window column ' + window.order);
    return dtype;
  }
  if (window.op === 'count') return 'i64';
  if (dtype !== 'i64' && dtype !== 'f64') throw new Error('Window mean requires numeric input');
  return 'f64';
}

// Each step sees only the preceding schema. The Kernel checks the same
// constraints independently before lowering to Polars.
export function schemaOf({ columns, steps }: Program) {
  let fields = new Map<string, DType>();
  for (const column of columns) {
    if (fields.has(column.name)) throw new Error('Duplicate column ' + column.name);
    if (column.values.length !== columns[0].values.length) throw new Error('Columns must have equal lengths');
    fields.set(column.name, column.dtype);
  }
  for (const step of steps) {
    if (step.op === 'filter') {
      if (step.predicate.alias !== undefined || expressionType(fields, step.predicate) !== 'bool') {
        throw new Error('Filter requires an unaliased Boolean expression');
      }
    } else {
      const next = new Map<string, DType>();
      for (const expr of step.expressions) {
        const key = expr.alias ?? ('input' in expr ? expr.input.column : expr.column);
        if (next.has(key)) throw new Error('Duplicate projection ' + key);
        next.set(key, projectionType(fields, expr));
      }
      fields = next;
    }
  }
  return Array.from(fields, ([name, dtype]) => ({ name, dtype }));
}

export const Program = program.superRefine((input, ctx) => {
  try { schemaOf(input); }
  catch (error) { ctx.addIssue({ code: 'custom', message: error instanceof Error ? error.message : 'Invalid plan' }); }
});

export function describes(columns: Profile, rows: Record<string, unknown>[]) {
  if (new Set(columns.map(c => c.name)).size !== columns.length ||
      rows.some(row => Object.keys(row).length !== columns.length)) return false;
  return columns.every(({ name, nulls, distinct }) => {
    const values = rows.map(row => row[name]);
    return !values.includes(undefined) && nulls === values.filter(v => v === null).length &&
      distinct === new Set(values).size;
  });
}

export const Result = z.strictObject({
  columns: z.array(Profile.element.extend({
    name, dtype: z.enum(['i64', 'f64', 'str', 'bool']),
  })).min(1).max(32),
  rows: z.array(z.record(name, cell)).max(1000),
  plan: z.strictObject({ authored: z.string().min(1), optimized: z.string().min(1) }),
}).refine(({ rows, columns }) => describes(columns, rows) &&
  columns.every(({ name, dtype }) => rows.every(row => {
    const v = row[name];
    return v === null || (dtype === 'i64' ? Number.isSafeInteger(v) : dtype === 'f64' ? typeof v === 'number'
      : dtype === 'str' ? typeof v === 'string' : typeof v === 'boolean');
  })), 'Result rows disagree with the Kernel column profile');
export type Result = z.infer<typeof Result>;
