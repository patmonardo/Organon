import { redirect } from 'next/navigation';
import { algorithmCatalog } from '@controller/algorithm-catalog';
import { AlgorithmsView } from '@view/algorithms';

export const metadata = { title: 'Algorithms · Organon Dashboard' };

export default async function Algorithms({ searchParams }: { searchParams: Promise<{ pipeline?: string }> }) {
  if ((await searchParams).pipeline === 'referrals') redirect('/automation?pipeline=referrals');
  return <AlgorithmsView {...await algorithmCatalog()} />;
}
