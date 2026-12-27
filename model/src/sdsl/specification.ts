import { z } from 'zod';

import type { EntityShapeRepo, PropertyShapeRepo, AspectShapeRepo } from '@organon/logic';

export const SdslClassificationSchema = z.object({
  genus: z.string().min(1),
  species: z.string().min(1),
});
export type SdslClassification = z.infer<typeof SdslClassificationSchema>;

// Model Data is an explicit requirement of a Species. A computational
// Feature can have a semantic kind without declaring a stored column.
export const SdslIdentitySchema = z.enum(['uuid', 'assigned', 'increment']);
export const SdslDatatypeSchema = z.enum(['string', 'integer', 'float', 'boolean', 'datetime', 'json']);
export const SdslReferenceSchema = z.strictObject({
  modelId: z.string().min(1), field: z.string().min(1), inverse: z.string().min(1),
});

export const SdslModelSpecSchema = z.object({
  id: z.string().min(1),
  label: z.string().min(1),
  kind: z.string().optional(),
  identity: SdslIdentitySchema.optional(),
});
export type SdslModelSpec = z.infer<typeof SdslModelSpecSchema>;

export const SdslFeatureSpecSchema = z.object({
  id: z.string().min(1),
  label: z.string().min(1),
  modelId: z.string().min(1).optional(),
  kind: z.string().optional(),
  required: z.boolean().optional(),
  unique: z.boolean().optional(),
  maxLength: z.int().positive().optional(),
  datatype: SdslDatatypeSchema.optional(),
  references: SdslReferenceSchema.optional(),
});
export type SdslFeatureSpec = z.infer<typeof SdslFeatureSpecSchema>;

export const SdslUdtSpecSchema = z.object({
  id: z.string().min(1),
  label: z.string().min(1),
  baseType: z.enum(['string', 'number', 'boolean', 'datetime', 'json']),
  modelId: z.string().min(1).optional(),
  featureId: z.string().min(1).optional(),
  constraints: z.array(z.string().min(1)).default([]),
});
export type SdslUdtSpec = z.infer<typeof SdslUdtSpecSchema>;

export const SdslUdfSpecSchema = z.object({
  id: z.string().min(1),
  label: z.string().min(1),
  inputUdtId: z.string().min(1),
  outputType: z.string().min(1),
  implementationRef: z.string().min(1),
  semantics: z
    .enum(['validate', 'normalize', 'enrich', 'project'])
    .default('validate'),
});
export type SdslUdfSpec = z.infer<typeof SdslUdfSpecSchema>;

export const SdslOntologyEntitySchema = z.object({
  id: z.string().min(1),
  iri: z.string().min(1),
  label: z.string().min(1).optional(),
  kind: z.enum(['class', 'property', 'aspect']).default('class'),
});
export type SdslOntologyEntity = z.infer<typeof SdslOntologyEntitySchema>;

export const SdslOntologyQuerySchema = z.object({
  id: z.string().min(1),
  language: z.enum(['sparql', 'cypher']).default('sparql'),
  text: z.string().min(1),
});
export type SdslOntologyQuery = z.infer<typeof SdslOntologyQuerySchema>;

export const SdslOntologyConstraintSchema = z.object({
  id: z.string().min(1),
  language: z.enum(['shacl', 'owl']).default('shacl'),
  text: z.string().min(1),
});
export type SdslOntologyConstraint = z.infer<
  typeof SdslOntologyConstraintSchema
>;

export const SdslOntologySpecSchema = z.object({
  id: z.string().min(1),
  iri: z.string().min(1),
  profile: z.enum(['owl', 'shacl', 'sparql']).default('owl'),
  entities: z.array(SdslOntologyEntitySchema).default([]),
  queries: z.array(SdslOntologyQuerySchema).default([]),
  constraints: z.array(SdslOntologyConstraintSchema).default([]),
  meta: z.record(z.string(), z.unknown()).optional(),
});
export type SdslOntologySpec = z.infer<typeof SdslOntologySpecSchema>;

export const SdslEngineIntentSchema = z.object({
  logicalForm: z.string().default('relative-form'),
  mvc: z.string().default('react-next'),
});
export type SdslEngineIntent = z.infer<typeof SdslEngineIntentSchema>;

export const SdslSpecificationSchema = z.object({
  id: z.string().min(1),
  title: z.string().min(1),
  description: z.string().optional(),
  classification: SdslClassificationSchema,
  gdslSource: z.string().optional(),
  ontologies: z.array(SdslOntologySpecSchema).default([]),
  engine: SdslEngineIntentSchema.default({
    logicalForm: 'relative-form',
    mvc: 'react-next',
  }),
  models: z.array(SdslModelSpecSchema).default([]),
  features: z.array(SdslFeatureSpecSchema).default([]),
  udts: z.array(SdslUdtSpecSchema).default([]),
  udfs: z.array(SdslUdfSpecSchema).default([]),
  tags: z.array(z.string()).default([]),
  requiresModelData: z.boolean().optional(),
  // Species own the operation-specific fields of their Plans.
  plans: z.array(z.looseObject({
    id: z.string().min(1), modelId: z.string().min(1), label: z.string().min(1),
  })).optional(),
  meta: z.record(z.string(), z.unknown()).optional(),
});
export type SdslSpecification = z.infer<typeof SdslSpecificationSchema>;

