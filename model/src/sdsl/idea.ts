import { z } from 'zod';
import { ApplicationSchema } from '../schema/application';
import { FormLayoutSchema } from '../schema/shape';
import { RecordSpecSchema } from './record-model';
import { PluginName } from './plugin-api';

const route = z.string().regex(/^\/[a-zA-Z0-9-]+(?:\/[a-zA-Z0-9-]+)*$/, 'Expected an application path');
const slug = z.string().regex(/^[a-z][a-z0-9]*(?:-[a-z0-9]+)*$/);
// An Application-owned Controller is a named class exported by app/controller/<id>.ts.
const controller = z.string().regex(/^[A-Z][A-Za-z0-9]*Controller$/).optional();
// Local names live under their Plugin. They have no independent installation.
const components = z.array(z.strictObject({ id: PluginName, name: z.string().trim().min(1) })).optional();
const edge = z.tuple([z.string().regex(/^[A-Z]$/), z.string().regex(/^[A-Z]$/)]);

export const BusinessFormSchema = z.strictObject({
  route,
  record: RecordSpecSchema,
  view: z.strictObject({
    primary: z.string().optional(),
    columns: FormLayoutSchema.shape.columns,
  }).optional(),
}).superRefine(({ record, view }, ctx) => {
  if (!record.plans.some(plan => plan.id === 'list')) {
    ctx.addIssue({ code: 'custom', path: ['record', 'plans'], message: 'A record Form requires a list Plan' });
  }
  if (view?.primary !== undefined && !record.features.some(field => field.id === view.primary)) {
    ctx.addIssue({ code: 'custom', path: ['view', 'primary'], message: 'Unknown primary Feature' });
  }
});

const initial = z.array(z.record(z.string(), z.string()).and(z.object({ id: z.string() }))).default([]);
const RecordComponentSchema = BusinessFormSchema.safeExtend({
  kind: z.literal('record'),
  controller,
  components,
  id: PluginName,
  store: z.union([
    z.strictObject({ directory: slug, initial }),
    z.strictObject({ provider: z.literal('prisma'), initial }),
  ]),
});

const RelationSchema = z.strictObject({
  kind: z.literal('relation'),
  id: slug,
  name: z.string().trim().min(1),
  route,
  title: z.string().trim().min(1),
  description: z.string().optional(),
  edges: z.array(edge).min(1),
  candidate: edge,
  sections: z.array(z.enum(['Experiment', 'Figures', 'Rule', 'Witnesses'])).min(1),
}).superRefine(({ sections, edges, candidate }, ctx) => {
  if (new Set(sections).size !== sections.length) {
    ctx.addIssue({ code: 'custom', path: ['sections'], message: 'Duplicate section' });
  }
  if (new Set([...edges, candidate].map(pair => pair.join(''))).size !== edges.length + 1) {
    ctx.addIssue({ code: 'custom', path: ['edges'], message: 'Edges and candidate must be distinct' });
  }
});

// A named Controller belongs to the Application. The installer only writes its Next page and View.
const SpecializedSchema = z.strictObject({
  kind: z.literal('specialized'),
  controller,
  components,
  section: z.string().trim().min(1).optional(),
  id: PluginName,
  name: z.string().trim().min(1),
  route,
  title: z.string().trim().min(1).optional(),
});

export type PluginRequest = {
  host: string | null;
  query: Record<string, string | string[] | undefined>;
};

export type SpecializedPlugin = z.output<typeof SpecializedSchema>;

// A resident Application can share the same identity without declaring routes.
export const ApplicationIdentitySchema = z.strictObject({
  id: slug,
  name: ApplicationSchema.shape.name.trim().min(1),
});
export type ApplicationIdentity = z.infer<typeof ApplicationIdentitySchema>;

// One Application owns the route namespace and the generated module names.
export const IdeaSchema = ApplicationIdentitySchema.extend({
  components: z.array(z.discriminatedUnion('kind', [RecordComponentSchema, RelationSchema, SpecializedSchema])),
}).superRefine(({ components }, ctx) => {
  const ids = new Set<string>();
  const records = new Set<string>();
  const routes: string[] = [];
  components.forEach(({ id, route, ...component }, i) => {
    if (component.kind !== 'relation' && component.components?.length) {
      if (!component.controller) ctx.addIssue({
        code: 'custom', path: ['components', i, 'controller'], message: 'Local Components require a Plugin Controller',
      });
      const seen = new Set(['constructor', 'display', 'prototype', 'name', 'length', 'then']);
      if (component.kind === 'record') for (const key of ['context', 'create', 'list', 'details', 'save', 'remove', 'cancel']) seen.add(key);
      component.components.forEach(({ id }, j) => {
        if (seen.has(id)) ctx.addIssue({
          code: 'custom', path: ['components', i, 'components', j, 'id'], message: 'Duplicate or reserved local Component name',
        });
        seen.add(id);
      });
    }
    if (ids.has(id)) ctx.addIssue({
      code: 'custom', path: ['components', i, 'id'], message: 'Duplicate Component id',
    });
    if (routes.some(r => r === route || r.startsWith(route + '/') || route.startsWith(r + '/'))) {
      ctx.addIssue({ code: 'custom', path: ['components', i, 'route'], message: 'Overlapping Component route' });
    }
    if (component.kind === 'record') {
      if (records.has(component.record.id)) ctx.addIssue({
        code: 'custom', path: ['components', i, 'record', 'id'], message: 'Duplicate Form id',
      });
      records.add(component.record.id);
    }
    ids.add(id);
    routes.push(route);
  });
});

export type Idea = z.input<typeof IdeaSchema>;
export type BusinessFormInput = z.input<typeof BusinessFormSchema>;
export type BusinessForm = z.output<typeof BusinessFormSchema>;
export type RecordComponent = z.output<typeof RecordComponentSchema>;
export type RelationComponent = z.output<typeof RelationSchema>;
