import { z } from 'zod';

// Logic's column names in ApplicationForm.specifications and in the VM trace.
// A FormDB declaration binds all six positions together.
export const formPillars = {
  form:     { key: 'principle.shape',   trace: 'principle_shape' },
  context:  { key: 'principle.context', trace: 'principle_context' },
  morph:    { key: 'principle.morph',   trace: 'principle_morph' },
  entity:   { key: 'effect.entity',     trace: 'effect_entity' },
  property: { key: 'effect.property',   trace: 'effect_property' },
  aspect:   { key: 'effect.aspect',     trace: 'effect_aspect' },
} as const;
const pillars = Object.values(formPillars);
type Specifications = Record<string, string>;

export function hasFormDBReferences(specs?: Specifications) {
  return !!specs && pillars.some(({ key }) => Object.hasOwn(specs, key));
}

export const FormSpecificationsSchema = z.record(z.string(), z.string()).superRefine((specs, ctx) => {
  if (!hasFormDBReferences(specs)) return;
  for (const { key } of pillars) {
    if (!specs[key] || specs[key].trim() !== specs[key]) {
      ctx.addIssue({ code: 'custom', path: [key], message: 'Missing or invalid FormDB reference' });
    }
  }
});

const id = z.string().min(1);
export const MonadicEvaluationSchema = z.enum(['Pending', 'Succeeded', 'Failed']);
export const GivenFormSevenFoldTraceSchema = z.object({
  application_form: id,
  principle_shape: id, principle_context: id, principle_morph: id,
  effect_entity: id, effect_property: id, effect_aspect: id,
  monadic_evaluation: MonadicEvaluationSchema,
});
export const PreparedGivenFormsSchema = z.array(GivenFormSevenFoldTraceSchema.extend({
  monadic_evaluation: z.literal('Pending'),
}));
export type GivenFormSevenFoldTrace = z.output<typeof GivenFormSevenFoldTraceSchema>;

// Older Forms supply a common Principle and derive effects from appearance.
// Preserve their positional check without imposing it on FormDB identities.
function matchesFormTrace(row: GivenFormSevenFoldTrace, specs?: Specifications) {
  if (hasFormDBReferences(specs)) return pillars.every(({ key, trace }) => row[trace] === specs?.[key]);
  return row.principle_shape === formPillars.form.key &&
    row.principle_context === formPillars.context.key && row.principle_morph === formPillars.morph.key;
}

// The Form service checks the submitted Program. Recorded evidence is
// checked against the contract captured with that evaluation.
type Application = { name?: string; specifications?: Specifications };
export function agreesWithFormDB(apps: Application[], selected: string[] | undefined, rows: GivenFormSevenFoldTrace[]) {
  const names = selected?.length ? selected : apps.map(app => app.name);
  return rows.length === names.length && rows.every((row, i) => {
    const app = apps.find(a => a.name === names[i]);
    return app && row.application_form === app.name && matchesFormTrace(row, app.specifications);
  });
}
