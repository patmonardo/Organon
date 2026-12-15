import { headers } from 'next/headers';
import { AlgorithmModel, isWorkbenchHost } from '@model/algorithms';
import { AlgorithmsView } from '@view/algorithms';

export const metadata = { title: 'Algorithms · Organon Dashboard' };

export default async function Algorithms() {
  const host = (await headers()).get('host');
  if (!isWorkbenchHost(host) || !process.env.ORGANON_APP_TOKEN) {
    return <AlgorithmsView />;
  }
  let catalog;
  try {
    catalog = await new AlgorithmModel().catalog();
  } catch {
    return <AlgorithmsView unavailable />;
  }
  return <AlgorithmsView catalog={catalog} />;
}
