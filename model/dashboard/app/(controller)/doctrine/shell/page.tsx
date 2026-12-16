import { shellManual } from '@model/shell-manual';
import { ShellManualView } from '@view/shell-manual';

export const metadata = { title: 'Shell manual · Doctrine · Organon Dashboard' };

export default async function Shell({ searchParams }: {
  searchParams: Promise<{ component?: string }>;
}) {
  const { component } = await searchParams;
  return <ShellManualView key={component} manual={shellManual} initial={component} />;
}
