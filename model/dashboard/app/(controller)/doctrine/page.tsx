import { notFound } from 'next/navigation';
import { doctrineCollection } from '@model/doctrine-catalog';
import { DoctrineWorkbench } from '@view/doctrine-workbench';

export const metadata = { title: 'Doctrine Workbench · Organon Dashboard' };
const collection = doctrineCollection();

export default async function Doctrine({ searchParams }: {
  searchParams: Promise<{ example?: string | string[] }>;
}) {
  const { example } = await searchParams;
  if (example !== undefined && (typeof example !== 'string' || !collection.entries.some(e => e.example === example))) {
    notFound();
  }
  return <DoctrineWorkbench key={example} collection={collection} initial={example} />;
}
