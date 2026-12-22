import { z } from 'zod';
import type { RecordSpec } from './record-model';

// One plan per controller operation in the single-model record SDSL.
// Only data crosses the bus. Applications bind the operations to local handlers.
const plan = { modelId: z.string().min(1), label: z.string().trim().min(1) };
export const RecordPlanSchema = z.discriminatedUnion('id', [
  z.strictObject({
    ...plan, id: z.literal('list'),
    orderBy: z.strictObject({ featureId: z.string(), direction: z.enum(['asc', 'desc']) }),
    pageSize: z.int().positive(),
  }),
  z.strictObject({
    ...plan, id: z.literal('search'),
    featureIds: z.array(z.string()).min(1),
  }),
  z.strictObject({ ...plan, id: z.literal('create') }),
  z.strictObject({ ...plan, id: z.literal('edit') }),
  z.strictObject({ ...plan, id: z.literal('delete') }),
]);
export type RecordPlan = z.infer<typeof RecordPlanSchema>;

export function requireRecordPlan<K extends RecordPlan['id']>(spec: RecordSpec, id: K) {
  const match = spec.plans.find((p): p is Extract<RecordPlan, { id: K }> => p.id === id);
  if (!match) throw new Error(`No ${id} plan declared for ${spec.id}`);
  return match;
}

// Creates and edits submit the complete record. Deletion uses only a bound identity.
export function recordPlanAccess(spec: RecordSpec, plan: RecordPlan) {
  const effect = plan.id === 'list' || plan.id === 'search' ? 'reads' : 'writes';
  const featureIds = plan.id === 'delete' ? []
    : plan.id === 'search' ? plan.featureIds
    : spec.features.map(feature => feature.id);
  return { effect, featureIds } as const;
}

// Resolve the request without opening a database or accepting column names from the client.
export function resolveRecordList(spec: RecordSpec, query = '', page = '1') {
  const { pageSize, orderBy } = requireRecordPlan(spec, 'list');
  const number = Number(page);
  const offset = (number - 1) * pageSize;
  const term = typeof query === 'string' ? query.trim() : '';
  return {
    pageSize, orderBy,
    offset: Number.isSafeInteger(number) && number > 0 && Number.isSafeInteger(offset) ? offset : 0,
    search: term ? { term, featureIds: recordPlanAccess(spec, requireRecordPlan(spec, 'search')).featureIds } : undefined,
  };
}
export type RecordListRequest = ReturnType<typeof resolveRecordList>;
