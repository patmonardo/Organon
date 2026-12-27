import { describe, expect, it } from 'vitest';
import { workbench } from '../workbench/idea';
import { RecordConflict, RepositoryModel } from '../src/data/record-repository';
import { repositoryController } from '../src/execution/record-controller';
import { prismaSchema } from '../src/generator/prisma';
import { RecordRepositorySchema, RecordSpecSchema } from '../src/sdsl/record-model';

const record = workbench.components[0];
if (record.kind !== 'record') throw new Error('Expected a Workbench record.');
const supplier = RecordSpecSchema.parse(record.record);
const entry = { id: 'entry', label: 'Entry', identity: 'increment' };
const reference = {
  id: 'supplierId', modelId: 'entry', label: 'Supplier', required: true,
  references: { modelId: 'supplier', field: 'supplier', inverse: 'entries' },
};
const units = { id: 'units', modelId: 'entry', label: 'Units', datatype: 'integer', required: true };
const repository = {
  ...supplier,
  models: [...supplier.models, entry],
  features: [...supplier.features, reference, units],
};

describe('Record Repository', () => {
  it('validates drafts before a write and returns conflicts to the declared field', async () => {
    const writes: Record<string, string>[] = [];
    class Sample extends RepositoryModel {
      async list() { return { rows: [], count: 0, totalPages: 1 }; }
      async find() { return null; }
      async remove() { return false; }
      protected async write(_id: string | null, data: Record<string, string>) {
        writes.push(data);
        if (writes.length > 1) throw new RecordConflict('Duplicate', 'email');
        return { id: 'first' };
      }
    }
    const spec = RecordSpecSchema.parse(supplier);
    const model = new Sample(spec);
    const controller = repositoryController(model, () => { throw new Error('Unexpected render'); });
    const form = new FormData();
    form.set('name', ' Test ');
    form.set('id', 'ignored');
    expect((await controller.save(null, form)).ok).toBe(false);
    expect(writes).toHaveLength(0);
    form.set('email', 'First@Example.org');
    expect(await controller.save(null, form)).toEqual({ ok: true, id: 'first' });
    expect(writes).toEqual([{ name: 'Test', email: 'first@example.org', address: '' }]);
    expect(await controller.save(null, form)).toMatchObject({
      ok: false, draft: { errors: { email: ['Order email is already in use.'] } },
    });
    expect(await controller.open(['missing'])).toBeNull();
    const readOnly = new Sample({ ...spec, plans: spec.plans.filter(p => p.id === 'list') });
    const reader = repositoryController(readOnly, () => { throw new Error('Unexpected render'); });
    await expect(reader.save(null, form)).rejects.toThrow(/create/);
    await expect(reader.remove('first')).rejects.toThrow(/delete/);
    expect(writes).toHaveLength(2);
  });

  it('reads the Editor declaration from JSON and keeps Plans out of the DDL', () => {
    const form = RecordSpecSchema.parse(supplier);
    const saved = JSON.parse(JSON.stringify(form));
    const spec = RecordRepositorySchema.parse(saved);
    expect(spec.models[0].identity).toBe('uuid');
    expect(spec.plans).toEqual(supplier.plans);
    expect(spec.features.map(f => f.datatype)).toEqual(['string', 'string', 'string']);
    expect(prismaSchema(spec)).toBe(prismaSchema({ ...supplier, plans: [] }));
    expect(prismaSchema(saved)).toContain('email String @unique @db.VarChar(254)');
    expect(prismaSchema(saved)).toContain('address String? @db.VarChar(500)');
  });

  it('generates both ends of a relationship from one Feature', () => {
    const schema = prismaSchema(repository);
    expect(schema).toContain('model Entry {\n  id Int @id @default(autoincrement())');
    expect(schema).toContain('units Int');
    expect(schema).toContain('entries Entry[] @relation("entry.supplierId")');
    expect(schema).toContain('supplier Supplier @relation("entry.supplierId", fields: [supplierId], references: [id])');
    const optional = { ...reference, required: false, unique: true };
    const single = prismaSchema({ ...repository, features: [...supplier.features, optional] });
    expect(single).toContain('entries Entry?');
    expect(single).toContain('supplierId String? @unique');
    expect(single).toContain('supplier Supplier?');
  });

  it('keeps storage types explicit when the string Editor cannot represent them', () => {
    const features = supplier.features.map(f => f.id === 'name'
      ? { ...f, datatype: 'boolean', maxLength: undefined } : f);
    const typed = { ...supplier, features, plans: [] };
    expect(prismaSchema(typed)).toContain('name Boolean');
    expect(RecordSpecSchema.safeParse(typed).success).toBe(false);
    expect(RecordSpecSchema.safeParse(RecordRepositorySchema.parse(supplier)).success).toBe(true);
  });

  it('resolves search and order within the owning Model', () => {
    const list = { ...supplier.plans[0], modelId: 'entry' };
    const search = { ...supplier.plans[1], modelId: 'entry', featureIds: ['name'] };
    const both = { ...repository, plans: [...supplier.plans, list, search] };
    expect(() => prismaSchema(both)).toThrow(/sort Feature/);
    const features = [...repository.features, { ...supplier.features[0], modelId: 'entry' }];
    expect(prismaSchema({ ...both, features })).toContain('model Entry');
    expect(() => prismaSchema({ ...both, features, plans: [...supplier.plans, search] })).toThrow(/list plan/);
    expect(() => prismaSchema({ ...both, features, plans: [list, { ...search, featureIds: ['units'] }] }))
      .toThrow(/string Feature/);
  });

  it('refuses conflicting names, invalid identifiers and incompatible references', () => {
    for (const patch of [
      { id: 'id' }, { id: 'supplier' }, { id: 'x\nmodel Extra' },
      { references: { ...reference.references, inverse: 'email' } },
      { references: { ...reference.references, modelId: 'missing' } },
      { datatype: 'integer' }, { datatype: 'arbitrary' },
    ]) {
      expect(() => prismaSchema({ ...repository, features: [...supplier.features, { ...reference, ...patch }] }))
        .toThrow();
    }
    expect(() => prismaSchema({ ...repository, models: [...repository.models, entry] })).toThrow(/Duplicate Model/);
    expect(() => prismaSchema({ ...repository, models: [...repository.models, { id: 'int', label: 'Integer' }] }))
      .toThrow(/Reserved Prisma/);
  });
});
