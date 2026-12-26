import { revalidatePath } from 'next/cache';
import { createElement, Fragment } from 'react';
import Link from 'next/link';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { loadDashboard } from '@/data/suppliers/dashboard';
import Dashboard from '@/graphics/suppliers/dashboard';
import { studioApi } from '@/server/plugin-api';
import { notFound, redirect } from 'next/navigation';
import { form, model } from '@/model/suppliers';
import { SupplierView } from '@/view/suppliers';
import { application } from '@/components';
import { recordContext, recordPlanAccess, requireRecordPlan, resolveRecordList } from '@/runtime/sdsl';
import { cancel, remove, save } from '@/(controller)/suppliers/actions';

export class SupplierController {
  static async dashboard({ host, query }: PluginRequest) {
    const model = await loadDashboard(query, studioApi({ host }).suppliers.overview);
    return createElement(Dashboard, { model, route: form.route + '/dashboard' });
  }

  static async list(query = '', page = '1') {
    const search = form.record.plans.some(plan => plan.id === 'search') ? query : '';
    const result = await model.list(resolveRecordList(form.record, search, page));
    const view = new SupplierView({ screen: 'list', ...result });
    return createElement(Fragment, null,
      createElement(Link, { href: form.route + '/dashboard', className: 'text-sm font-semibold text-blue-700 hover:underline' },
        'Supplier dashboard →'),
      view.display({ save, remove, cancel }));
  }

  static createForm() {
    if (!form.record.plans.some(plan => plan.id === 'create')) notFound();
    const view = new SupplierView({ screen: 'create' });
    return view.display({ save, remove, cancel });
  }

  static details(id: string) {
    return this.showRecord(id, 'detail');
  }

  static editForm(id: string) {
    return this.showRecord(id, 'edit');
  }

  static deleteForm(id: string) {
    return this.showRecord(id, 'delete');
  }

  private static async showRecord(id: string, screen: 'detail' | 'edit' | 'delete') {
    if (screen !== 'detail' && !form.record.plans.some(plan => plan.id === screen)) notFound();
    const row = await model.find(id);
    if (!row) notFound();
    return new SupplierView({ screen, row }).display({ save, remove, cancel });
  }

  static async save(id: string | null, data: FormData) {
    const plan = requireRecordPlan(form.record, id === null ? 'create' : 'edit');
    const values = Object.fromEntries(recordPlanAccess(form.record, plan).featureIds.map(field => {
      const value = data.get(field);
      return [field, typeof value === 'string' ? value : ''];
    }));
    const result = await model.save(id, values);
    if (!result.ok) return { values, errors: result.errors };
    revalidatePath(form.route, 'layout');
    redirect(form.route + '/' + result.id);
  }

  static async remove(id: string) {
    requireRecordPlan(form.record, 'delete');
    if (!await model.remove(id)) notFound();
    revalidatePath(form.route, 'layout');
    redirect(form.route);
  }

  static cancel() {
    redirect(form.route);
  }

  static context() {
    return Response.json({ application, component: SupplierView.design, context: recordContext(form.record) });
  }
}
