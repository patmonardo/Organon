import type { Idea } from '../../src/sdsl/idea';

export const supplierIdea = {
  id: 'business',
  name: 'Business MVC',
  forms: [{
    route: '/samples/suppliers',
    view: { primary: 'name', columns: 'single' },
    record: {
      id: 'business.suppliers',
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
  }],
} satisfies Idea;
