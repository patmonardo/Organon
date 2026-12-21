import { z } from 'zod';
// This schema also validates browser previews. The Logic barrel loads Node adapters.
import { SdslFeatureSpecSchema, SdslModelSpecSchema, SdslSpecificationSchema } from '@organon/logic/dist/schema/sdsl.js';
import { RecordPlanSchema } from './record-plan';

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
  plans: z.array(RecordPlanSchema).default([]),
}).superRefine(({ models, features, plans }, ctx) => {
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
  const operations = new Set<string>();
  plans.forEach((plan, index) => {
    const path = ['plans', index];
    if (plan.modelId !== models[0]?.id) {
      ctx.addIssue({ code: 'custom', path: [...path, 'modelId'], message: 'Plan must belong to this model' });
    }
    if (operations.has(plan.id)) {
      ctx.addIssue({ code: 'custom', path: [...path, 'id'], message: 'Duplicate record plan' });
    }
    operations.add(plan.id);
    if (plan.id === 'list' && !ids.has(plan.orderBy.featureId)) {
      ctx.addIssue({ code: 'custom', path: [...path, 'orderBy', 'featureId'], message: 'Unknown sort Feature' });
    }
    if (plan.id === 'search') {
      if (!plans.some(p => p.id === 'list')) {
        ctx.addIssue({ code: 'custom', path, message: 'Search requires a list plan' });
      }
      const searched = new Set<string>();
      plan.featureIds.forEach((id, i) => {
        if (!ids.has(id) || searched.has(id)) {
          ctx.addIssue({ code: 'custom', path: [...path, 'featureIds', i], message: 'Unknown or duplicate search Feature' });
        }
        searched.add(id);
      });
    }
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

export type RecordDeclaration<K extends string> =
  z.input<typeof RecordSpecSchema> & { features: { id: K }[] };

// Prepare the Model and its value validator before choosing a View.
// Uniqueness is a persistence constraint, not a property of one submitted value.
export function prepareRecord<const K extends string>(input: RecordDeclaration<K>) {
  const specification = RecordSpecSchema.parse(input);
  return { specification, values: recordValues<K>(specification) };
}

export function recordValues<K extends string = string>({ features }: RecordSpec) {
  // Preserve the literal Feature ids for typed persistence adapters.
  const fields = Object.fromEntries(features.map(f => [f.id, valueSchema(f)])) as Record<K, z.ZodType<string>>;
  return z.strictObject(fields);
}
