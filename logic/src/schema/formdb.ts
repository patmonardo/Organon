import { z } from 'zod';
import { formPillars } from './form-trace';
import { FormShapeSchema } from './form';
import { ContextShapeSchema } from './context';
import { GdsFormProgramSchema, GdslMorphSchema, type GdsFormProgram } from './program';
import { MorphShapeSchema } from './morph';
import { EntityShapeSchema } from './entity';
import { PropertyShapeSchema } from './property';
import { AspectShapeSchema } from './aspect';
import { RootPrincipleEvolutionSchema, RootLawEvolutionSchema, RootPrincipleLawBridgeSchema } from './root-shapes';

// The six references describe a GivenForm in Logic. Evaluation belongs to the
// Kernel. Root Shapes supplies both sequences and their correspondences.
const ref = z.string().min(1);
export const FormDBGivenFormSchema = z.strictObject({
  id: ref,
  sdsl: ref.optional(),
  principle: z.strictObject({
    form: ref, context: ref, morph: ref,
    transitions: RootPrincipleEvolutionSchema.shape.transitions,
  }),
  law: z.strictObject({
    entity: ref, property: ref, aspect: ref,
    transitions: RootLawEvolutionSchema.shape.transitions,
  }),
  correspondences: RootPrincipleLawBridgeSchema.shape.correspondences,
});
export type FormDBGivenForm = z.input<typeof FormDBGivenFormSchema>;

// A Form owns its field namespace. Sections can only address fields in this Form.
export const FormDBFormSchema = FormShapeSchema.superRefine((form, ctx) => {
  function keys(rows: { id: string }[], path: string[]) {
    const ids = new Set<string>();
    rows.forEach(({ id }, index) => {
      if (!id || ids.has(id)) ctx.addIssue({ code: 'custom', path: [...path, index, 'id'], message: 'Duplicate or empty FormDB id' });
      ids.add(id);
    });
    return ids;
  }
  const fields = keys(form.fields, ['fields']);
  if (!form.layout) return;
  if (!form.layout.id) ctx.addIssue({ code: 'custom', path: ['layout', 'id'], message: 'Empty layout id' });
  keys(form.layout.sections ?? [], ['layout', 'sections']);
  keys(form.layout.actions ?? [], ['layout', 'actions']);
  form.layout.sections?.forEach((section, i) => section.fields?.forEach((id, j) => {
    if (!fields.has(id)) ctx.addIssue({ code: 'custom', path: ['layout', 'sections', i, 'fields', j],
      message: 'Unresolved CONTAINS_FIELD reference ' + id });
  }));
});

export const FormDBEntitySchema = EntityShapeSchema.refine(e => !Object.keys(e.values).length,
  'Empirical Entity values belong to Model, outside FormDB');

// The representation records are authoritative. BaseFrame tables are derived
// from them, so updates cannot leave a second copy of an old layout or law.
export const FormDBSchema = z.strictObject({
  // Only a client that supplies its own declaration schema can populate this table.
  sdsl: z.array(z.never({ error: 'A FormDB client must supply the declaration schema' })).default([]),
  givenForms: z.array(FormDBGivenFormSchema).default([]),
  forms: z.array(FormDBFormSchema).default([]),
  contexts: z.array(ContextShapeSchema).default([]),
  morphs: z.array(MorphShapeSchema).default([]),
  entities: z.array(FormDBEntitySchema).default([]),
  properties: z.array(PropertyShapeSchema).default([]),
  aspects: z.array(AspectShapeSchema).default([]),
});
export type FormDBSnapshot<S extends { id: string } = never> =
  Omit<z.output<typeof FormDBSchema>, 'sdsl'> & { sdsl: S[] };

// Resolve the GivenForm before projecting it. The records remain available
// to Logic even when the graph exceeds the inline BaseFrame limits.
export type FormDBPillars = {
  form: FormDBSnapshot['forms'][number];
  context: FormDBSnapshot['contexts'][number];
  morph: FormDBSnapshot['morphs'][number];
  entity: FormDBSnapshot['entities'][number];
  property: FormDBSnapshot['properties'][number];
  aspect: FormDBSnapshot['aspects'][number];
};

