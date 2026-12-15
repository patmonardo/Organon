import { describe, expect, it } from 'vitest';
import { ContextDocumentSchema } from '@organon/task';
import { defineRecord, recordShape, RecordSpecSchema } from '../src/sdsl/record';
import { prepareRecord } from '../src/sdsl/record-model';
import { recordContext } from '../src/sdsl/record-context';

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
    for (const change of [{ id: 'mail' }, { id: 'constructor' }, { kind: 'unknown' }, { modelId: 'other' }]) {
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
