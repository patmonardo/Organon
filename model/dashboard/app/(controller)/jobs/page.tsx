import { doctrineReading } from '@model/doctrine';
import { JobsView } from '@view/jobs';

export const metadata = { title: 'Jobs · Organon Dashboard' };

export default async function Jobs({ searchParams }: { searchParams: Promise<{ job?: string | string[] }> }) {
  const { job } = await searchParams;
  return <JobsView reading={doctrineReading('jobs')} jobId={typeof job === 'string' ? job : undefined} />;
}
