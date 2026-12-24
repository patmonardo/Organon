import { GdsCollectionsOperations } from '@organon/logic';
import { directCollect } from './direct-collect';
import { type Comparison, type Program, type Result, pathsForRow, schemaOf } from '../sdsl/baseframe';
import type { Cell, Column } from '../sdsl/dataframe';

function source(columns: Column[]) {
  const fields = new Map(columns.map(c => [c.name, c.values]));
  const rows = new Map(fields.get('id')?.map((id, index) => [id, index]));
  return (id: string, property: string) => {
    const index = rows.get(id);
    if (index === undefined) throw new Error('Unknown bound identity ' + id);
    return fields.get(property)?.[index];
  };
}

function matches({ left, op, right }: Comparison, read: (ref: Comparison['left']) => Cell | undefined) {
  const a = read(left);
  const b = right !== null && typeof right === 'object' ? read(right) : right;
  if (a === undefined || b === undefined) return false;
  if (op === '=') return a === b;
  if (op === '<>') return a !== b;
  if (typeof a !== 'number' || typeof b !== 'number') return false;
  return op === '<' ? a < b : op === '<=' ? a <= b : op === '>' ? a > b : a >= b;
}

// Polars sorts valid UTF-8 by code point. JS string comparison uses UTF-16
// units, which would misorder some supplementary characters.
function compare(a: Cell, b: Cell): number {
  if (a === b) return 0;
  if (a === null) return -1;
  if (b === null) return 1;
  if (typeof a === 'string' && typeof b === 'string') {
    const left = Array.from(a), right = Array.from(b);
    for (let i = 0; i < Math.min(left.length, right.length); i++) {
      if (left[i] !== right[i]) return left[i].codePointAt(0)! - right[i].codePointAt(0)!;
    }
    return left.length - right.length;
  }
  return a < b ? -1 : 1;
}

// Verify every contributing walk against the source tables shown in Studio.
function verify(program: Program, result: Result) {
  const { table, bindings } = result;
  const fields = schemaOf(program);
  if (fields.length !== table.columns.length ||
      fields.some((f, i) => f.name !== table.columns[i].name || f.dtype !== table.columns[i].dtype)) {
    throw new Error('BaseFrame differs from the declared projection');
  }
  const node = source(program.nodes);
  const link = source(program.links);
  const edges = new Set(program.path.links.map(h => h.variable));
  const vertices = [program.path.start, ...program.path.links.map(h => h.target)];
  const variables = new Set([...edges, ...vertices.map(v => v.variable)]);
  if (program.limit !== undefined && table.rows.length > program.limit) throw new Error('Result exceeds LIMIT');
  const groupKeys = program.returns.filter(p => !p.aggregate);
  const counts = program.returns.filter(p => p.aggregate);
  const grouped = Boolean(program.distinct || counts.length);
  function checkPath(ids: Record<string, string>, i: number) {
    if (Object.keys(ids).length !== variables.size || [...variables].some(v => !Object.prototype.hasOwnProperty.call(ids, v))) {
      throw new Error('Unexpected graph bindings');
    }
    for (const v of vertices) {
      const id = ids[v.variable];
      // Match the Kernel's metadata precedence on the inline scalar tables.
      const label = ['_labels', '_label', 'labels', 'label'].map(key => node(id, key)).find(v => typeof v === 'string');
      if ((v.identity && v.identity !== id) || (v.label && label !== v.label)) throw new Error('Invalid Node binding');
      for (const { name, value } of v.properties ?? []) {
        if (node(id, name) !== value) throw new Error('Invalid Node property binding for ' + v.variable + '.' + name);
      }
    }
    const used = new Set<string>();
    program.path.links.forEach((hop, j) => {
      const id = ids[hop.variable];
      const from = ids[vertices[j].variable];
      const to = ids[hop.target.variable];
      const out = hop.direction === 'outgoing';
      const type = link(id, '_type');
      if (used.has(id) || link(id, 'source') !== (out ? from : to) || link(id, 'target') !== (out ? to : from)
        || (hop.kind && (typeof type === 'string' ? type : link(id, 'kind')) !== hop.kind)) throw new Error('Invalid Link binding');
      used.add(id);
    });
    const read = ({ variable, property }: Comparison['left']) => (edges.has(variable) ? link : node)(ids[variable], property);
    for (const predicate of program.path.where ?? []) {
      if (!matches(predicate, read)) throw new Error('Binding fails WHERE at row ' + (i + 1));
    }
    for (const field of groupKeys) {
      if (table.rows[i][field.alias] !== read(field)) throw new Error('Projection differs from binding for ' + field.alias);
    }
    return read;
  }
  const tuples = new Set<string>();
  const walks = new Set<string>();
  let previous: Cell[] | undefined;
  bindings.forEach((entry, i) => {
    if (Array.isArray(entry) !== grouped) throw new Error('Unexpected grouped binding shape');
    const row = table.rows[i];
    if (grouped) {
      const tuple = JSON.stringify(groupKeys.map(f => row[f.alias]));
      if (tuples.has(tuple)) throw new Error(program.distinct ? 'Duplicate DISTINCT tuple' : 'Duplicate group key');
      tuples.add(tuple);
    }
    const totals = counts.map(() => 0);
    const order = program.orderBy ?? [];
    for (const ids of pathsForRow(result, i)) {
      const read = checkPath(ids, i);
      counts.forEach((p, j) => { if (read(p) != null) totals[j]++; });
      const path = JSON.stringify([...variables].map(v => ids[v]));
      if (walks.has(path)) throw new Error('Duplicate path witness');
      walks.add(path);
      const keys = order.map(({ key }) => typeof key === 'string' ? row[key] : read(key)!);
      if (previous) {
        for (let j = 0; j < keys.length; j++) {
          const delta = compare(previous[j], keys[j]) * (order[j].descending ? -1 : 1);
          if (delta > 0) throw new Error('Result violates ORDER BY');
          if (delta < 0) break;
        }
      }
      previous = keys;
    }
    counts.forEach((p, j) => {
      if (row[p.alias] !== totals[j]) throw new Error('COUNT differs from bound inputs for ' + p.alias);
    });
  });
}

export const collect = directCollect(GdsCollectionsOperations.baseframe, verify);
export { collect as collectBaseFrame };
