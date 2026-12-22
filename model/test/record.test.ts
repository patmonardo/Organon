import { describe, expect, it } from 'vitest';
import { ContextDocumentSchema } from '@organon/agent';
import { defineRecord, recordShape, RecordSpecSchema, requireRecordPlan, resolveRecordList } from '../src/sdsl/record';
import { prepareRecord } from '../src/sdsl/record-model';
import { recordAgent, recordContext } from '../src/sdsl/record-context';

const { specification, shape, values } = defineRecord({
  id: 'directory',
  title: 'Directory',
  classification: { genus: 'record', species: 'person' },
  models: [{ id: 'person', label: 'Person' }],
  features: [
    { modelId: 'person', id: 'title', label: 'Title', kind: 'text', required: true, maxLength: 8 },
    { modelId: 'person', id: 'mail', label: 'Email', kind: 'email', required: true, maxLength: 80 },
    { modelId: 'person', id: 'home', label: 'Address', kind: 'address', required: false, maxLength: 40 },
  ],
});

describe('Model and Feature declarations', () => {
  it('prepares one record for independent Agent and Form projections', () => {
    const prepared = prepareRecord(specification);
    expect(prepared).not.toHaveProperty('shape');
    expect(prepared.values.parse({ title: ' Pat ', mail: 'A@Example.org' }).mail).toBe('a@example.org');
    const context = recordContext(prepared.specification);
    expect(context.facts[2].value).toMatchObject({ id: 'home', kind: 'address' });
    expect(recordShape(prepared.specification)).toEqual(shape);
    expect(context.facts.map(fact => fact.value)).toEqual(specification.features);
  });

  it('rejects duplicate ids, unsupported kinds and orphan features', () => {
    for (const change of [{ id: 'mail' }, { id: 'id' }, { id: 'constructor' }, { kind: 'unknown' }, { modelId: 'other' }]) {
      const [first, ...rest] = specification.features;
      const features = [{ ...first, ...change }, ...rest];
      expect(RecordSpecSchema.safeParse({ ...specification, features }).success).toBe(false);
    }
  });

  it('derives the Form controls and validation from re-readable data', () => {
    const restored = defineRecord(JSON.parse(JSON.stringify(specification)));
    expect(restored.shape).toEqual(shape);
    expect(shape.fields.map(field => field.type)).toEqual(['text', 'email', 'textarea']);
    expect(shape.fields[2].validation?.maxLength).toBe(40);
    const valid = { title: ' Pat ', mail: 'A@Example.org' };
    expect(restored.values.parse(valid)).toEqual({ title: 'Pat', mail: 'a@example.org', home: '' });
    for (const invalid of [{ title: ' ' }, { mail: 'invalid' }, { home: 'x'.repeat(41) }, { extra: true }]) {
      expect(values.safeParse({ ...valid, ...invalid }).success).toBe(false);
    }
  });

  it('keeps feature identity, constraints and provenance in the Agent projection', () => {
    const context = ContextDocumentSchema.parse(recordContext(specification));
    expect(context.schema.requiredFields).toEqual(['sdsl.FeatureSpec:person.title', 'sdsl.FeatureSpec:person.mail']);
    expect(context.schema.optionalFields).toEqual(['sdsl.FeatureSpec:person.home']);
    expect(context.facts.map(fact => fact.value)).toEqual(specification.features);
    expect(context.facts.every(fact => fact.provenance === 'asserted')).toBe(true);
    expect(recordContext(specification).facts).toEqual(context.facts);
  });
});

const list = {
  modelId: 'person', id: 'list', label: 'Directory', pageSize: 5,
  orderBy: { featureId: 'title', direction: 'desc' },
} as const;
const search = { modelId: 'person', id: 'search', label: 'Find', featureIds: ['mail'] } as const;

