import type { RecordPlan } from '../../sdsl/record-plan';
import type { RecordSpec } from '../../sdsl/record-model';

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
  return spec.plans.map(({ id, label }) => ({ plan: id, label, components: providers[id] }));
}
