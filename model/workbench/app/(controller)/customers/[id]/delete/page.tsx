import Link from "next/link";
import { notFound } from "next/navigation";
import { CustomerModel } from "@model/customer";
import deleteCustomer from "@/(controller)/customers/actions/delete";

export default async function Page(props: { params: Promise<{ id: string }> }) {
  const { id } = await props.params;
  const result = await CustomerModel.findById(id);
  if (result.status === "error" || !result.data) notFound();

  if (await CustomerModel.hasInvoices(id)) {
    return (
      <main className="max-w-xl mx-auto p-6">
        <h1 className="text-xl font-semibold">{result.data.name} has invoices</h1>
        <p className="my-4">A customer with invoices cannot be deleted.</p>
        <Link className="text-blue-600" href="/customers">Back to customers</Link>
      </main>
    );
  }

  return (
    <main className="max-w-xl mx-auto p-6">
      <h1 className="text-xl font-semibold">Delete customer?</h1>
      <p className="my-4">{result.data.name}</p>
      <form action={deleteCustomer.bind(null, id)} className="flex items-center gap-4">
        <Link href="/customers">Cancel</Link>
        <button type="submit" className="rounded-md bg-danger hover:bg-danger-hover px-4 py-2 text-white">
          Delete customer
        </button>
      </form>
    </main>
  );
}
