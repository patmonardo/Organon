import { expect, it } from 'vitest';
import type { RecordActions } from '@graphics/form/record';
import { CustomerView } from './customer';

const actions: RecordActions = {
  saveAction: async state => state,
  cancelAction: async () => {},
};

it('displays an empty customer form for creation', async () => {
  const result = await new CustomerView().display('create', 'jsx', actions);
  expect(result.status).toBe('success');
  expect(result.data).toMatchObject({
    props: { shape: { layout: { title: 'New Customer' } }, values: { name: '', email: '' } },
  });
});

it('displays the existing customer for editing', async () => {
  const customer = {
    id: 'd90e0adc-51ce-4141-ab7c-4a414afad773', createdAt: new Date(), updatedAt: new Date(),
    name: 'Ada', email: 'ada@example.org',
  };
  const result = await new CustomerView(customer).display('edit', 'jsx', actions);
  expect(result.status).toBe('success');
  expect(result.data).toMatchObject({
    props: {
      shape: { layout: { title: 'Edit Customer' } },
      values: { name: customer.name, email: customer.email },
    },
  });
});
