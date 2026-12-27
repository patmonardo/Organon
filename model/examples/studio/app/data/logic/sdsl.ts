import { z } from 'zod';
import { ModelFormDB } from '@sdk/sdsl/formdb';
import { FormDBSpecificationSchema } from '@sdk/sdsl/specification';
import { modelDataFor, RecordRepositorySchema } from '@sdk/sdsl/record-model';
import { prismaSchema } from '@sdk/generator/prisma';
import { supplierRepository as db, supplierForm, supplierSpecies } from '../../../supplier-form';

const { given } = supplierForm;
export const species = supplierSpecies;
export const storageKey = 'logic.sdsl.' + given.id;
export const graphHref = '/baseframe?study=formdb&view=sdsl&source=local';

// Zod may strip unknown keys. Never silently drop an author's JSON edits.
function checkKeys(input: unknown, parsed: unknown, path = '') {
  if (!input || typeof input !== 'object' || !parsed || typeof parsed !== 'object') return;
  for (const [key, value] of Object.entries(input)) {
    if (!Object.prototype.hasOwnProperty.call(parsed, key)) throw new Error('Unknown SDSL field · ' + path + key);
    checkKeys(value, (parsed as Draft)[key], path + key + '.');
  }
}

// Only the SDSL declaration is editable. Reconstruct the supplied GivenForm
// from trusted Logic records on both sides of the Studio server action.
export function openSdsl(input: unknown) {
  const spec = FormDBSpecificationSchema.parse(input);
  checkKeys(input, spec);
  const snapshot = db.toJSON();
  const repository = new ModelFormDB({
    ...snapshot,
    sdsl: snapshot.sdsl.map(s => s.id === species.id ? spec : s),
    givenForms: snapshot.givenForms.map(g => g.id === given.id ? { ...g, sdsl: spec.id } : g),
  });
  const program = repository.program(given.id);
  // A valid SDSL declaration can still be outside the installed Record
  // editor or provider. Keep that diagnostic separate from FormDB validity.
  let schema: string | undefined;
  let modelError: string | undefined;
  try {
    const data = modelDataFor(spec);
    if (data && spec.classification.genus === 'record') RecordRepositorySchema.parse(data.declaration);
    if (data) schema = prismaSchema(data.repository);
  } catch (error) { modelError = diagnostic(error); }
  return { spec, program, repository, schema, modelError };
}
export type SdslStudy = ReturnType<typeof openSdsl>;
export const original = openSdsl(species);
export const dataModel = original.schema;
export const formDBProgram = original.program;

export function diagnostic(error: unknown) {
  if (error instanceof z.ZodError) return error.issues.map(issue =>
    [issue.path.join('.'), issue.message].filter(Boolean).join(' · ')).join('\n');
  return error instanceof Error ? error.message : 'Cannot read the SDSL declaration.';
}

export function readSdsl(input: unknown) {
  try { return { value: openSdsl(input) }; }
  catch (error) { return { error: diagnostic(error) }; }
}

// The editor reads controls from Model's SDSL schema. Zod remains responsible
// for defaults, cross-references and refinements that JSON Schema cannot express.
export const specificationFields = z.toJSONSchema(FormDBSpecificationSchema, { io: 'input', unrepresentable: 'any' });
export type Field = z.core.JSONSchema.JSONSchema;
export type Draft = Record<string, unknown>;
export function fields(schema: Field) {
  return Object.entries(schema.properties ?? {}).flatMap(([key, field]) =>
    typeof field === 'object' ? [{ key, field, required: !!schema.required?.includes(key) }] : []);
}

export function blank(field: Field): unknown {
  if (field.default !== undefined) return structuredClone(field.default);
  if (field.type === 'object') return Object.fromEntries(fields(field)
    .filter(item => item.required).map(item => [item.key, blank(item.field)]));
  if (field.type === 'array') return [];
  if (field.type === 'boolean') return false;
  if (field.type === 'integer') return 1;
  return field.const ?? field.enum?.[0] ?? '';
}
