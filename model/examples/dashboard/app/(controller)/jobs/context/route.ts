import { JobController } from '@controller/jobs';

export const runtime = 'nodejs';
export const dynamic = 'force-dynamic';

export async function GET() {
  return JobController.snapshot('agent');
}
