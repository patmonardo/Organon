import { z } from 'zod';
import { SdslFeatureSpecSchema, SdslModelSpecSchema, SdslSpecificationSchema } from '@organon/logic';
import { FormFieldSchema, FormShapeSchema } from './types';

// A design must be stable across reads. Timestamps belong to instances.
const timestamps = { createdAt: true, updatedAt: true } as const;
const RecordShapeSchema = FormShapeSchema.omit(timestamps).extend({
  fields: z.array(FormFieldSchema.omit(timestamps)),
});

// A small SDSL for a single model whose Features hold string values.
// Feature kinds are semantic. The choice of control belongs to the projection.
export const RecordFeatureSchema = SdslFeatureSpecSchema.extend({
  id: z.string().regex(/^[a-z][a-zA-Z0-9_]*$/),
  modelId: z.string().min(1),
  kind: z.enum(['text', 'email', 'address']),
  required: z.boolean(),
  unique: z.boolean().default(false),
  maxLength: z.int().positive(),
});

export const RecordSpecSchema = SdslSpecificationSchema.extend({
  models: z.tuple([SdslModelSpecSchema]),
  features: z.array(RecordFeatureSchema).min(1),
}).superRefine(({ models, features }, ctx) => {
  const ids = new Set<string>();
  features.forEach(({ id, modelId }, index) => {
    if (modelId !== models[0]?.id) {
      ctx.addIssue({ code: 'custom', path: ['features', index, 'modelId'],
        message: 'Feature must belong to this model' });
    }
    if (ids.has(id) || id in Object.prototype) {
      ctx.addIssue({ code: 'custom', path: ['features', index, 'id'],
        message: 'Duplicate or reserved feature id' });
    }
    ids.add(id);
  });
});

export type RecordSpec = z.infer<typeof RecordSpecSchema>;

function valueSchema(feature: RecordSpec['features'][number]): z.ZodType<string> {
  const { label, required, maxLength, kind } = feature;
  let value = z.string().trim().max(maxLength, `${label} exceeds ${maxLength} characters`);
  if (required) value = value.min(1, `${label} is required`);
  if (kind === 'email') value = value.toLowerCase().email('Enter a valid email address');
  return required ? value : z.union([value, z.string().trim().length(0)]).default('');
}

export function defineRecord<const K extends string>(
  input: z.input<typeof RecordSpecSchema> & { features: { id: K }[] },
) {
  const specification = RecordSpecSchema.parse(input);
  const [model] = specification.models;
  const { features } = specification;
  const shape = RecordShapeSchema.parse({
    id: model.id,
    name: model.label,
    fields: features.map(({ id, label, kind, required, maxLength }) => ({
      id, label, required,
      type: kind === 'address' ? 'textarea' : kind,
      validation: { maxLength },
    })),
  });

  // Preserve the literal Feature ids for typed persistence adapters.
  const fields = Object.fromEntries(features.map(f => [f.id, valueSchema(f)])) as Record<K, z.ZodType<string>>;
  return { specification, shape, values: z.strictObject(fields) };
}
