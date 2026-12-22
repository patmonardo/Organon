import { recordPlanAccess, type RecordPlan } from './record-plan';
import type { RecordSpec } from './record-model';

// Reading an individual row is part of the list Plan. Mutations each
// require their own Plan, both here and when the controller receives a call.
const providers = {
  list: ['Table', 'Pagination', 'RecordDetails'],
  search: ['Search'],
  create: ['RecordForm'],
  edit: ['RecordForm'],
  delete: ['RecordDetails', 'ConfirmDelete'],
} as const satisfies Record<RecordPlan['id'], readonly string[]>;

export function recordComponents(spec: RecordSpec) {
  return spec.plans.map(plan => ({
    plan: plan.id, label: plan.label, components: providers[plan.id],
    access: recordPlanAccess(spec, plan),
  }));
}
