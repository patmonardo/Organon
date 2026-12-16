import { shellManual } from '@model/shell-manual';
import { ShellManualView } from '@view/shell-manual';

export const metadata = { title: 'Shell manual · Doctrine · Organon Dashboard' };

export default async function Shell({ searchParams }: {
  searchParams: Promise<{ component?: string; namespace?: string }>;
}) {
  const { component, namespace } = await searchParams;
  const initial = component ?? namespace;
  return <ShellManualView key={initial} manual={shellManual} initial={initial} />;
}
