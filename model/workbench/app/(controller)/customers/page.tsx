import { CustomerController } from "@controller/customer";

export default async function Page({ searchParams }: {
  searchParams: Promise<{ query?: string | string[]; page?: string | string[] }>;
}) {
  const params = await searchParams;
  const query = Array.isArray(params.query) ? params.query[0] : params.query;
  const requested = Number(Array.isArray(params.page) ? params.page[0] : params.page);
  const page = Number.isSafeInteger(requested) && requested > 0 ? requested : 1;

  return (
    <main className="mx-auto max-w-7xl p-4">
      {await CustomerController.listCustomers(query, page)}
    </main>
  );
}
