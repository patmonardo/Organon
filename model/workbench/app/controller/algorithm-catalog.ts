import { headers } from 'next/headers';
import { AlgorithmModel, isWorkbenchHost } from '@model/algorithms';
import { shellManual } from '@model/shell-manual';

// Both applications offer the same catalog. Doctrine describes each call,
// while the connected Kernel decides which modes are available.
const purposes = Object.fromEntries(shellManual.components
  .filter(component => component.kind === 'algorithm')
  .map(component => [component.name, component.purpose]));

export async function algorithmCatalog() {
  const host = (await headers()).get('host');
  if (!isWorkbenchHost(host) || !process.env.ORGANON_APP_TOKEN) return { purposes };
  try {
    return { purposes, catalog: await new AlgorithmModel().catalog() };
  } catch {
    return { purposes, unavailable: true };
  }
}
