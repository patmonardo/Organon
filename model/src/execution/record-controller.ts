import { recordPlanAccess, requireRecordPlan, resolveRecordList } from '../sdsl/record-plan';
import type { RecordModel, Row } from '../data/record-model';
import type { RepositoryModel } from '../data/record-repository';
import type { ReactElement } from 'react';
import type { RecordActions } from '../graphics/record/page';

export type RecordScreen =
  | ({ screen: 'list' } & ReturnType<RecordModel['list']>)
  | { screen: 'create' }
  | { screen: 'detail' | 'edit' | 'delete'; row: Row };

type RecordView = (props: { page: RecordScreen; handlers: RecordActions }) => ReactElement;

type PageRequest = { path?: string[]; query?: string; page?: string };

// Both Controllers admit the same routes and project only declared fields.
function requests(spec: RecordModel['specification']) {
  requireRecordPlan(spec, 'list');
  const has = (id: string) => spec.plans.some(plan => plan.id === id);

  function open(path: string[] = [], query = '', page = '1') {
    if (!path.length) {
      const request = resolveRecordList(spec, has('search') ? query : '', page);
      return { screen: 'list', request } as const;
    }
    const id = path[0];
    const action = path.at(1);
    if (path.length === 1 && id === 'create') {
      return has('create') ? { screen: 'create' } as const : null;
    }
    if (path.length > 2) return null;
    if (action !== undefined && action !== 'edit' && action !== 'delete') return null;
    if (action && !has(action)) return null;
    return { screen: action ?? 'detail', id } as const;
  }

  function save(id: string | null, form: FormData) {
    const plan = requireRecordPlan(spec, id === null ? 'create' : 'edit');
    return Object.fromEntries(recordPlanAccess(spec, plan).featureIds.map(id => {
      const value = form.get(id);
      return [id, typeof value === 'string' ? value : ''];
    }));
  }

  return { open, save };
}

function draft(values: Record<string, string>, result: ReturnType<RecordModel['save']>) {
  return result.ok ? result : { ok: false, draft: { values, errors: result.errors } } as const;
}

export function recordController(model: RecordModel, View: RecordView) {
  const request = requests(model.specification);
  function open(path?: string[], query?: string, page?: string): RecordScreen | null {
    const route = request.open(path, query, page);
    if (!route || route.screen === 'create') return route;
    if (route.screen === 'list') return { screen: 'list', ...model.list(route.request) };
    const row = model.find(route.id);
    return row ? { screen: route.screen, row } : null;
  }

  function save(id: string | null, form: FormData) {
    const values = request.save(id, form);
    return draft(values, model.save(id, values));
  }

  function remove(id: string) {
    requireRecordPlan(model.specification, 'delete');
    return model.remove(id);
  }

  function render(request: PageRequest, handlers: RecordActions) {
    const page = open(request.path, request.query, request.page);
    return page ? View({ page, handlers }) : null;
  }

  return { open, render, save, remove };
}

export function repositoryController(model: RepositoryModel, View: RecordView) {
  const request = requests(model.specification);
  async function open(path?: string[], query?: string, page?: string): Promise<RecordScreen | null> {
    const route = request.open(path, query, page);
    if (!route || route.screen === 'create') return route;
    if (route.screen === 'list') return { screen: 'list', ...await model.list(route.request) };
    const row = await model.find(route.id);
    return row ? { screen: route.screen, row } : null;
  }

  async function save(id: string | null, form: FormData) {
    const values = request.save(id, form);
    return draft(values, await model.save(id, values));
  }

  async function remove(id: string) {
    requireRecordPlan(model.specification, 'delete');
    return model.remove(id);
  }

  async function render(request: PageRequest, handlers: RecordActions) {
    const page = await open(request.path, request.query, request.page);
    return page ? View({ page, handlers }) : null;
  }

  return { open, render, save, remove };
}
