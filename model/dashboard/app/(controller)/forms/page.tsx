import { doctrineReading } from '@model/doctrine';
import { contactReferrals, exampleForm, formSources } from '@model/forms';
import { FormsView } from '@view/forms';

export const metadata = { title: 'Form Manager · Organon Dashboard' };

export default async function Forms({ searchParams }: { searchParams: Promise<{ run?: string }> }) {
  const { run } = await searchParams;
  const initial = run === 'ephemeral' || run === 'published' ? run : 'original';
  return <FormsView key={initial} initial={initial} example={exampleForm} study={contactReferrals} sources={formSources} reading={doctrineReading('forms')} />;
}
