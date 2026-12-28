import { homedir } from 'node:os';
import { join } from 'node:path';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import { z } from 'zod';

const schema = z.object({
  path: z.string().startsWith('/schemas/'), name: z.string(), form: z.string(),
  open: z.boolean().nullish(), optional: z.boolean().nullish(),
});
const field = z.object({ field: z.string(), typeId: z.string(), dtype: z.string() });
export const componentView = z.enum(['schema', 'data', 'object']);
export type ComponentView = z.infer<typeof componentView>;
const componentResult = z.discriminatedUnion('state', [
  z.object({ state: z.literal('absent') }),
  z.object({ state: z.literal('omitted') }),
  z.object({
    state: z.literal('object'), component: z.string(),
    facts: z.record(z.string(), z.union([z.string(), z.number(), z.boolean(), z.array(z.string())]).nullable()),
  }),
  z.object({
    component: z.string(), table: z.string(),
    state: z.literal('data'), total: z.int().nonnegative(), offset: z.int().nonnegative(), limit: z.int().positive(),
    columns: z.array(z.object({ name: z.string(), dtype: z.string() })),
    rows: z.array(z.array(z.string().nullable())),
  }),
]);
export type ComponentResult = z.infer<typeof componentResult>;
const savedModel = z.object({
  id: z.string(), description: z.string().nullable(), kind: z.string(), input: z.string(), output: z.string(),
  attributes: z.array(z.object({
    path: z.string(), kind: z.enum(['number', 'flag', 'atoms', 'sort', 'node']), value: z.string().nullable(),
  })).nullable(),
  seed: z.string().nullable(), seedForce: z.enum(['focus', 'axiom']), essence: z.string().nullable(),
  check: z.union([
    z.object({ mark: z.string(), grounds: z.array(z.string()) }),
    z.object({ error: z.string() }),
  ]).nullable(),
});

export const addonPath = process.env.ORGANON_GDS_NODE ||
  fileURLToPath(new URL('../../../target/debug/gds.node', import.meta.url));

export const datasetFolder = process.env.ORGANON_DIRECTORY ||
  join(homedir(), '.local', 'share', 'organon', 'directory');

// Only the host chooses the folder. The Model is read on demand.
export function openRustDirectory(folder = datasetFolder) {
  const { BaseFrameReader } = createRequire(import.meta.url)(addonPath) as {
    BaseFrameReader: { open(folder: string): {
      schemas(): unknown; fields(path: string): unknown; models(): unknown; model(mark?: string, key?: string): unknown;
      component(path: string, view: string, offset: number, key?: string): unknown;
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
  function models() {
    const records = z.array(z.object({
      key: z.string().regex(/^[a-zA-Z0-9_-]+$/).nullable(), data: componentResult,
    })).parse(directory.models());
    return records.map(({ key, data }) => {
      if (data.state !== 'data' || data.component !== 'model' || data.table !== 'model' ||
          data.rows.length !== 1 || data.rows[0].length !== data.columns.length) {
        throw new Error('Expected one saved Model row');
      }
      const id = data.rows[0][data.columns.findIndex(c => c.name === 'id')];
      if (!id) throw new Error('Missing Model ID');
      return { key, id, data };
    });
  }
  function modelTable(records = models()): ComponentResult {
    if (!records.length) return { state: 'absent' };
    const rows = records.map(record => record.data.rows[0]);
    return { ...records[0].data, total: rows.length, limit: rows.length, rows };
  }
  function model(mark?: string, key?: string) {
    const object = savedModel.nullish().parse(directory.model(mark, key));
    // Only an exact path identifies a declaration. A local name can be ambiguous.
    const declaration = object && byPath.get(object.id)?.form === 'object' ? inspect(object.id) : undefined;
    const tables = schemas.filter(s => s.path.startsWith('/schemas/MetaFrame/model/'));
    return { folder, object, declaration, tables, mark };
  }
  function component(path: string, view: 'data' | 'object', offset = 0, key?: string) {
    const parts = path.split('/');
    if (!byPath.has(path) || parts.length !== 5) throw new Error('Unknown Component table');
    const result = componentResult.parse(directory.component(path, view, z.uint32().parse(offset), key));
    if ('component' in result && result.component !== parts[3]) throw new Error('Unexpected Component owner');
    if (result.state === 'data') {
      if (view !== 'data' || result.table !== parts[4] || result.offset !== offset ||
        result.rows.length !== Math.min(result.limit, Math.max(0, result.total - offset)) ||
        result.rows.some(row => row.length !== result.columns.length)) throw new Error('Unexpected Component page');
    } else if (result.state !== 'absent' && (result.state === 'object') !== (view === 'object')) {
      throw new Error('Unexpected Component result');
    }
    return result;
  }
  return { schemas, inspect, models, modelTable, model, component };
}

export type RustReading = NonNullable<ReturnType<ReturnType<typeof openRustDirectory>['inspect']>>;
export type ModelReading = ReturnType<ReturnType<typeof openRustDirectory>['model']>;
