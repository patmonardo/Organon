import Link from "next/link";
import { notFound } from "next/navigation";
import { InvoiceModel } from "@model/invoice";
import deleteInvoice from "@/(controller)/invoices/actions/delete";

export default async function Page(props: { params: Promise<{ id: string }> }) {
  const { id } = await props.params;
  const result = await InvoiceModel.findById(id);
  if (result.status === "error" || !result.data) notFound();

  return (
    <main className="max-w-xl mx-auto p-6">
      <h1 className="text-xl font-semibold">Delete invoice?</h1>
      <p className="my-4">{result.data.customer.name} · ${(result.data.amount / 100).toFixed(2)}</p>
      <form action={deleteInvoice.bind(null, id)} className="flex items-center gap-4">
        <Link href="/invoices">Cancel</Link>
        <button type="submit" className="rounded-md bg-danger hover:bg-danger-hover px-4 py-2 text-white">
          Delete invoice
        </button>
      </form>
    </main>
  );
}
