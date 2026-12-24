import { Program, type Expression, type Operator, type WindowProjection } from './schema';

type Literal = string | number | boolean;
type Series = ReturnType<typeof i64 | typeof f64 | typeof str | typeof bool>;
export const i64 = (values: (number | null)[]) => ({ dtype: 'i64', values } as const);
export const f64 = (values: (number | null)[]) => ({ dtype: 'f64', values } as const);
export const str = (values: (string | null)[]) => ({ dtype: 'str', values } as const);
export const bool = (values: (boolean | null)[]) => ({ dtype: 'bool', values } as const);
export const lit = (value: Literal) => value;

export function tbl_def(columns: Record<string, Series>): Program {
  return Program.parse({
    columns: Object.entries(columns).map(([name, series]) => ({ name, ...series })),
    steps: [],
  });
}

// Expression builders never cross the wire. A program carries plain TSJSON.
export class WindowExpr {
  constructor(readonly expression: WindowProjection) {}
  alias(name: string) { return new WindowExpr({ ...this.expression, alias: name }); }
}

export class Expr {
  constructor(readonly expression: Expression) {}
  private apply(op: Operator, value: Literal) {
    const { ops } = this.expression;
    if (ops.length >= 8) throw new Error('At most 8 operators per expression');
    return new Expr({ ...this.expression, ops: [...ops, { op, value }] });
  }
  eq(value: Literal) { return this.apply('eq', value); }
  ne(value: Literal) { return this.apply('ne', value); }
  gt(value: number) { return this.apply('gt', value); }
  ge(value: number) { return this.apply('ge', value); }
  lt(value: number) { return this.apply('lt', value); }
  le(value: number) { return this.apply('le', value); }
  add(value: number) { return this.apply('add', value); }
  sub(value: number) { return this.apply('sub', value); }
  mul(value: number) { return this.apply('mul', value); }
  div(value: number) { return this.apply('div', value); }
  alias(name: string) { return new Expr({ ...this.expression, alias: name }); }
  private window(window: WindowProjection['window']) {
    if (this.expression.alias !== undefined) throw new Error('Alias the window result instead of its input');
    return new WindowExpr({ input: this.expression, window });
  }
  mean() { return { over: (by: string) => this.window({ op: 'mean', by }) }; }
  count() { return { over: (by: string) => this.window({ op: 'count', by }) }; }
  shift(periods: number) {
    return { over: (by: string, order: string) => this.window({ op: 'shift', by, order, periods }) };
  }
}

export function col(column: string) { return new Expr({ column, ops: [] }); }

function append(frame: Program, step: Program['steps'][number]): Program {
  return Program.parse({ columns: frame.columns, steps: [...frame.steps, step] });
}
export function filter(frame: Program, predicate: Expr) {
  return append(frame, { op: 'filter', predicate: predicate.expression });
}
export function select(frame: Program, ...expressions: (Expr | WindowExpr)[]) {
  return append(frame, { op: 'select', expressions: expressions.map(e => e.expression) });
}
