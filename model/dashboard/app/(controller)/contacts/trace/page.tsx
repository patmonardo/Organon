import { notFound } from 'next/navigation';
import { contactTrace } from '@controller/contact-trace';
import { ContactTraceView } from '@view/contact-trace';

export const metadata = { title: 'Contact Agent trace · Organon Dashboard' };

export default async function TracePage({ searchParams }: {
  searchParams: Promise<{ fact?: string | string[] }>;
}) {
  const { fact } = await searchParams;
  if (Array.isArray(fact)) notFound();
  const trace = contactTrace(fact);
  if (!trace) notFound();
  return <ContactTraceView trace={trace} />;
}
