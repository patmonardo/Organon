import { z } from 'zod';
import { ShellComponentSchema } from './shell-component';

const name = z.string().min(1);
const count = z.number().int().nonnegative();
const operation = z.intersection(ShellComponentSchema, z.object({
  type: z.literal('operation'),
  operator: name,
  defaults: z.record(z.string(), z.json()).nullable(),
}).transform(({ operator, ...rest }) => ({ ...rest, declared: operator })))
  .refine(row => row.operator === row.declared, 'Operator does not match its Shell Component')
  .transform(({ type, name, kind, intension, modes, operator, defaults }) =>
    ({ type, name, kind, intension, modes, operator, defaults }));
const component = z.object({
  type: z.literal('component'), name,
  frame: z.enum(['BaseFrame', 'MetaFrame', 'LogicFrame']),
  tables: z.array(z.object({
    name, optional: z.boolean(), open: z.boolean(),
    columns: z.array(z.tuple([name, name])),
  })),
  objectIndex: name.nullable(),
});
const entry = z.union([
  operation,
  component,
  z.object({
    type: z.literal('dataset'), name, format: name, columnCount: count.nullable(),
    fileStatus: z.enum(['present', 'missing', 'unchecked']).optional(),
  }),
  z.object({ type: z.literal('graph'), name, nodeCount: count, relationshipCount: count }),
  z.object({ type: z.literal('recipe'), name, family: name }),
  z.object({ type: z.literal('model'), name, family: name }),
]);

export type CatalogEntry = z.infer<typeof entry>;
export const entryKey = (row: CatalogEntry) => row.type + '.' + row.name;

export const formCatalogSchema = z.object({
  version: z.literal(1),
  // Older Kernel sessions only report open Datasets.
  datasetSource: z.enum(['open', 'saved', 'absent', 'unavailable', 'unconfigured']).optional(),
  entries: z.array(entry).min(1).refine(
    rows => new Set(rows.map(entryKey)).size === rows.length, 'Duplicate Form Catalog entry',
  ),
});

const catalogRecord = z.object({
  username: name, databaseId: name, savedAt: z.iso.datetime(),
  catalog: formCatalogSchema,
});
export const savedCatalogSchema = z.object({ record: catalogRecord.nullable() });
export const saveCatalogSchema = z.object({ record: catalogRecord });
