import { z } from 'zod';
import type { prepareRecord } from '../../sdsl/record-model';
import type { RecordListRequest } from '../../sdsl/record-plan';

export type Row = Record<string, string> & { id: string };
export type RecordStore = {
  read(): unknown;
  replace(rows: Row[]): void;
};

// The small local sample reads and replaces a whole collection synchronously.
// Record identity is owned by the Model and never comes from an input field.
export function recordModel({ specification, values }: ReturnType<typeof prepareRecord>, store: RecordStore) {
  if (specification.features.some(field => field.id === 'id')) throw new Error('id is reserved for record identity');
  const stored = z.strictObject({ ...values.shape, id: z.string().regex(/^[a-zA-Z0-9_-]+$/).refine(id => id !== 'create') });
  const unique = specification.features.filter(field => field.unique);

  function read(): Row[] {
    const rows: Row[] = z.array(stored).parse(store.read());
    for (const key of ['id', ...unique.map(field => field.id)]) {
      const keys = rows.map(row => row[key]).filter(Boolean);
      if (new Set(keys).size !== keys.length) throw new Error(`Duplicate ${key} in stored records`);
    }
    return rows;
  }

  function list({ search, orderBy, offset, pageSize }: RecordListRequest) {
    const rows = read();
    const matches = search ? rows.filter(row => search.featureIds.some(key =>
      row[key].toLowerCase().includes(search.term.toLowerCase()))) : rows;
    const { featureId, direction } = orderBy;
    matches.sort((a, b) => a[featureId].localeCompare(b[featureId], 'en') *
      (direction === 'asc' ? 1 : -1) || a.id.localeCompare(b.id));
    const totalPages = Math.max(1, Math.ceil(matches.length / pageSize));
    const start = Math.min(offset, (totalPages - 1) * pageSize);
    return { rows: matches.slice(start, start + pageSize), totalPages, count: matches.length };
  }

  function save(id: string | null, input: Record<string, string>) {
    const parsed = values.safeParse(input);
    const errors: Record<string, string[]> = {};
    if (!parsed.success) {
      for (const issue of parsed.error.issues) {
        (errors[String(issue.path[0] ?? '_form')] ??= []).push(issue.message);
      }
      return { ok: false, errors } as const;
    }
    const rows = read();
    if (id !== null && !rows.some(row => row.id === id)) {
      errors._form = ['This record no longer exists.'];
    }
    for (const field of unique) {
      const value = parsed.data[field.id];
      if (value && rows.some(row => row.id !== id && row[field.id] === value)) {
        errors[field.id] = [`${field.label} is already in use.`];
      }
    }
    if (Object.keys(errors).length) return { ok: false, errors } as const;
    const row = { ...parsed.data, id: id ?? crypto.randomUUID() };
    store.replace(id === null ? [...rows, row] : rows.map(old => old.id === id ? row : old));
    return { ok: true, id: row.id } as const;
  }

  function remove(id: string) {
    const rows = read();
    const remaining = rows.filter(row => row.id !== id);
    if (rows.length === remaining.length) return false;
    store.replace(remaining);
    return true;
  }

  return { specification, list, find: (id: string) => read().find(row => row.id === id), save, remove };
}
export type RecordModel = ReturnType<typeof recordModel>;