describe('Record controller plans', () => {
  it('resolves only the declared search fields and order, without a Form or a database', () => {
    const spec = RecordSpecSchema.parse({ ...specification, plans: [list, search] });
    expect(resolveRecordList(spec, '  Pat  ', '3')).toEqual({
      pageSize: 5, offset: 10, orderBy: list.orderBy, search: { term: 'Pat', featureIds: ['mail'] },
    });
    expect(resolveRecordList(spec, ' ', '-1')).toMatchObject({ offset: 0, search: undefined });
    expect(() => requireRecordPlan(spec, 'delete')).toThrow(/delete/);
    expect(() => resolveRecordList({ ...spec, plans: [list] }, 'Pat')).toThrow(/search/);
    expect(specification.plans).toEqual([]);
    expect(() => resolveRecordList(specification)).toThrow(/list/);
  });

  it('rejects ambiguous operations, foreign references and unrecognized settings', () => {
    for (const plans of [
      [list, list], [search], [{ ...list, modelId: 'other' }], [{ ...list, pageSize: 0 }],
      [{ ...list, orderBy: { featureId: 'unknown', direction: 'asc' } }],
      [list, { ...search, featureIds: ['mail', 'mail'] }], [list, { ...search, featureIds: ['id'] }],
      [{ ...list, id: 'run' }], [{ ...list, handler: 'run' }],
    ]) {
      expect(RecordSpecSchema.safeParse({ ...specification, plans }).success).toBe(false);
    }
  });

  it('keeps controller facts separate from fields and links them to declared Features', () => {
    const plans = [list, search, { modelId: 'person', id: 'edit', label: 'Edit' }];
    const spec = RecordSpecSchema.parse(JSON.parse(JSON.stringify({ ...specification, plans })));
    const context = ContextDocumentSchema.parse(recordContext(spec));
    expect(context.schema).toMatchObject({
      fieldCount: 3,
      requiredFields: ['sdsl.FeatureSpec:person.title', 'sdsl.FeatureSpec:person.mail'],
      optionalFields: ['sdsl.FeatureSpec:person.home'],
    });
    expect(context.facts.map(f => f.value)).toEqual([...specification.features, ...plans]);
    expect(context.dependencies?.filter(d => d.from.endsWith('.search'))).toEqual([
      { from: 'sdsl.PlanSpec:person.search', to: 'sdsl.FeatureSpec:person.mail', type: 'reads' },
    ]);
    expect(context.dependencies).toContainEqual({
      from: 'sdsl.PlanSpec:person.edit', to: 'sdsl.FeatureSpec:person.home', type: 'writes',
    });
    expect(recordShape(spec)).toEqual(shape);
  });
});

it('queries the declarations recorded on the bus through Agent MVC', () => {
  const spec = RecordSpecSchema.parse({ ...specification, plans: [list, search] });
  const controller = recordAgent(spec);
  expect(controller.query({ type: 'sdsl.PlanSpec' }).count).toBe(2);
  expect(controller.query({ type: 'sdsl.FeatureSpec' }).count).toBe(3);
  expect(controller.query({ fieldId: 'sdsl.FeatureSpec:person.home' }).facts[0].value)
    .toEqual(spec.features[2]);
  expect(controller.query({ provenance: 'asserted' }).facts.map(item => item.value))
    .toEqual(controller.events.map(e => e.payload));
  const context = ContextDocumentSchema.parse(controller.getView().toContextDocument());
  expect(context.facts).toEqual(recordContext(spec).facts);
  expect(context.schema.fieldCount).toBe(3);
  expect(context.constraints?.map(c => c.fieldId)).toEqual(context.schema.requiredFields);
  expect(controller.trace('sdsl.PlanSpec:person.search')?.event.payload).toEqual(search);
  expect(controller.trace('sdsl.FeatureSpec:person.missing')).toBeNull();
  expect(controller.query({ fieldId: 'sdsl.FeatureSpec:person.missing' }).count).toBe(0);
});
