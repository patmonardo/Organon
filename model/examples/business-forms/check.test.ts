// Exercise the generated modules against the Business Forms runtime.
import { test, vi } from 'vitest';
import assert from 'node:assert/strict';
import { renderToStaticMarkup } from 'react-dom/server';
import { GET } from './app/context/route';
import { ContactInputSchema, CreateContactSchema, type ContactInput } from '@data/schema/contact';
import { specification } from '@data/contact-program';
import { ContactForm } from '@graphics/form/contact';
import { ContactTable } from '@graphics/table/contact';
import { ContactView } from '@view/contact';
import { ContactController } from '@controller/contact';
import { ContactModel } from '@model/contact';
import { resolveRecordList } from '@organon/model/sdsl/record-plan';

vi.mock('next/cache', () => ({ revalidatePath: vi.fn() }));

const input: ContactInput = { name: 'Ada Bell', email: ' ADA@Example.org ' };
const actions = {
  saveAction: async () => ({ values: {} }),
  cancelAction: async () => {},
};

function form(data: ContactInput) {
  const form = new FormData();
  for (const [key, value] of Object.entries(data)) form.set(key, value);
  return form;
}

test('the generated editor agrees with the Contact design', async () => {
  const { fields } = await new ContactForm().createForm();
  assert.deepEqual(fields.map(field => [field.id, field.type, field.required]), [
    ['name', 'text', true], ['email', 'email', true], ['address', 'textarea', false],
  ]);
  const ids = Object.keys(CreateContactSchema.shape);
  assert.deepEqual(fields.map(f => f.id), ids);
  assert.deepEqual(fields.map(f => f.maxLength), specification.features.map(f => f.maxLength));
  assert.deepEqual(new ContactTable([]).getTableShape().columns.map(c => c.key), ids);
  assert.deepEqual(ContactInputSchema.parse(input), { name: input.name, email: 'ada@example.org', address: '' });
  const html = renderToStaticMarkup(await ContactController.createForm());
  assert.match(html, /New Contact/);
  const email = html.match(/<input\b[^>]*\bname="email"[^>]*>/i)?.[0] ?? '';
  assert.match(email, /type="email"/i);
  assert.match(email, /maxLength="254"/i);
  assert.match(email, /\brequired\b/);
  assert.match(html, /<textarea[^>]*name="address"/);
  const view = new ContactView({
    ...ContactInputSchema.parse(input), id: crypto.randomUUID(), createdAt: new Date(), updatedAt: new Date(),
  });
  const edit = await view.display('edit', 'jsx', actions);
  assert.match(renderToStaticMarkup(edit.data), /Edit Contact/);
  assert.match(renderToStaticMarkup(edit.data), /Ada Bell/);
  for (const format of ['json', 'html', 'xml'] as const) {
    const result = await view.display('edit', format, actions);
    assert.equal(result.status, 'success');
    assert.match(String(result.data), /Ada Bell/);
  }
  const invalid = await ContactController.save(null, form({ ...input, email: 'invalid' }));
  assert.ok(invalid?.errors?.email);
});

test('Agent context exposes declaration facts without business rows', async () => {
  const context = await GET().json();
  assert.equal(context.schema.id, 'business.contacts');
  assert.equal(context.facts.length, 8);
  assert.ok(context.dependencies.some((edge: { from: string; to: string; type: string }) =>
    edge.from === 'sdsl.PlanSpec:contact.search' && edge.type === 'reads' &&
    edge.to === 'sdsl.FeatureSpec:contact.email'));
  assert.doesNotMatch(JSON.stringify(context), /@example\.org/i);
});

// Only the runner supplies this URL, pointing at its disposable test database.
test.runIf(process.env.MVC_TEST_DATABASE)('the generated controller uses the Prisma adapter', async () => {
  process.env.DATABASE_URL = process.env.MVC_TEST_DATABASE;
  const { getPrisma } = await import('@data/client');
  const list = (query = '') => ContactModel.findAll(resolveRecordList(specification, query));
  try {
    const data = form(input);
    const injected = crypto.randomUUID();
    data.set('id', injected);
    await assert.rejects(ContactController.save(null, data), /NEXT_REDIRECT/);
    const { rows } = await list('ADA@EXAMPLE.ORG');
    assert.equal(rows.length, 1);
    const id = rows[0].id;
    assert.notEqual(id, injected);
    assert.equal(rows[0].email, 'ada@example.org');
    const duplicate = await ContactController.save(null, form(input));
    assert.ok(duplicate?.errors?.email);
    await assert.rejects(ContactController.save(id, form({ ...input, address: 'Park Lane' })), /NEXT_REDIRECT/);
    assert.equal((await ContactController.load(id)).address, 'Park Lane');
    await assert.rejects(ContactController.deleteContact(id), /NEXT_REDIRECT/);
    assert.equal((await list()).rows.length, 0);
  } finally {
    await getPrisma().$disconnect();
  }
});
