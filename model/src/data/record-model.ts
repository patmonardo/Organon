import type { RecordSpec } from '../sdsl/record-model';
import type { RecordListRequest } from '../sdsl/record-plan';
import { recordData, type Row } from './record-values';

export type { Row };
export type RecordStore = {
  label?: string;
  read(): unknown;
  replace(rows: Row[]): void;
};

export function storedRecords(specification: RecordSpec, input: unknown): Row[] {
  return recordData(specification).stored(input);
}

// The local store reads and replaces one collection synchronously.
export function recordModel(specification: RecordSpec, store: RecordStore) {
  const data = recordData(specification);
  const read = () => data.stored(store.read());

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
    const parsed = data.validate(input);
    if (!parsed.ok) return parsed;
    const errors: Record<string, string[]> = {};
    const rows = read();
    if (id !== null && !rows.some(row => row.id === id)) {
      errors._form = ['This record no longer exists.'];
    }
    for (const field of data.unique) {
      const value = parsed.data[field.id];
      if (value && rows.some(row => row.id !== id && row[field.id] === value)) {
        Object.assign(errors, data.conflict(field.id));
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
