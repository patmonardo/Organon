import { z } from 'zod';
import { prepareRecord, type RecordDeclaration, type RecordSpec } from './record-model';
import { FormFieldSchema, FormShapeSchema } from './types';

// A design must be stable across reads. Timestamps belong to instances.
const timestamps = { createdAt: true, updatedAt: true } as const;
const RecordShapeSchema = FormShapeSchema.omit(timestamps).extend({
  fields: z.array(FormFieldSchema.omit(timestamps)),
});

export * from './record-model';
export * from './record-plan';

export function recordShape(specification: RecordSpec) {
  const [model] = specification.models;
  const { features } = specification;
  return RecordShapeSchema.parse({
    id: model.id,
    name: model.label,
    fields: features.map(({ id, label, kind, required, maxLength }) => ({
      id, label, required,
      type: kind === 'address' ? 'textarea' : kind,
      validation: { maxLength },
    })),
  });
}

// The Dashboard convenience API combines preparation with the Form projection.
export function defineRecord<const K extends string>(input: RecordDeclaration<K>) {
  const { specification, values } = prepareRecord(input);
  return { specification, shape: recordShape(specification), values };
}
