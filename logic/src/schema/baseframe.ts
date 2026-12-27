import { collectionOperation } from './collection-operation';
import { z } from 'zod';
import { Column, name, Result as Table } from './dataframe';
import { Oculus } from './oculus';

export const Idea = Oculus.a;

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
export const Program = z.strictObject({
  nodes: z.array(Column).min(1).max(32), links: z.array(Column).max(32),
  path, returns: z.array(projection).min(1).max(32),
  distinct: z.boolean().optional(), orderBy: z.array(sortKey).min(1).max(32).optional(),
  limit: z.int().min(0).max(0xffff_ffff).optional(),
});
export type Program = z.infer<typeof Program>;
export type Path = Program['path'];
export type Projection = Program['returns'][number];

const binding = z.record(name, z.string().min(1));
export const Result = z.strictObject({
  table: Table, bindings: z.array(z.union([binding, z.array(binding).min(1).max(1000)])).max(1000),
}).refine(({ table, bindings }) => table.rows.length === bindings.length, 'Expected one binding per result row')
  .refine(({ bindings }) => bindings.reduce((n, row) => n + (Array.isArray(row) ? row.length : 1), 0) <= 1000,
    'Expected at most 1,000 contributing paths');
export type Result = z.infer<typeof Result>;

export const Collect = collectionOperation('baseframe.collect', Program, Result);
