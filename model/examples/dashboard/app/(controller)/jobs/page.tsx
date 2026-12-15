import { doctrineReading } from '@model/doctrine';
import { JobsView } from '@view/jobs';

export const metadata = { title: 'Jobs · Organon Dashboard' };

export default function Jobs() {
  return <JobsView reading={doctrineReading('jobs')} />;
}
