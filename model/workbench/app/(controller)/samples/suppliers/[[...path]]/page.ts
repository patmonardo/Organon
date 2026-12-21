import { notFound } from 'next/navigation';
import { business, suppliers } from '../../../../../../examples/business-mvc/suppliers';
import { save, remove, cancel } from '../actions';

export const metadata = { title: suppliers.design.title + ' · ' + business.design.name };

export default async function Page({ params, searchParams }: {
  params: Promise<{ path?: string[] }>;
  searchParams: Promise<{ query?: string; page?: string }>;
}) {
  const { query, page } = await searchParams;
  const { path } = await params;
  return suppliers.controller.render({ path, query, page }, { save, remove, cancel }) ?? notFound();
}
