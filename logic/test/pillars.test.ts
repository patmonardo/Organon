import { expect, it } from 'vitest';
import { BaseSchema, FormDBFormSchema } from '../src/schema';
import { FormDB } from '../src/repository/formdb';
import { Repos } from '../src/repository/pillars';
import { makeInMemoryRepository } from '../src/repository/memory';
import example from '../examples/formdb.json';

const sample = new FormDB(example).givenForm('supplier.contact')!;

it('indexes the six flat representations without requiring a Base header', async () => {
  const form = Repos.form(), context = Repos.context(), morph = Repos.morph();
  const entity = Repos.entity(), property = Repos.property(), aspect = Repos.aspect();
  await form.create({ ...sample.form, tags: [{ value: 'order', label: 'Orders' }] });
  await context.create(sample.context);
  await morph.create(sample.morph);
  await entity.create(sample.entity);
  await property.create(sample.property);
  await aspect.create(sample.aspect);
  expect(await form.byTag('order')).toEqual(await form.byType('FormShape'));
  expect((await form.byTag('order'))[0].id).toBe(sample.form.id);
  for (const [repo, doc] of [[context, sample.context], [morph, sample.morph],
    [entity, sample.entity], [property, sample.property], [aspect, sample.aspect]] as const) {
    expect(await repo.byType(doc.type)).toEqual([doc]);
    expect(await repo.get(doc.id)).toEqual(doc);
    expect(await repo.delete(doc.id)).toBe(true);
    expect(await repo.byType(doc.type)).toEqual([]);
  }
});

it('keeps revisions and indexes intact across failed updates and changes to detached results', async () => {
  const repo = Repos.property();
  const p = await repo.create({ id: 'p', type: 'law', tags: ['first'] });
  p.tags!.push('other');
  expect((await repo.get('p'))?.tags).toEqual(['first']);
  await expect(repo.update('p', { id: 'elsewhere' })).rejects.toThrow(/id/);
  await repo.update('p', { tags: ['next'] }, { expectedRevision: 0 });
  await expect(repo.update('p', {}, { expectedRevision: 0 })).rejects.toThrow(/conflict/);
  expect(await repo.byTag('first')).toEqual([]);
  expect((await repo.byTag('next'))[0].id).toBe('p');
  const base = makeInMemoryRepository(BaseSchema);
  await base.create({ shape: { core: { id: 'x', type: 'base' }, state: { tags: ['t'] } } });
  expect((await base.update('x', {}, { expectedRevision: 0 })).revision).toBe(1);
  expect(await base.byTag('t')).toEqual(await base.byType('base'));
});

it('checks Form references, Context conditions and Entity values before accepting a record', async () => {
  await expect(Repos.form().create({ ...sample.form, fields: [] })).rejects.toThrow(/CONTAINS_FIELD/);
  await expect(Repos.context().create({ ...sample.context,
    facets: { conditions: [{ id: 'c' }] } } as typeof sample.context)).rejects.toThrow(/constraint/);
  await expect(Repos.entity().create({ ...sample.entity, values: { record: 1 } })).rejects.toThrow(/Empirical/);
  const db = new FormDB({ forms: [{ ...sample.form, options: [{ label: 'First', value: 1 }] }] });
  expect(db.graph().links).toContainEqual(expect.objectContaining({ source: 'FormShape/supplier', kind: 'HAS_OPTION' }));
});

