import { headers } from 'next/headers';
import { AlgorithmModel, isWorkbenchHost } from '@model/algorithms';
import { AlgorithmsView } from '@view/algorithms';

export const metadata = { title: 'Algorithms · Organon Dashboard' };

export default async function Algorithms({ searchParams }: { searchParams: Promise<{ pipeline?: string }> }) {
  const referrals = (await searchParams).pipeline === 'referrals';
  const initialPipeline = referrals ? (await import('@model/shell-manual')).referralPipeline() : undefined;
  const host = (await headers()).get('host');
  if (!isWorkbenchHost(host) || !process.env.ORGANON_APP_TOKEN) {
    return <AlgorithmsView key={String(referrals)} initialPipeline={initialPipeline} />;
  }
  let catalog;
  try {
    catalog = await new AlgorithmModel().catalog();
  } catch {
    return <AlgorithmsView key={String(referrals)} initialPipeline={initialPipeline} unavailable />;
  }
  return <AlgorithmsView key={String(referrals)} initialPipeline={initialPipeline} catalog={catalog} />;
}
