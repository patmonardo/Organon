import type { PluginRequest } from '@sdk/sdsl/idea';
import { studioApi } from '@/model/plugin-api';
import { SupplierDashboardView } from '@/view/supplier-dashboard';

export class SupplierDashboardController {
  static async display({ host, query }: PluginRequest) {
    const by = query.by === 'city' ? 'city' : 'state';
    const group = typeof query.group === 'string' ? query.group.trim() : '';
    const page = Number(query.page);
    const overview = await studioApi({ host }).supplierDashboard.overview({
      by,
      ...(query.experiment === 'locations' ? { experiment: 'locations' } : {}),
      ...(group && group.length <= 500 ? { group } : {}),
      page: Number.isSafeInteger(page) && page > 0 ? page : 1,
    });
    return new SupplierDashboardView(overview).display();
  }
}
