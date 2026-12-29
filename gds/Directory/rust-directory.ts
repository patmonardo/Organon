import { homedir } from 'node:os';
import { join } from 'node:path';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import { z } from 'zod';

const schema = z.object({
  path: z.string().startsWith('/schemas/'), name: z.string(), form: z.string(),
  open: z.boolean().nullish(), optional: z.boolean().nullish(), specRoot: z.boolean(),
});
const field = z.object({ field: z.string(), typeId: z.string(), dtype: z.string() });
export const componentView = z.enum(['schema', 'data', 'object']);
export type ComponentView = z.infer<typeof componentView>;
const columns = z.array(z.object({ name: z.string(), dtype: z.string() }));
const componentResult = z.discriminatedUnion('state', [
  z.object({ state: z.literal('absent') }),
  z.object({ state: z.literal('omitted') }),
  z.object({ state: z.literal('schema'), component: z.string(), table: z.string(), columns }).strict(),
  z.object({
    state: z.literal('object'), component: z.string(),
    facts: z.record(z.string(), z.union([z.string(), z.number(), z.boolean(), z.array(z.string())]).nullable()),
  }),
  z.object({
    component: z.string(), table: z.string(),
    state: z.literal('data'), total: z.int().nonnegative(), offset: z.int().nonnegative(), limit: z.int().positive(),
    columns,
    rows: z.array(z.array(z.string().nullable())),
  }),
]);
export type ComponentResult = z.infer<typeof componentResult>;
const savedModel = z.object({
  id: z.string(), planId: z.string().nullable(), description: z.string().nullable(), kind: z.string(), input: z.string(), output: z.string(),
  attributes: z.array(z.object({
    path: z.string(), kind: z.enum(['number', 'flag', 'atoms', 'sort', 'node']), value: z.string().nullable(),
  })).nullable(),
  seed: z.string().nullable(), seedFeature: z.string().nullable(), seedForce: z.enum(['focus', 'axiom']).nullable(),
  check: z.union([
    z.object({ mark: z.string(), grounds: z.array(z.string()) }),
    z.object({ error: z.string() }),
  ]).nullable(),
});

export const addonPath = process.env.ORGANON_GDS_NODE ||
  fileURLToPath(new URL('../../target/debug/gds.node', import.meta.url));

export const datasetFolder = process.env.ORGANON_DIRECTORY ||
  join(homedir(), '.local', 'share', 'organon', 'directory');

// Only the host chooses the folder. The Model is read on demand.
export function openRustDirectory(folder = datasetFolder) {
  const { BaseFrameReader } = createRequire(import.meta.url)(addonPath) as {
    BaseFrameReader: { open(folder: string): {
      schemas(): unknown; fields(path: string): unknown; model(id: string, mark?: string): unknown;
      component(path: string, view: string, offset: number): unknown;
    } };
  };
  const directory = BaseFrameReader.open(folder);
  const schemas = z.array(schema).nonempty().parse(directory.schemas());
  const byPath = new Map(schemas.map(s => [s.path, s]));
  if (byPath.size !== schemas.length) throw new Error('Duplicate native schema path');
  function inspect(path: string, view: ComponentView = 'schema') {
    const selected = byPath.get(path);
    if (!selected) return undefined;
    const fields = view === 'schema' ? z.array(field).parse(directory.fields(path)).map(f => {
      const type = byPath.get(f.typeId);
      if (!type || type.form !== f.dtype) throw new Error('Unknown native field type ' + f.typeId);
      return { ...f, type };
    }) : [];
    return { folder, schemas, selected, fields };
  }
  function model(id: string, mark?: string) {
    const object = savedModel.nullish().parse(directory.model(id, mark));
    if (object && object.id !== id) throw new Error('Unexpected Model ID');
    return { object, mark };
  }
  function component(path: string, view: ComponentView, offset = 0) {
    const parts = path.split('/');
    if (!byPath.has(path) || parts.length !== 5) throw new Error('Unknown Component table');
    const result = componentResult.parse(directory.component(path, view, z.uint32().parse(offset)));
    if ('component' in result && result.component !== parts[3]) throw new Error('Unexpected Component owner');
    if ('table' in result && result.table !== parts[4]) throw new Error('Unexpected Component table');
    if (result.state === 'absent' || (result.state === 'omitted' && view !== 'object')) return result;
    if (result.state !== view) throw new Error('Unexpected Component result');
    if (result.state === 'data') {
      if (result.offset !== offset ||
        result.rows.length !== Math.min(result.limit, Math.max(0, result.total - offset)) ||
        result.rows.some(row => row.length !== result.columns.length)) throw new Error('Unexpected Component page');
    }
    return result;
  }
  return { schemas, inspect, model, component };
}

export type RustReading = NonNullable<ReturnType<ReturnType<typeof openRustDirectory>['inspect']>>;
export type ModelReading = ReturnType<ReturnType<typeof openRustDirectory>['model']>;