// Use a single rollback-only transaction for all public repository methods.
// No seeding, cleanup against live records or shared schema changes.
it.skipIf(process.env.ORGANON_FORMDB_NEO4J !== '1')('round-trips all six representations through Neo4j', async () => {
  const { Neo4jConnection, defaultConnection, FormShapeRepository, ContextRepository,
    MorphRepository, EntityShapeRepository, PropertyShapeRepository, AspectShapeRepository } =
    await import('../src/repository');
  const session = defaultConnection.getSession();
  const tx = session.beginTransaction({ timeout: 30000 });
  const connection = new Neo4jConnection();
  const run = (fn: (transaction: typeof tx) => unknown) => fn(tx);
  connection.getSession = () => ({ executeRead: run, executeWrite: run, close: async () => {} }) as unknown as typeof session;
  const id = crypto.randomUUID(), type = 'test.' + id, tags = [id + '-2', id + '-1'];
  try {
    const forms = new FormShapeRepository(connection);
    const contexts = new ContextRepository(connection);
    const morphs = new MorphRepository(connection);
    const entities = new EntityShapeRepository(connection);
    const properties = new PropertyShapeRepository(connection);
    const aspects = new AspectShapeRepository(connection);
    const shape = FormDBFormSchema.parse({
      id, name: 'Fixture', title: 'Fixture title', schemaId: id, isValid: false,
      tags: [{ value: id, label: 'Original' }], options: [{ value: { x: 0 }, label: 'Object' }],
      data: { source: { type: 'entity' } }, dialectic: { morph: { telos: 'facticity' } },
      fields: [{ id: 'b', options: [{ label: 'No', value: false }, { label: 'Yes', value: true }] },
        { id: 'a', validation: { min: 0 }, meta: { sectionHint: 's' } }],
      layout: { id: 'l', columns: 'double', sections: [{ id: 's', fields: ['a', 'b'] }],
        actions: [{ id: 'save', type: 'submit' }], responsive: { fieldArrangement: 'natural' } },
    });
    const saved = await forms.saveForm(shape);
    expect(saved).toEqual({ ...shape, updatedAt: saved.updatedAt });
    const copy = await forms.saveForm({ ...shape, id: id + 'copy', tags: [{ value: id, label: 'Other' }] });
    expect(await forms.getFormById(id)).toEqual(saved);
    expect(await forms.findForms({ tags: [id], name: 'title' })).toEqual(expect.arrayContaining([saved, copy]));
    expect(await forms.getFormsBySchema(id)).toHaveLength(2);
    const links = await tx.run(`MATCH (f:FormShape {id: $id})-[:HAS_LAYOUT]->()-[:HAS_SECTION]->()
      -[:CONTAINS_FIELD]->(field)<-[:HAS_FIELD]-(owner) RETURN owner.id AS id`, { id });
    expect(links.records.map(r => r.get('id'))).toEqual([id, id]);
    const updated = await forms.saveForm({ ...saved, tags: [], options: [], fields: [],
      layout: { id: 'empty', sections: [], actions: [] }, schemaId: undefined });
    expect(updated).toMatchObject({ tags: [], options: [], fields: [], layout: { id: 'empty' } });
    expect(await forms.getFormsBySchema(id)).toEqual([copy]);
    expect(await forms.deleteForm(id)).toBe(true);
    expect(await forms.getFormById(copy.id)).toEqual(copy);

    const c = await contexts.saveContext({ ...sample.context, id, type });
    expect(await contexts.getContextById(id)).toEqual(c);
    expect(await contexts.findContexts({ type })).toEqual([c]);
    const m = await morphs.saveMorph({ ...sample.morph, id, type, tags,
      composition: { kind: 'pipeline', mode: 'sequential', steps: ['b', 'a'] } });
    expect(m.composition.steps).toEqual(['b', 'a']);
    expect(await morphs.getMorphById(id)).toEqual(m);
    expect(await morphs.findMorphs({ type, inputType: m.inputType })).toEqual([m]);
    const particulars = [{ id: 'part', type, role: 'preserved' }];
    const e = await entities.saveEntity({ ...sample.entity, id, type, tags, particulars, formId: copy.id });
    await expect(entities.saveEntity({ ...e, values: { email: 'private' } })).rejects.toThrow(/Empirical/);
    expect(e.particulars).toEqual(particulars);
    expect(await entities.getEntityById(id)).toEqual(e);
    expect(await entities.findEntities({ type, tags })).toEqual([e]);
    const p = await properties.saveProperty({ ...sample.property, id, type, tags });
    expect(await properties.getPropertyById(id)).toEqual(p);
    expect(await properties.findProperties({ type, tags })).toEqual([p]);
    const a = await aspects.saveAspect({ ...sample.aspect, id, type, tags });
    expect(await aspects.getAspectById(id)).toEqual(a);
    expect(await aspects.findAspects({ type, tags })).toEqual([a]);
    const changed = await aspects.saveAspect({ ...a, tags: [], createdAt: 1 });
    expect(changed.createdAt).toBe(a.createdAt);
    expect(await aspects.findAspects({ type, tags })).toEqual([]);
    expect(await properties.findProperties({ type, tags })).toEqual([p]);
    await tx.run('MATCH (p:Property {id: $id}) SET p.facets = $bad', { id, bad: '{' });
    await expect(properties.getPropertyById(id)).rejects.toThrow(/Property.facets/);
    await expect(properties.findProperties({ type })).rejects.toThrow(/Property.facets/);
    expect(await contexts.deleteContext(id)).toBe(true);
    expect(await morphs.deleteMorph(id)).toBe(true);
    expect(await entities.deleteEntity(id)).toBe(true);
    expect(await properties.deleteProperty(id)).toBe(true);
    expect(await aspects.deleteAspect(id)).toBe(true);
  } finally {
    try { await tx.rollback(); }
    finally { await session.close(); await defaultConnection.close(); }
  }
}, 35000);
