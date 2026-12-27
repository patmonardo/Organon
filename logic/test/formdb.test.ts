import { expect, it } from 'vitest';
import { FormDB, createFormService, mockFormKernel, formCall } from '../src';
import { ShapeEngine } from '../src/relative/form/shape/shape-engine';
import { ContextEngine } from '../src/relative/form/context/context-engine';
import { MorphEngine } from '../src/relative/form/morph/morph-engine';
import { EntityEngine } from '../src/relative/form/entity/entity-engine';
import { PropertyEngine } from '../src/relative/form/property/property-engine';
import { AspectEngine } from '../src/relative/form/aspect/aspect-engine';
import example from '../examples/formdb.json';

it('stores the six Pillars through their engines and restores one GivenForm from JSON', async () => {
  const db = new FormDB();
  const ref = { id: 'x', type: 'test' };
  await new ShapeEngine(db).handle({ kind: 'shape.create', payload: { ...ref, name: 'Test' } });
  await new ContextEngine(db).handle({ kind: 'context.create', payload: ref });
  await new MorphEngine(db).handle({ kind: 'morph.create', payload: ref });
  await new EntityEngine(db).handle({ kind: 'entity.create', payload: { ...ref, formId: 'x' } });
  await new PropertyEngine(db).handle({ kind: 'property.create', payload: ref });
  await new AspectEngine(db).handle({ kind: 'aspect.create', payload: ref });
  await db.saveGivenForm({
    id: 'study', principle: { form: 'x', context: 'x', morph: 'x' },
    law: { entity: 'x', property: 'x', aspect: 'x' },
  });
  const restored = new FormDB(JSON.parse(JSON.stringify(db)));
  expect(restored.graph()).toEqual(db.graph());
  expect(restored.graph().nodes.map(n => n.label)).toEqual(
    ['FormShape', 'Context', 'Morph', 'Entity', 'Property', 'Aspect']);
  expect(restored.graph().links.filter(l => l.givenForm === 'study').map(l => l.reason)).toEqual([
    'contextualization', 'processing', 'determination', 'relationalization',
    ...exampleReasons,
  ]);
  expect((await new ShapeEngine(restored).getShape('x'))?.name).toBe('Test');
  expect((await new EntityEngine(restored).getEntity('x'))?.formId).toBe('x');
  await expect(restored.deleteMorph('x')).rejects.toThrow(/Unresolved/);
  expect(await restored.deleteGivenForm('study')).toBe(true);
  expect(await restored.deleteMorph('x')).toBe(true);
  expect(await restored.getMorphById('x')).toBeNull();
});

const exampleReasons = [
  'admissible form determines entity identity space',
  'context determines property validity and scope',
  'morphic processing determines coherent aspect relation',
];

it('rejects dangling links, conflicting Form references and empirical values without replacing the source', async () => {
  const db = new FormDB(example);
  const before = db.toJSON();
  const entity = before.entities[0];
  await expect(db.saveEntity({ ...entity, values: { email: 'private' } })).rejects.toThrow(/Empirical/);
  await expect(db.saveEntity({ ...entity, formId: 'elsewhere' })).rejects.toThrow(/formId/);
  await expect(db.deleteForm('supplier')).rejects.toThrow(/Unresolved/);
  await expect(db.saveForm({ ...before.forms[0], fields: [] })).rejects.toThrow(/CONTAINS_FIELD/);
  expect(db.toJSON()).toEqual(before);
  expect(() => new FormDB({ forms: [...example.forms, ...example.forms] })).toThrow(/Duplicate/);
  expect(() => new FormDB({ forms: [{ ...example.forms[0], data: { hooks: { afterLoad() {} } } }] })).toThrow(/JSON/);
});

it('isolates repeated field keys and preserves previously synced BaseFrame snapshots', async () => {
  const db = new FormDB(example);
  const previous = db.baseFrame();
  await db.saveForm({ ...db.toJSON().forms[0], id: 'buyer', name: 'Buyer' });
  const fields = db.graph().nodes.filter(n => n.label === 'FormField' && n.key === 'email');
  expect(fields.map(n => n.id)).toEqual(['FormShape/supplier/FormField/email', 'FormShape/buyer/FormField/email']);
  expect(db.graph().links.filter(l => l.kind === 'CONTAINS_FIELD' && l.target === fields[1].id))
    .toMatchObject([{ source: 'FormShape/buyer/FormLayout/editor/FormSection/details' }]);
  expect(previous.nodes[0].values).not.toContain(fields[1].id);
  expect(db.baseFrame().nodes[0].values).toContain(fields[1].id);
  await db.saveForm({ id: 'buyer', name: 'Buyer', fields: [] });
  expect(db.baseFrame().nodes[0].values).not.toContain(fields[1].id);
});

it('keeps inline transport limits out of Logic', () => {
  const db = new FormDB({ forms: [{ id: 'big', name: 'a'.repeat(257), fields: [] }] });
  expect(db.graph().nodes).toHaveLength(1);
  expect(() => db.baseFrame()).toThrow();
});

