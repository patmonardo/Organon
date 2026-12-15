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
});
