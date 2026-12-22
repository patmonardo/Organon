import type { BusinessForm } from './idea';
import { recordShape } from './record';
import { recordField } from '../schema/form';
import { TableShapeSchema } from '../schema/table';
import { recordComponents } from './record-components';

// Page state comes from execution. Everything else can be inspected before a read.
const TableDesignSchema = TableShapeSchema.omit({ state: true });

// The three projections share a single validated Model, Feature and Plan specification.
export function recordDesign({ record, route, view }: BusinessForm) {
  const fields = recordShape(record).fields.map(recordField);
  const bindings = recordComponents(record);
  const search = bindings.find(b => b.plan === 'search');
  const create = bindings.find(b => b.plan === 'create');
  const table = TableDesignSchema.parse({
    columns: record.features.map(({ id, label }) => ({
      key: id, label, filterable: search?.access.featureIds.includes(id) ?? false,
    })),
    layout: {
      title: record.title, searchable: !!search, hoverable: true,
      ...(create && { addButton: { label: create.label, href: route + '/create' } }),
    },
    actions: bindings.flatMap(({ plan, label }) =>
      plan === 'edit' || plan === 'delete' ? [{ id: plan, type: plan, label }] : []),
  });
  return {
    id: record.id, title: record.title, route,
    model: { origin: 'Being', ...record.models[0], features: record.features },
    view: {
      origin: 'Essence', fields, table,
      primary: view?.primary ?? fields[0].id,
      columns: view?.columns ?? 'single',
    },
    controller: { origin: 'Concept', plans: record.plans, bindings },
  } as const;
}

export type RecordDesign = ReturnType<typeof recordDesign>;
