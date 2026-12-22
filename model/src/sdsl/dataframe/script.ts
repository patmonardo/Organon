// The Studio editor accepts DF declarations and calls only. No JavaScript
// evaluation, property lookup on user objects, imports, or host bindings.
import { z } from 'zod';
import { col, Expr, filter, select } from './functions';
import { Operator, Program } from './schema';

export const Script = z.string().min(1).max(50_000);

export const initialScript = `const df = tbl_def({
  id: i64([1, 2, 3]),
  score: f64([10, 25, 40]),
});

const high = col("score").gt(20);
const result = select(
  filter(df, high),
  col("id"),
  col("score").mul(2).alias("double"),
);`;

type Binding = Expr | Program;

export function parseScript(text: string): Program {
  Script.parse(text);
  const token = /\s+|\/\/[^\n]*|"(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*'|-?\d+(?:\.\d+)?(?:[eE][+-]?\d+)?|[A-Za-z_]\w*|[\[\]{}(),.:;=]|./gy;
  const tokens = [...text.matchAll(token)].filter(([s]) => !/^\s|^\/\//.test(s));
  const names = new Map<string, Binding>();
  let pos = 0;
  const peek = () => tokens[pos]?.[0];
  function fail(message: string): never {
    const line = text.slice(0, tokens[pos]?.index ?? text.length).split('\n').length;
    throw new Error('Line ' + line + ' · ' + message);
  }
  function take(expected?: string) {
    const s = peek();
    if (s === undefined || (expected && s !== expected)) fail('Expected ' + (expected ?? 'an expression'));
    pos++;
    return s;
  }
  function identifier() {
    if (!/^[A-Za-z_]\w*$/.test(peek() ?? '')) fail('Expected a name');
    return take();
  }
  function literal(): string | number | boolean | null {
    if (peek() === 'lit') {
      take(); take('(');
      const value = scalar();
      take(')');
      return value;
    }
    return scalar();
  }
  function scalar(): string | number | boolean | null {
    const s = take();
    if (s.startsWith("'")) return JSON.parse('"' + s.slice(1, -1).replace(/\\'/g, "'").replace(/"/g, '\\"') + '"');
    if (!/^["0-9-]|^(true|false|null)$/.test(s)) fail('Expected a scalar literal');
    return JSON.parse(s);
  }
  function list<T>(end: string, parse: () => T): T[] {
    const values: T[] = [];
    while (peek() !== end) {
      values.push(parse());
      if (peek() !== ',') break;
      take(',');
    }
    take(end);
    return values;
  }
  function expression(value: Binding): Expr {
    if (!(value instanceof Expr)) fail('Expected a column expression');
    return value;
  }
  function frame(value: Binding): Program {
    if (value instanceof Expr) fail('Expected a DataFrame');
    return value;
  }
  function parse(depth: number): Binding {
    if (depth > 32) fail('Too many nested calls');
    const name = identifier();
    let value: Binding;
    if (peek() !== '(') {
      value = names.get(name) ?? fail('Unknown binding ' + name);
    } else {
      take('(');
      switch (name) {
        case 'tbl_def': {
          take('{');
          const columns = list('}', () => {
            const key = /^['"]/.test(peek()) ? scalar() : identifier();
            take(':');
            const dtype = identifier();
            take('('); take('[');
            const values = list(']', scalar);
            take(')');
            return { name: key, dtype, values };
          });
          value = Program.parse({ columns, steps: [] });
          break;
        }
        case 'col': value = col(z.string().parse(scalar())); break;
        case 'filter': {
          const source = frame(parse(depth + 1));
          take(',');
          value = filter(source, expression(parse(depth + 1)));
          break;
        }
        case 'select': {
          const source = frame(parse(depth + 1));
          take(',');
          return select(source, ...list(')', () => expression(parse(depth + 1))));
        }
        default: fail('Unknown DF function ' + name);
      }
      if (peek() === ',') take(',');
      take(')');
    }
    while (peek() === '.') {
      take('.');
      const method = identifier();
      const expr = expression(value);
      take('(');
      const arg = literal();
      take(')');
      if (method === 'alias') value = expr.alias(z.string().parse(arg));
      else if (method === 'eq' || method === 'ne') {
        if (arg === null) fail('Expected a non-null value');
        value = expr[method](arg);
      } else {
        const op = Operator.safeParse(method);
        if (!op.success) fail('Unknown expression method ' + method);
        value = expr[op.data](z.number().parse(arg));
      }
    }
    return value;
  }
  let result: Binding | undefined;
  while (peek()) {
    const declaration = peek() === 'const';
    if (declaration) take('const');
    const name = declaration ? identifier() : undefined;
    if (name) {
      if (names.has(name)) fail('Duplicate binding ' + name);
      take('=');
    }
    result = parse(0);
    if (name) names.set(name, result);
    if (peek() === ';') take(';');
    else if (peek() && peek() !== 'const') fail('Expected a semicolon');
  }
  if (!result) fail('Enter a DataFrame program');
  return frame(result);
}
