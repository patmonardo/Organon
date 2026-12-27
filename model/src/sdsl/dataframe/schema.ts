import { Collect as RawCollect, Program as RawProgram, type Column, type Expression, type WindowProjection } from '@organon/logic/dist/schema/dataframe.js';
export * from '@organon/logic/dist/schema/dataframe.js';

type DType = Column['dtype'];
export type Program = RawProgram;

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

function projectionType(fields: ReadonlyMap<string, DType>, expr: Expression | WindowProjection): DType {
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

export const Program = RawProgram.superRefine((input, ctx) => {
  try { schemaOf(input); }
  catch (error) { ctx.addIssue({ code: 'custom', message: error instanceof Error ? error.message : 'Invalid plan' }); }
});

// Validate authoring constraints even when an Agent submits TSJSON directly.
export const Collect = { ...RawCollect, call: RawCollect.call.extend({ program: Program }) };
