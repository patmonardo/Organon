import { formPillars } from '@organon/logic/dist/schema/form-trace.js';
import type { ResolvedGivenForm } from '@organon/logic/dist/schema/formdb.js';
import type { GdsFormProgram } from '@organon/logic/dist/schema/program.js';
import { FormDB } from '@organon/logic/dist/repository/formdb.js';
import type { FormDBGraphProjection } from '@organon/logic/dist/repository/formdb-graph.js';
import { FormDBSchema } from '@organon/logic/dist/schema/formdb.js';
import { FormDBSpecificationSchema, specificationToDesignSurface,
  type FormDBSpecification, type SdslSpecification } from './specification';

// The same snapshot holds the six GDSL Pillars and the declarations they select.
export const ModelFormDBSchema = FormDBSchema.extend({
  sdsl: FormDBSpecificationSchema.array().default([]),
});

const project: FormDBGraphProjection<SdslSpecification> = (spec, { add, link }) => {
  const { entity, properties, aspects } = specificationToDesignSurface(spec);
  const root = add('Entity', entity.id, entity.name, undefined, entity.type);
  const models = new Map<string, string>();
  for (const property of properties) {
    const node = add('Property', property.id, property.name, undefined, property.type);
    if ('model' in property.facets) {
      models.set(property.facets.model.id, node.id);
      link(root.id, 'HAS_MODEL', node.id);
    } else {
      const { feature } = property.facets;
      node.required = feature.required;
      node.maxLength = feature.maxLength;
      link(feature.modelId ? models.get(feature.modelId)! : root.id, 'HAS_FEATURE', node.id);
    }
  }
  for (const aspect of aspects) {
    link(root.id, 'HAS_ASPECT', add('Aspect', aspect.id, aspect.name, undefined, aspect.type).id);
  }
  return root.id;
};

export class ModelFormDB extends FormDB<SdslSpecification> {
  constructor(input: unknown = {}) {
    super(input, {
      schema: ModelFormDBSchema,
      graph: project,
      program: spec => ({
        attributes: spec.classification,
        features: spec.features.map(f => f.modelId ? f.modelId + '.' + f.id : f.id),
      }),
    });
  }

  getSpecificationById(id: string) { return this.get('sdsl', id); }
  saveSpecification(spec: FormDBSpecification) { return this.save('sdsl', spec); }
  deleteSpecification(id: string) { return this.remove('sdsl', id); }
}

export type FormPillar = keyof typeof formPillars;

// Resolve the relative record and its corresponding position in the submitted
// Application Form together. Programs may contain more than one Application.
export function inspectFormPillar<S extends { id: string }>(
  source: ResolvedGivenForm<S>, program: GdsFormProgram, stage: FormPillar,
) {
  const { given } = source;
  const application = program.applicationForms?.find(app => app.name === given.id);
  const { key } = formPillars[stage];
  const record = source[stage];
  const binding = application?.specifications?.[key];
  if (binding !== record.id) throw new Error('Missing Program reference for ' + stage);
  const pair = given.correspondences.find(p => p.principleStage === stage || p.lawStage === stage);
  if (!pair) throw new Error('Missing correspondence for ' + stage);
  const counterpart = stage === pair.principleStage ? pair.lawStage : pair.principleStage;
  const position = stage === 'form' ? 'shape' : stage;
  const value = position === 'shape' || position === 'context' || position === 'morph' ? program[position] : undefined;
  const projection = {
    ...(value && { [position]: value }),
    applicationForms: [{
      name: given.id, ...(stage === 'entity' && { domain: application?.domain }),
      specifications: { [key]: binding },
    }],
  };
  return { record, key, binding, counterpart, reason: pair.principle, projection };
}
