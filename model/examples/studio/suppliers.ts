import type { Idea } from '../../src/sdsl/idea';

// One Plugin declaration. The Generator writes the MVC modules and the Next route.
export const suppliers = {
  kind: 'record',
  id: 'suppliers',
  controller: 'SupplierController',
  route: '/suppliers',
  components: [{ id: 'dashboard', name: 'Supplier dashboard' }],
  record: {
    id: 'studio.suppliers',
    title: 'Suppliers',
    classification: { genus: 'record', species: 'supplier' },
    models: [{ id: 'supplier', label: 'Supplier' }],
    features: [
      { modelId: 'supplier', id: 'name', label: 'Supplier name', kind: 'text', required: true, maxLength: 120 },
      { modelId: 'supplier', id: 'email', label: 'Order email', kind: 'email', required: true, unique: true, maxLength: 254 },
      { modelId: 'supplier', id: 'address', label: 'Address', kind: 'address', required: false, maxLength: 500 },
    ],
    plans: [
      { modelId: 'supplier', id: 'list', label: 'Suppliers', pageSize: 5, orderBy: { featureId: 'name', direction: 'asc' } },
      { modelId: 'supplier', id: 'search', label: 'Search', featureIds: ['name', 'email', 'address'] },
      { modelId: 'supplier', id: 'create', label: 'New supplier' },
      { modelId: 'supplier', id: 'edit', label: 'Edit' },
      { modelId: 'supplier', id: 'delete', label: 'Delete' },
    ],
  },
  view: { primary: 'name', columns: 'single' },
  store: {
    provider: 'prisma',
    initial: [
      { id: 'alder', name: 'Alder Paper Co.', email: 'orders@alder.example', address: 'Portland, OR' },
      { id: 'birch', name: 'Birch Bindery', email: 'hello@birch.example', address: 'Salem, OR' },
      { id: 'cedar', name: 'Cedar Print', email: 'print@cedar.example', address: 'Seattle, WA' },
      { id: 'delta', name: 'Delta Office Supply', email: 'sales@delta.example', address: 'Tacoma, WA' },
      { id: 'elm', name: 'Elm Stationery', email: 'orders@elm.example', address: 'Eugene, OR' },
      { id: 'fir', name: 'Fir Packaging', email: 'orders@fir.example', address: 'Bend, OR' },
    ],
  },
} satisfies Idea['components'][number];
