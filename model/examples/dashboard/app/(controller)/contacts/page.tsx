import { ContactController } from '@controller/contact';
import { ContactTable } from '@view/contact';

export default async function Contacts({ searchParams }: {
  searchParams: Promise<{ query?: string; page?: string }>;
}) {
  const { query, page } = await searchParams;
  const { rows, totalPages } = await ContactController.list(query, page);
  const table = new ContactTable(rows);
  table.setState({ totalPages });
  return table.render();
}