it('refreshes engine reads and BaseFrame projections only on a committed revision', async () => {
  const db = new FormDB(example);
  const shape = new ShapeEngine(db), context = new ContextEngine(db), entity = new EntityEngine(db);
  const morph = new MorphEngine(db), property = new PropertyEngine(db), aspect = new AspectEngine(db);
  async function names() {
    return [
      (await shape.getShape('supplier'))?.name, (await context.getContext('ordering'))?.name,
      (await morph.getMorph('normalize'))?.name, (await entity.getEntity('supplier'))?.name,
      (await property.getProperty('email'))?.name, (await aspect.getAspect('contact'))?.name,
    ];
  }
  const initial = await names();
  const before = db.givenForm('supplier.contact')!;
  const projection = db.baseFrame();
  await expect(db.deleteContext('ordering')).rejects.toThrow(/Unresolved/);
  expect(db.formDBRevision).toBe(0);
  expect(await names()).toEqual(initial);
  await db.saveForm({ ...before.form, name: 'S' });
  await db.saveContext({ ...before.context, name: 'C' });
  await db.saveMorph({ ...before.morph, name: 'M' });
  await db.saveEntity({ ...before.entity, name: 'E' });
  await db.saveProperty({ ...before.property, name: 'P' });
  await db.saveAspect({ ...before.aspect, name: 'A' });
  expect(await names()).toEqual(['S', 'C', 'M', 'E', 'P', 'A']);
  expect(db.formDBRevision).toBe(6);
  expect(before.entity.name).toBe('Order supplier');
  expect(db.givenForm('supplier.contact')?.entity.name).toBe('E');
  expect(db.baseFrame().nodes).not.toEqual(projection.nodes);
  expect(db.baseFrame().links).toEqual(projection.links);
});

it('projects one GivenForm to the GDSL Program contract with all six references', async () => {
  const db = new FormDB(example);
  const program = db.program('supplier.contact');
  expect(program.shape).toEqual({
    required_fields: ['name', 'email'], optional_fields: ['address'],
    validation_rules: { name: '{"maxLength":120}', email: '{"maxLength":254}', address: '{"maxLength":500}' },
  });
  expect(program.context?.conditions).toEqual(['An order requires a contact email']);
  expect(program.morph.patterns).toEqual(['form.return']);
  expect(program.applicationForms?.[0].specifications).toEqual({
    'principle.shape': 'supplier', 'principle.context': 'ordering', 'principle.morph': 'normalize',
    'effect.entity': 'supplier', 'effect.property': 'email', 'effect.aspect': 'contact',
  });
  expect(program.selectedForms).toEqual(['supplier.contact']);
  expect(() => db.program('unknown')).toThrow(/Unknown/);
  await db.saveMorph({ ...db.givenForm('supplier.contact')!.morph, config: {} });
  expect(() => db.program('supplier.contact')).toThrow();
});

it('checks the VM trace against the submitted GivenForm on preview and evaluation', async () => {
  const program = new FormDB(example).program('supplier.contact');
  // The GDSL wire contract checks a named binding without loading the client's language.
  program.gdsl = { name: 'form.program', attributes: { 'form.logic': 'studio.suppliers' } };
  program.sdsl = [{ name: 'studio.suppliers' }];
  const input = { program, user: { username: 'test' }, databaseId: 'formdb' };
  const row = {
    application_form: 'supplier.contact', monadic_evaluation: 'Pending',
    principle_shape: 'supplier', principle_context: 'ordering', principle_morph: 'normalize',
    effect_entity: 'supplier', effect_property: 'email', effect_aspect: 'contact',
  };
  const logicBinding = { name: 'studio.suppliers', version: null, sourceFeature: { origin: 'sdsl', index: 0 } };
  const service = createFormService(mockFormKernel('reflection', {
    preview: () => ({ ok: true, output: { logicBinding, selectedForms: ['supplier.contact'], givenForms: [row] } }),
    evaluate: () => ({ ok: true, output: { proof: { programForm: { linked_form: { linkReport: { logicBinding } }, pre_eval: { given_forms: [row] } } } } }),
  }));
  expect((await service.preview(input)).ok).toBe(true);
  logicBinding.sourceFeature.index = 1;
  await expect(service.preview(input)).rejects.toThrow(/SDSL/);
  logicBinding.sourceFeature.index = 0;
  row.monadic_evaluation = 'Succeeded';
  await expect(service.preview(input)).rejects.toThrow();
  expect((await service.evaluate({ ...input, graphName: 'orders' })).ok).toBe(true);
  row.monadic_evaluation = 'Pending';
  row.effect_property = 'unrelated';
  await expect(service.preview(input)).rejects.toThrow(/disagrees/);
  await expect(service.evaluate({ ...input, graphName: 'orders' })).rejects.toThrow(/disagrees/);
  row.effect_property = 'email';
  const pending = service.preview(input);
  delete program.applicationForms![0].specifications!['effect.property'];
  expect((await pending).ok).toBe(true);
  expect(() => formCall('preview', input)).toThrow(/FormDB reference/);
});
