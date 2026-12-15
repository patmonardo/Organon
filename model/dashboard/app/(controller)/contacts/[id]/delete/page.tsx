import Link from 'next/link';
import { ContactController } from '@controller/contact';
import { deleteContact } from '../../actions';

export default async function DeleteContact({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  const row = await ContactController.load(id);
  return (
    <section className="mx-auto max-w-xl rounded-lg border border-slate-200 p-6">
      <h1 className="text-xl font-semibold">Delete contact?</h1>
      <p className="mt-4 break-words">{row.name}</p>
      <p className="mb-6 break-words text-sm text-slate-600">{row.email}</p>
      <form action={deleteContact.bind(null, id)} className="flex items-center justify-end gap-4">
        <Link href="/contacts">Cancel</Link>
        <button type="submit" className="rounded-md bg-red-600 px-4 py-2 text-white">Delete contact</button>
      </form>
    </section>
  );
}
