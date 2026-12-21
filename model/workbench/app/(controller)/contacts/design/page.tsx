import Link from 'next/link';
import { contact } from '@data/schema/contact';
import { RecordDesign } from '@view/record-design';

export default function ContactDesign() {
  return (
    <>
      <RecordDesign specification={contact.specification} shape={contact.shape} />
      <div className="mt-6 flex flex-wrap items-center justify-between gap-4 text-sm">
        <a href="/contacts/schema" className="text-blue-700 hover:underline">View the Agent context as JSON</a>
        {contact.specification.plans.some(p => p.id === 'create') && (
          <Link href="/contacts/create" className="rounded-md bg-blue-600 px-4 py-2 text-white">New contact</Link>
        )}
      </div>
    </>
  );
}
