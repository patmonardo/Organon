import { notFound } from 'next/navigation';
import { suppliers } from '../../../../../../examples/business-mvc/suppliers';
import { save, remove, cancel } from '../actions';

export const metadata = { title: 'Suppliers · Business MVC' };

export default async function Page({ params, searchParams }: {
  params: Promise<{ path?: string[] }>;
  searchParams: Promise<{ query?: string; page?: string }>;
}) {
  const { query, page } = await searchParams;
  const screen = suppliers.controller.open((await params).path, query, page);
  if (!screen) notFound();
  return <suppliers.View page={screen} handlers={{ save, remove, cancel }} />;
}
