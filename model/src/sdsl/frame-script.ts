import { z } from 'zod';
import { Program } from './dataframe/schema';

export const Script = z.string().min(1).max(50_000);

// Shared scalar, table and token grammar. Each Frame owns its function vocabulary.
export function frameScript(text: string) {
  Script.parse(text);
  const token = /\s+|\/\/[^\n]*|"(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*'|-?\d+(?:\.\d+)?(?:[eE][+-]?\d+)?|[A-Za-z_]\w*|[\[\]{}(),.:;=]|./gy;
  const tokens = [...text.matchAll(token)].filter(([s]) => !/^\s|^\/\//.test(s));
  let pos = 0;
  const peek = (offset = 0) => tokens[pos + offset]?.[0];
  const offset = () => tokens[pos]?.index ?? text.length;
  function fail(message: string): never {
    const line = text.slice(0, offset()).split('\n').length;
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
  function table() {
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
    return Program.parse({ columns, steps: [] });
  }
  const end = () => (tokens[pos - 1]?.index ?? 0) + (peek(-1)?.length ?? 0);
  return { peek, offset, end, fail, take, identifier, literal, scalar, list, table };
}
