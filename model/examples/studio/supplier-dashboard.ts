import type { Idea } from '../../src/sdsl/idea';

export const supplierDashboard = {
  kind: 'specialized',
  id: 'supplier-dashboard',
  controller: 'SupplierDashboardController',
  name: 'Supplier dashboard',
  route: '/supplier-dashboard',
} satisfies Idea['components'][number];
