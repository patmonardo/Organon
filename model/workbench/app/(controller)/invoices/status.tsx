import type { InvoiceStatus as Status } from '@data/schema/invoice';

const colors = {
  PAID: 'bg-green-100 text-green-800',
  PENDING: 'bg-amber-100 text-amber-900',
  OVERDUE: 'bg-red-50 text-danger',
  DRAFT: 'bg-slate-100 text-slate-700',
} satisfies Record<Status, string>;

export default function InvoiceStatus({ status }: { status: Status }) {
  return (
    <span className={'inline-flex w-fit items-center rounded-full px-2 py-1 text-xs font-medium ' + colors[status]}>
      {status}
    </span>
  );
}
