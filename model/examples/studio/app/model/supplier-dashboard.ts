import type { PluginRequest } from '@sdk/sdsl/idea';
import { summarize, type Overview, type OverviewOperation, type OverviewRequest } from '../data/supplier-dashboard/locations';
import { form, repository } from './suppliers';
import { checkPartners } from '../data/supplier-dashboard/experiment';
import type { SmlApi } from '../server/sml';

export type { Overview } from '../data/supplier-dashboard/locations';

export class SupplierDashboardModel {
  static load(query: PluginRequest['query'], overview: OverviewOperation) {
    const by = query.by === 'city' ? 'city' : 'state';
    const group = typeof query.group === 'string' ? query.group.trim() : '';
    const page = Number(query.page);
    return overview({
      by,
      ...(query.experiment === 'locations' ? { experiment: 'locations' } : {}),
      ...(group && group.length <= 500 ? { group } : {}),
      page: Number.isSafeInteger(page) && page > 0 ? page : 1,
    });
  }

  static async overview(input: OverviewRequest, sml: SmlApi): Promise<Overview> {
    const { addresses, overview } = await repository().$transaction(async db => {
      const orderBy = [{ name: 'asc' }, { id: 'asc' }] as const;
      const addresses = await db.supplier.findMany({ select: { id: true, address: true }, orderBy: [...orderBy] });
      const { ids, ...summary } = summarize(addresses, input);
      const rows = await db.supplier.findMany({ where: { id: { in: ids } }, orderBy: [...orderBy] });
      return { addresses, overview: { ...summary, directory: form.route, rows } };
    }, { isolationLevel: 'RepeatableRead' });
    if (!input.experiment) return overview;

    // Both arms use the same population. Directory selection only affects the table.
    const state = input.by === 'state' ? overview : summarize(addresses, { by: 'state' });
    const city = input.by === 'city' ? overview : summarize(addresses, { by: 'city' });
    const check = await checkPartners(sml, state, city);
    return { ...overview, comparison: { state: state.pairs, city: city.pairs, check } };
  }
}
