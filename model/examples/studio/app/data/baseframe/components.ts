import { Idea, Program } from '@sdk/sdsl/baseframe';
import type { Cell, Column } from '@sdk/sdsl/dataframe';

export const components = Object.values(Idea.logic);
export type ComponentName = typeof components[number];
export const titles = { node: 'Node', link: 'Link', path: 'Path' };
export function componentHref(name: ComponentName) {
  return '/baseframe?component=' + name;
}

export type Source = 'node' | 'link';
export type Fields = Record<string, string | null>;
export const required = { node: ['id', 'label'], link: ['id', 'source', 'target', 'kind'] };

export function columns(program: Program, source: Source): Column[] {
  if (source === 'node') return program.nodes;
  return program.links.length ? program.links : required.link.map(name => ({ name, dtype: 'str', values: [] }));
}

export function rowFields(table: Column[], index: number): Fields {
  return Object.fromEntries(table.map(({ name, values }) => {
    const value = values[index];
    return [name, value == null ? null : String(value)];
  }));
}

function cell(column: Column, value: string | null): Cell {
  if (value === null || column.dtype === 'str') return value;
  if (column.dtype === 'bool' && (value === 'true' || value === 'false')) return value === 'true';
  if (column.dtype !== 'bool' && /^-?(?:\d+\.?\d*|\.\d+)(?:e[+-]?\d+)?$/i.test(value)) {
    const number = Number(value);
    if (column.dtype === 'i64' ? Number.isSafeInteger(number) : Number.isFinite(number)) return number;
  }
  throw new Error('Expected ' + column.dtype + ' in ' + column.name);
}

// A row edit is atomic. Keep endpoint references and exact Node matches in
// sync on rename. Never silently cascade a deletion through the Link table.
export function editRow(program: Program, source: Source, index: number, fields: Fields | null) {
  const table = columns(program, source);
  const size = table[0].values.length;
  if (!Number.isInteger(index) || index < 0 || index > size || (!fields && index === size)) throw new Error('Unknown row');
  const before = table.find(c => c.name === 'id')!.values[index];
  if (fields) {
    for (const key of required[source]) if (!fields[key]?.trim()) throw new Error('Enter a value for ' + key);
  } else if (size === 1) {
    if (source === 'node') throw new Error('Keep at least one Node.');
    if (program.path.links.length) throw new Error('Change Path to a Node match before removing the last Link.');
    return Program.parse({ ...program, links: [] });
  }
  const changed = table.map(c => {
    const values: Cell[] = [...c.values];
    if (fields) values[index] = cell(c, fields[c.name]);
    else values.splice(index, 1);
    return { ...c, values };
  });
  if (source === 'link') return Program.parse({ ...program, links: changed });
  const next = { ...program, nodes: changed };
  if (!before || before === fields?.id) return Program.parse(next);
  const links = program.links.map(c => {
    if (c.name !== 'source' && c.name !== 'target') return c;
    if (!fields) {
      if (c.values.some(id => id === before)) throw new Error('Remove or redirect the Links using this Node first.');
      return c;
    }
    return { ...c, values: c.values.map(id => id === before ? fields.id : id) };
  });
  const rename = (n: Program['path']['start']) => {
    if (n.identity !== before) return n;
    if (!fields) throw new Error('Remove the Node id from Path first.');
    return { ...n, identity: fields.id };
  };
  const path = { ...program.path, start: rename(program.path.start),
    links: program.path.links.map(h => ({ ...h, target: rename(h.target) })) };
  return Program.parse({ ...next, links, path });
}
