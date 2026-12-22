import { requireRecordPlan, resolveRecordList } from '../sdsl/record-plan';
import type { RecordModel, Row } from '../data/record-model';
import type { ReactElement } from 'react';
import type { RecordActions } from '../ui/record/page';

export type RecordScreen =
  | ({ screen: 'list' } & ReturnType<RecordModel['list']>)
  | { screen: 'create' }
  | { screen: 'detail' | 'edit' | 'delete'; row: Row };

type RecordView = (props: { page: RecordScreen; handlers: RecordActions }) => ReactElement;

export function recordController(model: RecordModel, View: RecordView) {
  const spec = model.specification;
  requireRecordPlan(spec, 'list');
  const has = (id: string) => spec.plans.some(plan => plan.id === id);

  function open(path: string[] = [], query = '', page = '1'): RecordScreen | null {
    if (!path.length) {
      const request = resolveRecordList(spec, has('search') ? query : '', page);
      return { screen: 'list', ...model.list(request) } as const;
    }
    const id = path[0];
    const action = path.at(1);
    if (path.length === 1 && id === 'create') {
      return has('create') ? { screen: 'create' } as const : null;
    }
    if (path.length > 2) return null;
    if (action !== undefined && action !== 'edit' && action !== 'delete') return null;
    if (action && !has(action)) return null;
    const row = model.find(id);
    return row ? { screen: action ?? 'detail', row } as const : null;
  }

  function save(id: string | null, form: FormData) {
    requireRecordPlan(spec, id === null ? 'create' : 'edit');
    const values = Object.fromEntries(spec.features.map(({ id }) => {
      const value = form.get(id);
      return [id, typeof value === 'string' ? value : ''];
    }));
    const result = model.save(id, values);
    return result.ok ? result : { ok: false, draft: { values, errors: result.errors } } as const;
  }

  function remove(id: string) {
    requireRecordPlan(spec, 'delete');
    return model.remove(id);
  }

  function render(request: { path?: string[]; query?: string; page?: string }, handlers: RecordActions) {
    const page = open(request.path, request.query, request.page);
    return page ? View({ page, handlers }) : null;
  }

  return { open, render, save, remove };
}
