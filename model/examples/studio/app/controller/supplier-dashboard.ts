import type { PluginRequest } from '@sdk/sdsl/idea';
import { SupplierDashboardModel } from '@/model/supplier-dashboard';
import { studioApi } from '@/server/plugin-api';
import { SupplierDashboardView } from '@/view/supplier-dashboard';

export class SupplierDashboardController {
  static async display({ host, query }: PluginRequest) {
    const api = studioApi({ host });
    const overview = await SupplierDashboardModel.load(query, api.supplierDashboard.overview);
    return new SupplierDashboardView(overview).display();
  }
}
