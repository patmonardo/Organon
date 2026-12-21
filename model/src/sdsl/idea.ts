import { z } from 'zod';
import { ApplicationSchema } from '../schema/application';
import { FormLayoutSchema } from '../schema/shape';
import { RecordSpecSchema } from './record-model';

// An Idea is a declaration. Stores, React components and handlers bind later.
export const BusinessFormSchema = z.strictObject({
  route: z.string().regex(/^\/[a-zA-Z0-9_-]+(?:\/[a-zA-Z0-9_-]+)*$/, 'Expected an application path'),
  record: RecordSpecSchema,
  view: z.strictObject({
    primary: z.string().optional(),
    columns: FormLayoutSchema.shape.columns,
  }).optional(),
}).superRefine(({ record, view }, ctx) => {
  if (record.features.some(field => field.id === 'id')) {
    ctx.addIssue({ code: 'custom', path: ['record', 'features'], message: 'id is reserved for record identity' });
  }
  if (!record.plans.some(plan => plan.id === 'list')) {
    ctx.addIssue({ code: 'custom', path: ['record', 'plans'], message: 'A record Form requires a list Plan' });
  }
  if (view?.primary !== undefined && !record.features.some(field => field.id === view.primary)) {
    ctx.addIssue({ code: 'custom', path: ['view', 'primary'], message: 'Unknown primary Feature' });
  }
});

export const IdeaSchema = z.strictObject({
  id: ApplicationSchema.shape.id.trim().min(1),
  name: ApplicationSchema.shape.name.trim().min(1),
  forms: z.array(BusinessFormSchema).min(1),
}).superRefine(({ forms }, ctx) => {
  const ids = new Set<string>();
  const routes = new Set<string>();
  forms.forEach(({ record, route }, i) => {
    if (ids.has(record.id)) ctx.addIssue({
      code: 'custom', path: ['forms', i, 'record', 'id'], message: 'Duplicate Form id',
    });
    if (routes.has(route)) ctx.addIssue({
      code: 'custom', path: ['forms', i, 'route'], message: 'Duplicate Form route',
    });
    ids.add(record.id);
    routes.add(route);
  });
});

export type Idea = z.input<typeof IdeaSchema>;
export type BusinessForm = z.output<typeof BusinessFormSchema>;
