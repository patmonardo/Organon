import type { BusinessForm } from '../../sdsl/idea';
import { recordShape } from '../../sdsl/record';
import { recordField } from '../../schema/form';
import { recordComponents } from '../catalog/record';

// The three projections share a single validated Model, Feature and Plan specification.
export function recordDesign({ record, route, view }: BusinessForm) {
  const fields = recordShape(record).fields.map(recordField);
  return {
    id: record.id, title: record.title, route,
    model: { origin: 'Being', ...record.models[0], features: record.features },
    view: {
      origin: 'Essence', fields,
      primary: view?.primary ?? fields[0].id,
      columns: view?.columns ?? 'single',
    },
    controller: { origin: 'Concept', plans: record.plans, bindings: recordComponents(record) },
  } as const;
}

export type RecordDesign = ReturnType<typeof recordDesign>;
