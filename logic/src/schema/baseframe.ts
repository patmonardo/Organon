import { z } from 'zod';
import { Column, name, Result as Table, schemaOf as tableSchema } from './dataframe';

const constraint = z.strictObject({
  name, value: z.union([z.string().max(256), z.boolean(), z.number(), z.null()]),
});
export const Node = z.strictObject({
  variable: name, label: name.optional(), identity: z.string().min(1).max(256).optional(),
  properties: z.array(constraint).min(1).max(31).optional(),
});
export type Node = z.infer<typeof Node>;
export const Hop = z.strictObject({
  variable: name, direction: z.enum(['incoming', 'outgoing']), kind: name.optional(), target: Node,
});
export type Hop = z.infer<typeof Hop>;
// Inline TSJSON transport only. Rust checks the actual graph expansion before joining.
export const maxInlineHops = 8;
const field = z.strictObject({ variable: name, property: name });
export const ComparisonOp = z.enum(['=', '<>', '<', '<=', '>', '>=']);
const comparison = z.strictObject({
  left: field, op: ComparisonOp, right: z.union([field, constraint.shape.value]),
});
export type Comparison = z.infer<typeof comparison>;
const path = z.strictObject({
  start: Node, links: z.array(Hop).max(maxInlineHops), where: z.array(comparison).max(8).optional(),
});
const projection = field.extend({ alias: name, aggregate: z.literal('count').optional() });
const sortKey = z.strictObject({ key: z.union([name, field]), descending: z.boolean() });
export type SortKey = z.infer<typeof sortKey>;
const program = z.strictObject({
  nodes: z.array(Column).min(1).max(32), links: z.array(Column).max(32),
  path, returns: z.array(projection).min(1).max(32),
  distinct: z.boolean().optional(), orderBy: z.array(sortKey).min(1).max(32).optional(),
  limit: z.int().min(0).max(0xffff_ffff).optional(),
});
export type Program = z.infer<typeof program>;
export type Path = Program['path'];
export type Projection = Program['returns'][number];

function strings(columns: Column[], key: string) {
  const column = columns.find(c => c.name === key);
  if (column?.dtype !== 'str' || !column.values.every((v): v is string => !!v)) {
    throw new Error('Expected nonempty strings in ' + key);
  }
  return column.values;
}

function identities(columns: Column[], kind: string) {
  tableSchema({ columns, steps: [] });
  const ids = strings(columns, 'id');
  if (new Set(ids).size !== ids.length) throw new Error('Duplicate ' + kind + ' id');
  return new Set(ids);
}

export function schemaOf({ nodes, links, path, returns, distinct, orderBy }: Program) {
  const ids = identities(nodes, 'Node');
  strings(nodes, 'label');
  if (links.length) {
    identities(links, 'Link');
    strings(links, 'kind');
    for (const key of ['source', 'target']) {
      for (const id of strings(links, key)) if (!ids.has(id)) throw new Error('Unknown ' + key + ' Node ' + id);
    }
  } else if (path.links.length) throw new Error('A walk requires a Link table');

  for (const pattern of [path.start, ...path.links.map(h => h.target)]) {
    const seen = new Set<string>();
    for (const { name, value } of pattern.properties ?? []) {
      if (name === 'id') throw new Error('Use with_identity for a Node id');
      if (seen.has(name)) throw new Error('Duplicate Node property ' + name);
      seen.add(name);
      const field = nodes.find(c => c.name === name);
      if (!field) throw new Error('Unknown Node property ' + name);
      if (value !== null && !(field.dtype === 'i64' ? Number.isSafeInteger(value)
        : field.dtype === 'f64' ? typeof value === 'number'
        : field.dtype === 'str' ? typeof value === 'string' : typeof value === 'boolean')) {
        throw new Error('Expected ' + field.dtype + ' or null for Node property ' + name);
      }
    }
  }
  const sources = new Map([[path.start.variable, nodes]]);
  for (const { variable, target } of path.links) {
    if (sources.has(variable)) throw new Error('Expected a fresh Link variable ' + variable);
    sources.set(variable, links);
    if (sources.get(target.variable) === links) throw new Error('Node and Link variables cannot overlap');
    sources.set(target.variable, nodes);
  }
  function resolve({ variable, property }: Comparison['left']) {
    const field = sources.get(variable)?.find(c => c.name === property);
    if (!field) throw new Error('Unknown graph property ' + variable + '.' + property);
    return field.dtype;
  }
  function dtype(ref: Comparison['left']) {
    const type = resolve(ref);
    return type === 'str' ? 'string' : type === 'bool' ? 'boolean' : 'number';
  }
  for (const { left, op, right } of path.where ?? []) {
    const type = dtype(left);
    if (right !== null && (typeof right === 'object' ? dtype(right) : typeof right) !== type) {
      throw new Error('Expected ' + type + ' in comparison with ' + left.variable + '.' + left.property);
    }
    if (op !== '=' && op !== '<>' && (type !== 'number' || right === null)) {
      throw new Error('Ordered WHERE comparisons require numbers');
    }
  }
  const aliases = new Set<string>();
  const counting = returns.some(p => p.aggregate);
  if (counting && (distinct || returns.every(p => p.aggregate))) {
    throw new Error('COUNT requires a grouping key and cannot use RETURN DISTINCT');
  }
  const fields = returns.map(({ variable, property, alias, aggregate }) => {
    const dtype = resolve({ variable, property });
    if (aliases.has(alias)) throw new Error('Duplicate projection ' + alias);
    aliases.add(alias);
    return { name: alias, dtype: aggregate ? 'i64' as const : dtype };
  });
  for (const { key } of orderBy ?? []) {
    if (typeof key === 'string') {
      if (!aliases.has(key)) throw new Error('Unknown ORDER BY alias ' + key);
    } else {
      if (counting) throw new Error('ORDER BY after grouped WITH requires an alias');
      resolve(key);
      if (distinct && !returns.some(p => p.variable === key.variable && p.property === key.property)) {
        throw new Error('ORDER BY after DISTINCT requires a projected key');
      }
    }
  }
  return fields;
}

export const Program = program.superRefine((input, ctx) => {
  try { schemaOf(input); }
  catch (e) { ctx.addIssue({ code: 'custom', message: e instanceof Error ? e.message : 'Invalid graph' }); }
});
const binding = z.record(name, z.string().min(1));
export const Result = z.strictObject({
  table: Table, bindings: z.array(z.union([binding, z.array(binding).min(1).max(1000)])).max(1000),
}).refine(({ table, bindings }) => table.rows.length === bindings.length, 'Expected one binding per result row')
  .refine(({ bindings }) => bindings.reduce((n, row) => n + (Array.isArray(row) ? row.length : 1), 0) <= 1000,
    'Expected at most 1,000 contributing paths');
export type Result = z.infer<typeof Result>;

export function pathsForRow(result: Result, row: number) {
  const entry = result.bindings[row];
  return Array.isArray(entry) ? entry : [entry];
}
