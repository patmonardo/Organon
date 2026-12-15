import { expect, it } from 'vitest';
import { RecordSpecSchema, resolveRecordList } from '@organon/model/sdsl/record';
import { getPrisma } from '@data/client';
import { contact } from '@data/schema/contact';
import { ContactModel } from './contact';

it('uses the declared search fields, order and page size for both rows and count', async () => {
  const spec = RecordSpecSchema.parse({
    ...contact.specification,
    plans: [
      { id: 'list', label: 'List', modelId: 'contact', pageSize: 1, orderBy: { featureId: 'email', direction: 'desc' } },
      { id: 'search', label: 'Search', modelId: 'contact', featureIds: ['address'] },
    ],
  });
  const prisma = getPrisma();
  const rows = await prisma.contact.createManyAndReturn({ data: [
    { name: 'A', email: 'a@example.invalid', address: 'Spring Street' },
    { name: 'B', email: 'b@example.invalid', address: 'Spring Street' },
    { name: 'Spring Street', email: 'c@example.invalid', address: 'Hill Road' },
  ] });
  try {
    const page = (n: string) => ContactModel.list(resolveRecordList(spec, ' SPRING ', n));
    expect(await page('1')).toMatchObject({ rows: [{ name: 'B' }], totalPages: 2 });
    expect(await page('2')).toMatchObject({ rows: [{ name: 'A' }], totalPages: 2 });
  } finally {
    await prisma.contact.deleteMany({ where: { id: { in: rows.map(row => row.id) } } });
  }
});