// An SDSL may describe Models without requiring empirical data. Only an
// explicit request enters the Model SDK's Repository and generator contracts.
export const FormDBSpecificationSchema = SdslSpecificationSchema.superRefine((spec, ctx) => {
  const models = new Set(spec.models.map(m => m.id));
  if (models.size !== spec.models.length) ctx.addIssue({ code: 'custom', path: ['models'], message: 'Duplicate SDSL Model' });
  if (spec.requiresModelData && (!models.size || !spec.features.length)) {
    ctx.addIssue({ code: 'custom', path: ['requiresModelData'], message: 'Model Data requires Models and Features' });
  }
  const keys = new Set<string>();
  for (const [i, feature] of spec.features.entries()) {
    const path = ['features', i];
    const key = JSON.stringify([feature.modelId, feature.id]);
    if (keys.has(key)) ctx.addIssue({ code: 'custom', path, message: 'Duplicate SDSL Feature' });
    keys.add(key);
    if ((feature.modelId && !models.has(feature.modelId)) || (spec.requiresModelData && !feature.modelId)) {
      ctx.addIssue({ code: 'custom', path, message: 'Unknown SDSL Feature Model' });
    }
    if (spec.requiresModelData && feature.required === undefined) {
      ctx.addIssue({ code: 'custom', path, message: 'Model Data must declare whether the Feature is required' });
    }
    if (feature.references && !models.has(feature.references.modelId)) {
      ctx.addIssue({ code: 'custom', path, message: 'Unknown referenced Model' });
    }
  }
  spec.plans?.forEach((plan, i) => {
    if (!models.has(plan.modelId)) ctx.addIssue({ code: 'custom', path: ['plans', i], message: 'Unknown SDSL Plan Model' });
  });
});
export type FormDBSpecification = z.input<typeof FormDBSpecificationSchema>;

export type SdslDesignSurfacePayload = {
  entity: Partial<EntityShapeRepo>;
  properties: Array<Partial<PropertyShapeRepo>>;
  aspects: Array<Partial<AspectShapeRepo>>;
};

export function specificationToDesignSurface(specInput: SdslSpecification) {
  const spec = SdslSpecificationSchema.parse(specInput);
  const now = Date.now();
  const specTag = `sdsl.spec:${spec.id}`;
  const scope = encodeURIComponent(spec.id);

  const entity = {
    id: `sdsl:spec:${scope}`,
    type: 'sdsl.Specification',
    formId: 'form:sdsl-specification',
    name: spec.title,
    description: spec.description,
    tags: [specTag, 'sdsl', 'design-surface', ...spec.tags],
    facets: {
      specification: spec,
      classification: spec.classification,
      engine: spec.engine,
      ontologies: spec.ontologies,
      counts: {
        models: spec.models.length,
        features: spec.features.length,
        udts: spec.udts.length,
        udfs: spec.udfs.length,
        ontologies: spec.ontologies.length,
      },
    },
    signature: {
      protocol: 'gdsl/ts-json',
      persistence: 'neo4j-entity-property-aspect',
    },
    createdAt: now,
    updatedAt: now,
  };

  const properties = [
    ...spec.models.map((model) => ({
      id: `sdsl:model:${scope}:${encodeURIComponent(model.id)}`,
      type: 'sdsl.ModelSpec',
      name: model.label,
      tags: [specTag, 'sdsl', 'model-spec'],
      facets: {
        specificationId: spec.id,
        model,
      },
      signature: {
        kind: model.kind ?? 'model',
      },
      createdAt: now,
      updatedAt: now,
    })),
    ...spec.features.map((feature) => ({
      id: `sdsl:feature:${scope}:${feature.modelId ? encodeURIComponent(feature.modelId) + ':' : ''}${encodeURIComponent(feature.id)}`,
      type: 'sdsl.FeatureSpec',
      name: feature.label,
      tags: [specTag, 'sdsl', 'feature-spec'],
      facets: {
        specificationId: spec.id,
        feature,
      },
      signature: {
        kind: feature.kind ?? 'feature',
        modelId: feature.modelId,
      },
      createdAt: now,
      updatedAt: now,
    })),
  ];

  const aspects = [
    {
      id: `sdsl:aspect:${scope}:engine-intent`,
      type: 'sdsl.EngineIntentAspect',
      name: `${spec.title} Engine Intent`,
      tags: [specTag, 'sdsl', 'engine-aspect'],
      facets: {
        specificationId: spec.id,
        logicalForm: spec.engine.logicalForm,
        mvc: spec.engine.mvc,
      },
      signature: {
        adapterFlow: 'gdsl -> ts-json -> mvc',
      },
      createdAt: now,
      updatedAt: now,
    },
    {
      id: `sdsl:aspect:${scope}:classification`,
      type: 'sdsl.ClassificationAspect',
      name: `${spec.title} Classification`,
      tags: [specTag, 'sdsl', 'classification-aspect'],
      facets: {
        specificationId: spec.id,
        classification: spec.classification,
      },
      signature: {
        genus: spec.classification.genus,
        species: spec.classification.species,
      },
      createdAt: now,
      updatedAt: now,
    },
    {
      id: `sdsl:aspect:${scope}:ontology`,
      type: 'sdsl.OntologyAspect',
      name: `${spec.title} Ontology`,
      tags: [specTag, 'sdsl', 'ontology-aspect'],
      facets: {
        specificationId: spec.id,
        ontologies: spec.ontologies,
      },
      signature: {
        profileKinds: spec.ontologies.map((ontology) => ontology.profile),
      },
      createdAt: now,
      updatedAt: now,
    },
  ];

  return {
    entity,
    properties,
    aspects,
  } satisfies SdslDesignSurfacePayload;
}
