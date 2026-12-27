import { z } from 'zod';
import {
  SdslFeatureSpecSchema, SdslModelSpecSchema, SdslSpecificationSchema,
  SdslIdentitySchema, SdslDatatypeSchema, SdslReferenceSchema, type SdslSpecification,
} from './specification';
import { RecordPlanSchema, type RecordPlan } from './record-plan';

// The existing Form editor handles one Model with string values.
// A Feature's semantic kind is independent of its storage type.
const identifier = z.string().regex(/^[a-z][a-zA-Z0-9_]*$/);
export const RecordFeatureSchema = SdslFeatureSpecSchema.omit({ references: true }).extend({
  id: identifier.refine(id => id !== 'id', 'id is reserved for record identity'),
  modelId: z.string().min(1),
  kind: z.enum(['text', 'email', 'address']),
  required: z.boolean(),
  unique: z.boolean().default(false),
  maxLength: z.int().positive(),
  datatype: z.literal('string').optional(),
}).strict();

// A Repository can contain several Models. Record identity is separate
// from editable Features. Existing string Records use a UUID by default.
const RepositoryModel = SdslModelSpecSchema.extend({
  id: identifier,
  identity: SdslIdentitySchema.default('uuid'),
}).strict();

const RepositoryFeature = RecordFeatureSchema.extend({
  datatype: SdslDatatypeSchema.default('string'),
  kind: SdslFeatureSpecSchema.shape.kind,
  maxLength: z.int().positive().optional(),
  // The Feature holds the referenced id. Name both directions explicitly.
  references: SdslReferenceSchema.extend({ modelId: identifier, field: identifier, inverse: identifier }).optional(),
}).strict();

type Declarations = {
  models: { id: string }[];
  features: { id: string; modelId: string; datatype?: string }[];
  plans: RecordPlan[];
};

// Qualify every lookup by Model, including search and ordering. Two Models
// can each have a name Feature and a list Plan.
function validateDeclarations({ models, features, plans }: Declarations, ctx: z.RefinementCtx) {
  const owners = new Set<string>();
  models.forEach(({ id }, index) => {
    if (owners.has(id)) {
      ctx.addIssue({ code: 'custom', path: ['models', index, 'id'], message: 'Duplicate Model' });
    }
    owners.add(id);
  });
  const fields = new Map<string, string>();
  features.forEach(({ id, modelId, datatype }, index) => {
    if (!owners.has(modelId)) {
      ctx.addIssue({ code: 'custom', path: ['features', index, 'modelId'],
        message: 'Feature must belong to this model' });
    }
    const key = modelId + '.' + id;
    if (fields.has(key) || id in Object.prototype) {
      ctx.addIssue({ code: 'custom', path: ['features', index, 'id'],
        message: 'Duplicate or reserved feature id' });
    }
    fields.set(key, datatype ?? 'string');
  });
  const operations = new Set<string>();
  plans.forEach((plan, index) => {
    const path = ['plans', index];
    const prefix = plan.modelId + '.';
    if (!owners.has(plan.modelId)) {
      ctx.addIssue({ code: 'custom', path: [...path, 'modelId'], message: 'Plan must belong to this model' });
    }
    if (operations.has(prefix + plan.id)) {
      ctx.addIssue({ code: 'custom', path: [...path, 'id'], message: 'Duplicate record plan' });
    }
    operations.add(prefix + plan.id);
    if (plan.id === 'list' && !fields.has(prefix + plan.orderBy.featureId)) {
      ctx.addIssue({ code: 'custom', path: [...path, 'orderBy', 'featureId'], message: 'Unknown sort Feature' });
    }
    if (plan.id === 'search') {
      if (!plans.some(p => p.modelId === plan.modelId && p.id === 'list')) {
        ctx.addIssue({ code: 'custom', path, message: 'Search requires a list plan' });
      }
      const searched = new Set<string>();
      plan.featureIds.forEach((id, i) => {
        if (fields.get(prefix + id) !== 'string' || searched.has(id)) {
          ctx.addIssue({ code: 'custom', path: [...path, 'featureIds', i], message: 'Expected a distinct string Feature of this Model' });
        }
        searched.add(id);
      });
    }
  });
}

const plans = z.array(RecordPlanSchema).default([]);
export const RecordSpecSchema = SdslSpecificationSchema.extend({
  models: z.tuple([SdslModelSpecSchema.extend({ identity: z.literal('uuid').optional() }).strict()]),
  features: z.array(RecordFeatureSchema).min(1),
  plans,
}).superRefine(validateDeclarations);

// JSON input for a Repository Provider. Parse the same declaration used by
// the Editor, without requiring a Form, a database client or a live MetaFrame.
export const RecordRepositorySchema = SdslSpecificationSchema.extend({
  models: z.array(RepositoryModel).min(1),
  features: z.array(RepositoryFeature).min(1),
  plans,
}).superRefine(validateDeclarations).superRefine(({ models, features }, ctx) => {
  const identities = new Map(models.map(m => [m.id, m.identity]));
  const names = new Set(models.map(m => m.id + '.id'));
  features.forEach(({ id, modelId, datatype, maxLength, references }, index) => {
    const reject = (field: string, message: string) =>
      ctx.addIssue({ code: 'custom', path: ['features', index, field], message });
    const reserve = (owner: string, name: string, field: string) => {
      const key = owner + '.' + name;
      if (names.has(key) || name in Object.prototype) reject(field, 'Conflicting Record field ' + key);
      names.add(key);
    };
    reserve(modelId, id, 'id');
    if (maxLength !== undefined && datatype !== 'string') {
      reject('maxLength', 'Only string Features have a maximum length');
    }
    if (!references) return;
    const identity = identities.get(references.modelId);
    if (!identity) {
      reject('references', 'Unknown referenced Model');
      return;
    }
    if (datatype !== (identity === 'increment' ? 'integer' : 'string')) {
      reject('datatype', 'Feature type must match the referenced identity');
    }
    reserve(modelId, references.field, 'references');
    reserve(references.modelId, references.inverse, 'references');
  });
});

export type RecordRepositorySpec = z.infer<typeof RecordRepositorySchema>;

export type RecordSpec = z.infer<typeof RecordSpecSchema>;

// A Species opts into the existing Repository generator. Keep the authored
// fields for the Record editor, which has its own, narrower Feature contract.
export function modelDataFor(specification?: SdslSpecification) {
  if (!specification?.requiresModelData) return;
  const { requiresModelData, ...declaration } = specification;
  // Storage depends only on Models and Features. Each Species checks
  // its own Plans, including operations outside the Record editor.
  const { id, title, classification, models, features } = declaration;
  const repository = RecordRepositorySchema.parse({ id, title, classification, models, features });
  return { declaration, repository };
}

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
