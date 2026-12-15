import type { Contact } from '../../generated/prisma/client';
import Link from 'next/link';
import { contact } from '@data/schema/contact';
import { RecordForm } from '@graphics/form/record';
import { FormShapeSchema } from '@graphics/schema/form';
import { Table } from '@graphics/table/table';
import { defineTable, type TableColumn, type TableShape } from '@graphics/schema/table';
import { cancelContact, saveContact } from '@/(controller)/contacts/actions';

const { shape, specification } = contact;

export function ContactView({ row }: { row?: Contact }) {
  const form = FormShapeSchema.parse({
    fields: shape.fields.map(field => ({
      ...field,
      label: field.required ? field.label : `${field.label} (optional)`,
      maxLength: field.validation?.maxLength,
    })),
    layout: {
      title: row ? 'Edit contact' : 'New contact',
      columns: 'single',
      actions: [
        { id: 'cancel', type: 'button', label: 'Cancel', variant: 'secondary' },
        { id: 'submit', type: 'submit', label: row ? 'Save changes' : 'Create contact', variant: 'primary' },
      ],
    },
    state: { status: 'idle' },
  });
  const values = Object.fromEntries(
    shape.fields.map(({ id }) => [id, row?.[id as keyof typeof contact.values.shape] ?? ''])
  );
  return (
    <div className="mx-auto max-w-xl rounded-lg border border-slate-200">
      <RecordForm shape={form} values={values}
        saveAction={saveContact.bind(null, row?.id ?? null)} cancelAction={cancelContact} />
    </div>
  );
}

export class ContactTable extends Table<TableShape> {
  protected defineShape() {
    const search = specification.plans.find(p => p.id === 'search');
    const create = specification.plans.some(p => p.id === 'create');
    return defineTable({
      columns: specification.features.map(({ id, label }) => ({
        key: id, label, sortable: false, filterable: search?.featureIds.includes(id) ?? false,
      })),
      layout: {
        title: specification.title, searchable: !!search, responsive: true,
        paginated: true, striped: false, hoverable: true,
        addButton: create ? { label: 'New contact', href: '/contacts/create' } : undefined,
      },
      actions: specification.plans
        .filter(plan => plan.id === 'edit' || plan.id === 'delete')
        .map(({ id, label }) => ({ id, type: id, label })),
    });
  }

  renderCell(column: TableColumn, row: Contact) {
    const value = super.renderCell(column, row);
    return <span className="block max-w-xs whitespace-pre-line break-words">{value || '—'}</span>;
  }

  renderActions(row: Contact, actions: NonNullable<TableShape['actions']>) {
    return actions.map(({ id, label }) => (
      <Link key={id} href={`/contacts/${row.id}/${id}`}
        className={id === 'delete' ? 'text-red-700 hover:underline' : 'text-blue-700 hover:underline'}>
        {label}
      </Link>
    ));
  }
}
