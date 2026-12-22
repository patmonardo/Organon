import { afterAll, expect, test } from 'vitest';
import { getPrisma } from '@data/client';
import { CustomerInputSchema } from '@data/schema/customer';
import { InvoiceInputSchema } from '@data/schema/invoice';
import { CustomerModel } from '@model/customer';
import { InvoiceModel } from '@model/invoice';
import { RevenueModel } from '@model/revenue';
import { DashboardModel } from '@model/dashboard';
import { InvoiceForm } from '@graphics/form/invoice';
import { CustomerForm } from '@graphics/form/customer';
import { GET } from './app/context/route';
import { schema, study, trace } from '@controller/business';
import { business, requirePlan } from '@data/business-program';
import { BusinessSchema } from '@data/schema/business';
import { ContextDocumentSchema } from '@organon/agent';

test('Customer validation and controls agree, Contact retains its design', async () => {
  const fields = (await new CustomerForm().createForm()).fields;
  const name = fields.find(field => field.id === 'name')!;
  const value = { name: 'N'.repeat(name.maxLength!), email: 'a@example.org', imageUrl: '' };
  expect(CustomerInputSchema.parse(value).imageUrl).toBeNull();
  expect(CustomerInputSchema.safeParse({ ...value, name: value.name + 'X' }).success).toBe(false);
  const design = schema('contact').context;
  expect(design.schema.id).toBe('business.contacts');
  expect(design.facts).toHaveLength(8);
});

test('all four Models contribute distinct Features and Plans to one Agent context', async () => {
  const context = ContextDocumentSchema.parse(await GET().json());
  expect(context.schema.id).toBe('business.dashboard');
  expect(context.schema.fieldCount).toBe(13);
  expect(context.facts).toHaveLength(32);
  const ids = new Set(context.facts.map(f => f.id));
  expect(ids.size).toBe(32);
  for (const edge of context.dependencies ?? []) {
    expect(ids.has(edge.from)).toBe(true);
    expect(ids.has(edge.to)).toBe(true);
  }
  for (const id of ['contact', 'customer', 'invoice', 'revenue']) {
    const { features, plans } = study(id);
    for (const f of features) expect(trace(id, 'sdsl.FeatureSpec:' + id + '.' + f.id)?.fact.value).toEqual(f);
    for (const p of plans) expect(trace(id, 'sdsl.PlanSpec:' + id + '.' + p.id)?.fact.value).toEqual(p);
  }
  const readers = trace('customer', 'sdsl.FeatureSpec:customer.email')!.dependencies;
  expect(readers.some(d => d.from === 'sdsl.PlanSpec:invoice.search')).toBe(true);
  expect(readers.some(d => d.from.startsWith('sdsl.PlanSpec:contact.'))).toBe(false);
  expect(trace('contact', 'sdsl.FeatureSpec:customer.email')).toBeNull();
  expect(trace('invoice', 'sdsl.PlanSpec:invoice.delete')?.dependencies).toEqual([]);
  expect(study('revenue').plans.map(p => p.id)).toEqual(['monthly']);
  expect(() => requirePlan('revenue', 'create')).toThrow('Undeclared Plan');
  expect(BusinessSchema.safeParse({ ...business, models: business.models.filter(m => m.id !== 'customer') }).success).toBe(false);
  expect(BusinessSchema.safeParse({ ...business, plans: [...business.plans, business.plans[0]] }).success).toBe(false);
});

test.runIf(process.env.MVC_TEST_DATABASE)('Invoice binds a Customer and money flows to totals independently of Revenue', async () => {
  process.env.DATABASE_URL = process.env.MVC_TEST_DATABASE;
  const customer = await CustomerModel.create({ name: 'Ada', email: 'ada@example.org', imageUrl: null });
  if (!customer.data) throw new Error(customer.message);
  const customerId = customer.data.id;
  const form = await new InvoiceForm().createForm();
  expect(form.fields.find(f => f.id === 'customerId')?.options).toEqual([{ value: customerId, label: 'Ada' }]);
  expect((await CustomerModel.findAll({ query: 'ADA@' })).data?.[0].id).toBe(customerId);
  expect(form.fields.map(f => f.id)).toEqual(study('invoice').features.map(f => f.id));
  const draft = { customerId, amount: '19.09', date: '2026-04-30', status: 'PENDING' };
  expect(InvoiceInputSchema.safeParse({ ...draft, amount: '19.099' }).success).toBe(false);
  const invoice = await InvoiceModel.create(InvoiceInputSchema.parse(draft));
  if (!invoice.data) throw new Error(invoice.message);
  expect(invoice.data.amount).toBe(1909);
  expect(await CustomerModel.hasInvoices(customerId)).toBe(true);
  await expect(getPrisma().customer.delete({ where: { id: customerId } })).rejects.toMatchObject({ code: 'P2003' });
  expect(await DashboardModel.getCardData()).toEqual({
    customers: 1, invoices: 1, pendingCents: 1909, paidCents: 0,
  });
  expect((await InvoiceModel.findAll({ query: '19.09' })).data?.[0].customer.id).toBe(customerId);
  for (const query of ['ada', 'ADA@EXAMPLE', 'pending', '19.09']) {
    expect((await InvoiceModel.findAll({ query })).data?.[0].id).toBe(invoice.data.id);
    expect((await InvoiceModel.count(query)).data).toBe(1);
  }
  await InvoiceModel.update(invoice.data.id, { status: 'PAID' });
  await getPrisma().revenue.create({ data: { month: new Date('2026-04-01'), revenue: 5000, expenses: 700 } });
  expect((await RevenueModel.getMonthlyMetrics()).data?.[0].profit).toBe(4300);
  expect(await DashboardModel.getCardData()).toEqual({
    customers: 1, invoices: 1, pendingCents: 0, paidCents: 1909,
  });
  expect((await InvoiceModel.getLatestWithCustomers()).data?.[0].customer.name).toBe('Ada');
  await getPrisma().invoice.delete({ where: { id: invoice.data.id } });
  expect(await CustomerModel.hasInvoices(customerId)).toBe(false);
});

afterAll(async () => {
  if (process.env.MVC_TEST_DATABASE) await getPrisma().$disconnect();
});
