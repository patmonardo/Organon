import { z } from 'zod';
import { Column, name, Result as Table, schemaOf as tableSchema } from './dataframe';

export const Node = z.strictObject({
  variable: name, label: name.optional(), identity: z.string().min(1).max(256).optional(),
});
export type Node = z.infer<typeof Node>;
export const Hop = z.strictObject({
  variable: name, direction: z.enum(['incoming', 'outgoing']), kind: name.optional(), target: Node,
});
export type Hop = z.infer<typeof Hop>;
const path = z.strictObject({ start: Node, links: z.array(Hop).max(2) });
const projection = z.strictObject({ variable: name, property: name, alias: name });
const program = z.strictObject({
  nodes: z.array(Column).min(1).max(32), links: z.array(Column).max(32),
  path, returns: z.array(projection).min(1).max(32),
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

export function schemaOf({ nodes, links, path, returns }: Program) {
  const ids = identities(nodes, 'Node');
  strings(nodes, 'label');
  if (links.length) {
    const edges = identities(links, 'Link');
    if (path.links.length === 2 && edges.size > 31) throw new Error('Two-hop paths accept at most 31 Links');
    strings(links, 'kind');
    for (const key of ['source', 'target']) {
      for (const id of strings(links, key)) if (!ids.has(id)) throw new Error('Unknown ' + key + ' Node ' + id);
    }
  } else if (path.links.length) throw new Error('A walk requires a Link table');

  const sources = new Map([[path.start.variable, nodes]]);
  for (const { variable, target } of path.links) {
    if (sources.has(variable)) throw new Error('Expected a fresh Link variable ' + variable);
    sources.set(variable, links);
    if (sources.get(target.variable) === links) throw new Error('Node and Link variables cannot overlap');
    sources.set(target.variable, nodes);
  }
  const aliases = new Set<string>();
  return returns.map(({ variable, property, alias }) => {
    const field = sources.get(variable)?.find(c => c.name === property);
    if (!field) throw new Error('Unknown graph property ' + variable + '.' + property);
    if (aliases.has(alias)) throw new Error('Duplicate projection ' + alias);
    aliases.add(alias);
    return { name: alias, dtype: field.dtype };
  });
}

export const Program = program.superRefine((input, ctx) => {
  try { schemaOf(input); }
  catch (e) { ctx.addIssue({ code: 'custom', message: e instanceof Error ? e.message : 'Invalid graph' }); }
});
export const Result = z.strictObject({
  table: Table, bindings: z.array(z.record(name, z.string().min(1))).max(1000),
}).refine(({ table, bindings }) => table.rows.length === bindings.length, 'Expected one binding per result row');
export type Result = z.infer<typeof Result>;
