import { FormShapeSchema, type FormField } from '../../schema/form';
import { TableShapeSchema } from '../../schema/table';
import { RecordForm, type RecordDraft } from '../form/record';
import { TableRenderer } from '../table/table';
import { ContainerCard } from '../card/summary';
import { LinkRenderer } from '../list/link';
import { BreadcrumbsRenderer } from '../list/breadcrumbs';
import type { Row } from '../../generator/component/record-model';
import type { RecordDesign } from '../../generator/template/record';
import type { RecordScreen } from '../../generator/component/record-controller';

export type RecordActions = {
  save: (id: string | null, draft: RecordDraft, data: FormData) => Promise<RecordDraft>;
  cancel: () => Promise<void>;
  remove: (id: string) => Promise<void>;
};

function RecordDetails({ row, fields }: { row: Row; fields: FormField[] }) {
  return <dl className="divide-y divide-slate-100">
    {fields.map(field => <div key={field.id} className="grid gap-1 py-4 sm:grid-cols-[10rem_1fr]">
      <dt className="text-sm text-slate-500">{field.label}</dt>
      <dd className="whitespace-pre-line text-sm font-medium text-ink [overflow-wrap:anywhere]">{row[field.id] || '—'}</dd>
    </div>)}
  </dl>;
}

function ConfirmDelete({ remove, cancel }: { remove: () => Promise<void>; cancel: string }) {
  return <form action={remove} className="mt-6 flex items-center justify-end gap-5">
    <LinkRenderer link={{ href: cancel, label: 'Cancel' }} />
    <button type="submit" className="rounded-lg bg-danger px-4 py-2 text-sm font-medium text-white hover:bg-danger-hover">
      Confirm deletion
    </button>
  </form>;
}

export function RecordPage({ design, storeLabel, page, handlers }: {
  design: RecordDesign; storeLabel?: string; page: RecordScreen; handlers: RecordActions;
}) {
  const { route, title, model, view, controller } = design;
  const { label: name, features } = model;
  const { fields, primary, columns } = view;
  const { bindings } = controller;
  const label = (id: string) => bindings.find(binding => binding.plan === id)?.label;
  const actions = bindings.flatMap(({ plan, label }) =>
    plan === 'edit' || plan === 'delete' ? [{ id: plan, type: plan, label }] : []);

  function RowActions({ id }: { id: string }) {
    return <>{actions.map(action => <LinkRenderer key={action.id} link={{
      label: action.label, href: `${route}/${id}/${action.id}`, icon: action.id === 'edit' ? 'pencil' : 'trash',
    }} />)}</>;
  }

  if (page.screen === 'list') {
    const shape = TableShapeSchema.parse({
      columns: features.map(({ id, label }) => ({ key: id, label })),
      layout: { title, searchable: !!label('search'), hoverable: true,
        addButton: label('create') ? { label: label('create'), href: route + '/create' } : undefined },
      state: { status: 'success', totalPages: page.totalPages },
      actions,
    });
    return <main className="mx-auto max-w-6xl space-y-5">
      <div className="flex flex-wrap items-center justify-between gap-2 text-xs">
        <span className="font-semibold uppercase tracking-widest text-action">Business Form · {design.id}</span>
        <span className="text-slate-500">{page.count} {page.count === 1 ? 'record' : 'records'}{storeLabel && ' · ' + storeLabel}</span>
      </div>
      <TableRenderer shape={shape} data={page.rows}
        renderCell={(column, item) => column.key === primary
          ? <LinkRenderer link={{ href: route + '/' + item.id, label: String(item[primary] || item.id) }} />
          : <span className="block max-w-xs whitespace-pre-line [overflow-wrap:anywhere]">{String(item[column.key] || '—')}</span>}
        renderActions={item => <RowActions id={String(item.id)} />} />
      <details className="rounded-xl border border-slate-200 bg-slate-50 p-4 text-sm">
        <summary className="cursor-pointer font-medium text-ink">Application design · SDSL</summary>
        <dl className="mt-4 grid gap-3 sm:grid-cols-3">
          <div><dt className="font-medium">Model · {model.origin}</dt><dd>{name} · {features.length} Features</dd></div>
          <div><dt className="font-medium">View · {view.origin}</dt><dd>{fields.length} fields · {columns} column layout</dd></div>
          <div><dt className="font-medium">Controller · {controller.origin}</dt><dd>{bindings.length} Plans</dd></div>
        </dl>
        <div className="mt-4 grid gap-4 md:grid-cols-[1fr_2fr]">
          <dl className="space-y-3">{bindings.map(({ plan, components }) =>
            <div key={plan}><dt className="font-mono text-xs text-action">{model.id}.{plan}</dt>
              <dd className="text-slate-600">{components.join(' · ')}</dd></div>)}</dl>
          <pre className="max-h-72 min-w-0 overflow-auto rounded-lg bg-white p-4 text-xs">{JSON.stringify(design, null, 2)}</pre>
        </div>
      </details>
    </main>;
  }

  const row = page.screen === 'create' ? undefined : page.row;
  const heading = page.screen === 'detail' ? row?.[primary] || name : label(page.screen) || name;
  const href = route + (row ? '/' + row.id : '') + (page.screen === 'detail' ? '' : '/' + page.screen);
  const trail = <BreadcrumbsRenderer breadcrumbs={[
    { label: title, href: route }, { label: heading, href, active: true },
  ]} />;
  if (page.screen === 'create' || page.screen === 'edit') {
    const form = FormShapeSchema.parse({
      fields,
      layout: { title: row ? 'Edit ' + name.toLowerCase() : heading, columns, actions: [
        { id: 'cancel', label: 'Cancel', type: 'button', variant: 'secondary' },
        { id: 'submit', label: row ? 'Save changes' : heading, type: 'submit', variant: 'primary' },
      ] },
      state: { status: 'idle' },
    });
    const values = Object.fromEntries(fields.map(({ id }) => [id, row?.[id] ?? '']));
    return <main className="mx-auto max-w-xl">{trail}
      <div className="rounded-lg border border-slate-200">
        <RecordForm shape={form} values={values} saveAction={handlers.save.bind(null, row?.id ?? null)}
          cancelAction={handlers.cancel} />
      </div>
    </main>;
  }
  return <main className="mx-auto max-w-xl">{trail}
    <ContainerCard className="border border-slate-200">
      <h1 className="text-xl font-semibold">{page.screen === 'delete' ? 'Delete this ' + name.toLowerCase() + '?' : name + ' details'}</h1>
      <RecordDetails row={page.row} fields={fields} />
      {page.screen === 'delete'
        ? <ConfirmDelete remove={handlers.remove.bind(null, page.row.id)} cancel={route} />
        : <div className="mt-6 flex justify-end gap-5"><RowActions id={page.row.id} /></div>}
    </ContainerCard>
  </main>;
}