export type ResolvedGivenForm<S extends { id: string } = never> = FormDBPillars & {
  given: FormDBSnapshot['givenForms'][number];
  sdsl?: S;
};

export function resolveGivenForm<S extends { id: string }>(
  db: FormDBSnapshot<S>, given: FormDBSnapshot['givenForms'][number],
): ResolvedGivenForm<S> {
  const { id, principle, law } = given;
  function read<T extends { id: string }>(records: T[], key: string, stage: string) {
    const record = records.find(row => row.id === key);
    if (!record) throw new Error('Unresolved FormDB GivenForm ' + id + ' at ' + stage + '/' + key);
    return record;
  }
  const form = read(db.forms, principle.form, 'FormShape');
  const context = read(db.contexts, principle.context, 'Context');
  const morph = read(db.morphs, principle.morph, 'Morph');
  const entity = read(db.entities, law.entity, 'Entity');
  const property = read(db.properties, law.property, 'Property');
  const aspect = read(db.aspects, law.aspect, 'Aspect');
  const mediates = property.facets.mediates;
  const ground = aspect.facets.essentialRelation?.groundedIn;
  function check(valid: boolean, field: string) {
    if (!valid) throw new Error('FormDB GivenForm ' + id + ' disagrees with ' + field);
  }
  check(entity.formId === form.id, 'Entity.formId');
  check(!context.entities.length || context.entities.some(e => e.id === entity.id), 'Context.entities');
  check(!mediates?.fromEntities.length || mediates.fromEntities.includes(entity.id), 'Property.fromEntities');
  check(!mediates?.toAspects.length || mediates.toAspects.includes(aspect.id), 'Property.toAspects');
  check(ground === undefined || ground === morph.id, 'Aspect.groundedIn');
  const sdsl = given.sdsl ? read(db.sdsl, given.sdsl, 'SDSL') : undefined;
  return { given, form, context, morph, entity, property, aspect, sdsl };
}

export type FormDBProgramBinding = { attributes: Record<string, string>; features: string[] };

// Only a declared operator chain can enter a Kernel Program. Neither the
// name of a Morph nor a prose description of its mechanism is executable.
export function formDBProgram(
  { given, form, context, morph, entity, property, aspect }: FormDBPillars & { given: ResolvedGivenForm['given'] },
  binding?: FormDBProgramBinding,
): GdsFormProgram {
  const sdsl = given.sdsl;
  if (!!sdsl !== !!binding) throw new Error('Missing or unexpected FormDB Program binding');
  const patterns = GdslMorphSchema.shape.patterns.parse(morph.config.patterns);
  const conditions = context.facets?.conditions ?? [];
  const records = { form, context, morph, entity, property, aspect };
  const features = binding?.features ?? form.fields.map(f => f.id);
  if (new Set(features).size !== features.length) throw new Error('Ambiguous FormDB Program Feature');
  const specifications = Object.fromEntries(
    (Object.keys(formPillars) as (keyof FormDBPillars)[]).map(stage => [formPillars[stage].key, records[stage].id]),
  );
  // The gateway trims strings and discards blank entries. Reject changes to
  // identifiers here so the return can be traced to the original declaration.
  const identifiers = [given.id, entity.type, ...Object.values(specifications),
    ...form.fields.map(f => f.id), ...patterns, ...features, ...(sdsl ? [sdsl] : [])];
  if (identifiers.some(s => !s || s !== s.trim())) throw new Error('Invalid FormDB Program identifier');
  return GdsFormProgramSchema.parse({
    gdsl: { name: 'form.program', ...(sdsl && { attributes: { 'form.logic': sdsl } }) },
    ...(sdsl && binding && { sdsl: [{ name: sdsl, attributes: binding.attributes }] }),
    shape: {
      required_fields: form.fields.filter(f => f.required).map(f => f.id),
      optional_fields: form.fields.filter(f => !f.required).map(f => f.id),
      // A field's editor type is not its storage type.
      validation_rules: Object.fromEntries(form.fields.filter(f => f.validation)
        .map(f => [f.id, JSON.stringify(f.validation)])),
    },
    context: { conditions: conditions.map(c => c.constraint) },
    morph: { patterns },
    applicationForms: [{ name: given.id, domain: entity.type, specifications, features }],
    selectedForms: [given.id],
  });
}
