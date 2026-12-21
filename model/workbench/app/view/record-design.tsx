import { ChevronDownIcon } from '@heroicons/react/24/outline';
import { recordPlanAccess, type RecordPlan, type RecordSpec, type recordShape } from '@organon/model/sdsl/record';

export function planSummary(plan: RecordPlan, spec: RecordSpec) {
  const labels = new Map(spec.features.map(f => [f.id, f.label]));
  switch (plan.id) {
    case 'list':
      return `Sort by ${labels.get(plan.orderBy.featureId)} ${plan.orderBy.direction === 'asc' ? 'ascending' : 'descending'} · ${plan.pageSize} per page`;
    case 'search':
      return `Match any of ${plan.featureIds.map(id => labels.get(id)).join(', ')}`;
    case 'create':
      return 'Validate the form and save a new record';
    case 'edit':
      return 'Validate the form and update the selected record';
    case 'delete':
      return 'Remove the selected record after confirmation';
  }
}

export function RecordDesign({ specification, shape }: {
  specification: RecordSpec;
  shape: ReturnType<typeof recordShape>;
}) {
  const [model] = specification.models;
  return (
    <section>
      <p className="text-sm font-medium text-blue-700">Model</p>
      <h1 className="mt-1 text-3xl font-semibold">{model.label}</h1>
      <div className="mt-2 flex flex-wrap gap-x-3 text-sm text-slate-500">
        <code>{specification.id}</code>
        <span>{specification.features.length} Features</span>
        <span>{specification.plans.length} Plans</span>
      </div>
      <h2 className="mt-7 text-lg font-semibold">Features</h2>
      <div className="mt-3 overflow-x-auto rounded-xl border border-slate-200">
        <table className="responsive-table w-full text-left text-sm">
          <thead className="bg-slate-50 text-slate-600">
            <tr>{['Feature', 'Kind', 'Constraints', 'Form control'].map(column => (
              <th key={column} className="px-5 py-3 font-medium">{column}</th>
            ))}</tr>
          </thead>
          <tbody className="divide-y divide-slate-200">
            {specification.features.map((feature, index) => (
              <tr key={feature.id}>
                <th scope="row" className="px-5 py-3 font-medium">
                  {feature.label}
                  <code className="mt-1 block text-xs font-normal text-slate-500">
                    {feature.modelId}.{feature.id}
                  </code>
                </th>
                <td data-label="Kind" className="px-5 py-3"><code>{feature.kind}</code></td>
                <td data-label="Constraints" className="px-5 py-3">
                  <span>
                    {feature.required ? 'Required' : 'Optional'}{feature.unique && ' · Unique'}
                    <span className="mt-1 block text-xs text-slate-500">Up to {feature.maxLength} characters</span>
                  </span>
                </td>
                <td data-label="Form control" className="px-5 py-3"><code>{shape.fields[index].type}</code></td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {specification.plans.length > 0 && (
        <>
          <h2 className="mt-7 text-lg font-semibold">Plans</h2>
          <p className="mt-1 text-sm text-slate-600">Expand a controller operation to inspect its declaration.</p>
          <div className="mt-3 divide-y divide-slate-200 rounded-xl border border-slate-200 text-sm">
            {specification.plans.map(plan => {
              const { effect, featureIds } = recordPlanAccess(specification, plan);
              const read = effect === 'reads';
              return (
                <details key={plan.id} className="group">
                  <summary className="flex cursor-pointer list-none items-center gap-3 rounded-xl px-4 py-3 hover:bg-slate-50">
                    <span className="grid flex-1 items-center gap-1 sm:grid-cols-[7rem_1fr] sm:gap-3">
                      <span>
                        <span className="block font-medium">{plan.label}</span>
                        <code className="text-xs text-slate-500">{plan.modelId}.{plan.id}</code>
                      </span>
                      <span className="text-slate-600">{planSummary(plan, specification)}</span>
                    </span>
                    <span className={`rounded-full px-2.5 py-1 text-xs font-medium ${read ? 'bg-blue-50 text-blue-700' : 'bg-amber-50 text-amber-800'}`}>
                      {read ? 'Read' : 'Write'}
                    </span>
                    <ChevronDownIcon className="size-4 shrink-0 text-slate-500 group-open:rotate-180" />
                  </summary>
                  <div className="px-4 pb-4">
                    <p className="mb-2 text-xs text-slate-600">
                      {featureIds.length
                        ? `${read ? 'Reads' : 'Writes'} ${featureIds.map(id => model.id + '.' + id).join(', ')}`
                        : 'Uses the record ID only'}
                    </p>
                    <pre className="overflow-auto rounded-lg bg-slate-900 p-4 text-xs leading-relaxed text-slate-100">{JSON.stringify(plan, null, 2)}</pre>
                  </div>
                </details>
              );
            })}
          </div>
        </>
      )}
    </section>
  );
}
