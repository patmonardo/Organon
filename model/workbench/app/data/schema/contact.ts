import { defineRecord } from '@organon/model/sdsl/record';

// Pure data. No Prisma client, server actions, React elements, or contact values.
export const contact = defineRecord({
  id: 'dashboard.contacts',
  title: 'Contacts',
  classification: { genus: 'record', species: 'contact' },
  models: [{ id: 'contact', label: 'Contact' }],
  features: [
    { modelId: 'contact', id: 'name', label: 'Name', kind: 'text', required: true, maxLength: 120 },
    { modelId: 'contact', id: 'email', label: 'Email', kind: 'email', required: true, unique: true, maxLength: 254 },
    { modelId: 'contact', id: 'address', label: 'Address', kind: 'address', required: false, maxLength: 500 },
  ],
  plans: [
    { modelId: 'contact', id: 'list', label: 'List', pageSize: 10, orderBy: { featureId: 'name', direction: 'asc' } },
    { modelId: 'contact', id: 'search', label: 'Search', featureIds: ['name', 'email', 'address'] },
    { modelId: 'contact', id: 'create', label: 'Create' },
    { modelId: 'contact', id: 'edit', label: 'Edit' },
    { modelId: 'contact', id: 'delete', label: 'Delete' },
  ],
});
