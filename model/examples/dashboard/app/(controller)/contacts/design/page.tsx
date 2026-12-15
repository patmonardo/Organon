import Link from 'next/link';
import { contact } from '@data/schema/contact';

export default function ContactDesign() {
  const { specification, shape } = contact;
  const [model] = specification.models;
  return (
    <section>
      <p className="text-sm font-medium text-blue-700">Model</p>
      <h1 className="mt-1 text-3xl font-semibold">{model.label}</h1>
      <div className="mt-2 flex flex-wrap gap-x-3 text-sm text-slate-500">
        <code>{specification.id}</code>
        <span>{specification.features.length} Features</span>
      </div>
      <div className="mt-8 overflow-x-auto rounded-xl border border-slate-200">
        <table className="responsive-table w-full whitespace-nowrap text-left text-sm">
          <thead className="bg-slate-50 text-slate-600">
            <tr>{['Feature', 'Kind', 'Constraints', 'Form control'].map(column => (
              <th key={column} className="px-5 py-3 font-medium">{column}</th>
            ))}</tr>
          </thead>
          <tbody className="divide-y divide-slate-200">
            {specification.features.map((feature, index) => (
              <tr key={feature.id}>
                <th scope="row" className="px-5 py-5 font-medium">
                  {feature.label}
                  <code className="mt-1 block text-xs font-normal text-slate-500">
                    {feature.modelId}.{feature.id}
                  </code>
                </th>
                <td data-label="Kind" className="px-5 py-5"><code>{feature.kind}</code></td>
                <td data-label="Constraints" className="px-5 py-5">
                  {feature.required ? 'Required' : 'Optional'}{feature.unique && ' · Unique'}
                  <span className="mt-1 block text-xs text-slate-500">Up to {feature.maxLength} characters</span>
                </td>
                <td data-label="Form control" className="px-5 py-5"><code>{shape.fields[index].type}</code></td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <div className="mt-6 flex items-center justify-between gap-4 text-sm">
        <p className="text-slate-600">The JSON view contains the specification, form shape and Agent context.</p>
        <Link href="/contacts/create" className="shrink-0 rounded-md bg-blue-600 px-4 py-2 text-white">New contact</Link>
      </div>
    </section>
  );
}
