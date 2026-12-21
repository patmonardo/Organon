import Link from 'next/link';
import { CodeBracketIcon, UserIcon } from '@heroicons/react/24/outline';
import type { ContactTrace } from '@controller/contact-trace';
import { contact } from '@data/schema/contact';
import { ShapeToJSXAdapter } from '@graphics/adapter/jsx';
import { contactFields } from './contact-fields';
import { IrInspector } from './ir-inspector';
import { planSummary } from './record-design';

const href = (id: string) => ({ pathname: '/contacts/trace', query: { fact: id } });

export function ContactTraceView({ trace }: { trace: ContactTrace }) {
  const { context, event, query, fact, dependencies } = trace;
  const { specification } = contact;
  const feature = specification.features.find(f => fact.id === `sdsl.FeatureSpec:${f.modelId}.${f.id}`);
  const plan = specification.plans.find(p => fact.id === `sdsl.PlanSpec:${p.modelId}.${p.id}`);
  const field = contactFields.find(f => f.id === feature?.id);
  const read = dependencies.filter(edge => edge.type === 'reads');
  const write = dependencies.filter(edge => edge.type === 'writes');
  const groups = [
    { label: feature ? 'Read by' : 'Reads', edges: read },
    { label: feature ? 'Written by' : 'Writes', edges: write },
  ];

  return (
    <section className="space-y-5 [overflow-wrap:anywhere]">
      <header className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h1 className="text-2xl font-semibold">Agent trace</h1>
          <p className="mt-1 text-sm text-slate-600">Compare the Contact form with the Agent’s view of the same declaration.</p>
        </div>
        <a href={'/contacts/trace/context?fact=' + encodeURIComponent(fact.id)}
          className="flex items-center gap-1 text-sm font-medium text-blue-700 hover:underline">
          <CodeBracketIcon className="size-4" />Trace JSON
        </a>
      </header>

      <nav aria-label="Contact facts" className="space-y-2 rounded-xl border border-slate-200 p-4 text-sm">
        {(['Feature', 'Plan'] as const).map(kind => (
          <div key={kind} className="grid grid-cols-[5rem_minmax(0,1fr)] items-baseline gap-1.5">
            <span className="w-20 font-medium text-slate-600">{kind}s</span>
            <div className="flex flex-wrap gap-1.5">
              {context.facts.filter(item => item.type === 'sdsl.' + kind + 'Spec').map(item => (
                <Link key={item.id} href={href(item.id)} scroll={false} aria-current={fact.id === item.id ? 'page' : undefined}
                  className={'rounded-md px-3 py-1.5 font-medium ' + (fact.id === item.id
                    ? 'bg-blue-700 text-white' : 'bg-slate-100 text-slate-700 hover:bg-slate-200')}>
                  {item.label}
                </Link>
              ))}
            </div>
          </div>
        ))}
      </nav>

      <div className="overflow-hidden rounded-xl border border-slate-200">
        <div className="flex flex-wrap items-center justify-between gap-2 bg-blue-50 px-5 py-4">
          <code className="font-semibold text-blue-900">{event.meta?.factStore?.ids?.[0]}</code>
          <span className="text-xs text-blue-800">{context.schema.id} · {context.schema.fieldCount} Features · {context.facts.length} facts</span>
        </div>
        <div className="grid divide-y divide-slate-200 lg:grid-cols-2 lg:divide-x lg:divide-y-0">
          <section className="min-w-0 space-y-4 p-5">
            <h2 className="flex items-center gap-2 font-semibold"><UserIcon className="size-5 text-blue-700" />Human view</h2>
            {field && feature && <>
              <fieldset disabled className="min-w-0">
                {ShapeToJSXAdapter.renderField(field, {})}
              </fieldset>
              <dl className="grid grid-cols-[auto_1fr] gap-x-5 gap-y-2 text-sm">
                <dt className="text-slate-500">Control</dt><dd><code>{field.type}</code></dd>
                <dt className="text-slate-500">Input</dt><dd>{field.required ? 'Required' : 'Optional'} · Up to {field.maxLength} characters</dd>
                {feature.unique && <><dt className="text-slate-500">Storage</dt><dd>Unique in PostgreSQL</dd></>}
              </dl>
              <p className="text-xs text-slate-500">Read-only preview of the form control. No contact data was loaded.</p>
            </>}
            {plan && <>
              <h3 className="text-lg font-semibold">{plan.label}</h3>
              <p className="text-sm">{planSummary(plan, specification)}</p>
              <p className="text-xs text-slate-500">Inspecting this Plan does not run it.</p>
            </>}
          </section>
          <section className="min-w-0 space-y-3 p-5">
            <h2 className="flex items-center gap-2 font-semibold"><CodeBracketIcon className="size-5 text-blue-700" />Agent view</h2>
            <p className="font-mono text-xs text-slate-600">{fact.id} · {fact.provenance}</p>
            <pre aria-label="Agent fact" className="overflow-auto rounded-lg bg-slate-950 p-4 text-xs leading-5 text-slate-100">
              {JSON.stringify(fact.value, null, 2)}
            </pre>
          </section>
        </div>

        <section aria-label="Feature access" className="space-y-2 border-t border-slate-200 px-5 py-4 text-sm">
          {groups.map(({ label, edges }) => edges.length > 0 && (
            <div key={label} className="flex flex-wrap items-center gap-2">
              <span className="w-24 text-slate-600">{label}</span>
              {edges.map(edge => {
                const id = feature ? edge.from : edge.to;
                const related = context.facts.find(item => item.id === id);
                return <Link key={id} href={href(id)} scroll={false}
                  className="rounded-md bg-blue-50 px-2 py-1 text-blue-700 hover:underline">{related?.label}</Link>;
              })}
            </div>
          ))}
          {dependencies.length === 0 && <p className="text-slate-600">
            {plan?.id === 'delete' ? 'Delete uses the bound record ID only.' : 'No linked declarations.'}
          </p>}
        </section>
      </div>

      <IrInspector title="Middleware trace" source={fact.id} sections={[
        { label: 'Bus event', description: 'Declaration published on the request-local Agent bus.', value: event },
        { label: 'AgentController', description: 'The exact query and its result from AgentModel.', value: query },
        { label: 'AgentView', description: 'Selected fact and its access relationships.', value: { fact, dependencies } },
        { label: 'Context', description: 'All Contact declarations in this Agent view.', value: context },
      ]} />
    </section>
  );
}
