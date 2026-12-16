import { z } from 'zod';
import { isActiveJob } from '@organon/model/sdsl/task-snapshot';
import { WorkbenchStatus } from '@data/schema/workbench';
import { connectApplicationServer } from '@model/application-rest';
import { isWorkbenchHost } from '@model/graph-workbench';
import { JobModel } from '@model/jobs';

const version = z.object({ crate: z.literal('gds'), version: z.string().min(1) });

async function kernelStatus() {
  if (!process.env.ORGANON_APP_TOKEN) return 'unconfigured';
  try {
    const port = connectApplicationServer(AbortSignal.timeout(2000));
    const reply = await port.run({ model: { id: 'gds.version' }, input: { op: 'version' } });
    if (reply.ok && version.safeParse(reply.output).success) return 'connected';
  } catch { /* A missing session must leave the recording available. */ }
  return 'unavailable';
}

export async function workbenchStatus(host: string | null) {
  if (!isWorkbenchHost(host)) return WorkbenchStatus.parse({ kernel: 'unconfigured', jobs: null });
  const [kernel, snapshot] = await Promise.all([
    kernelStatus(),
    JobModel.snapshot().catch(() => null),
  ]);
  const jobs = snapshot && {
    active: snapshot.data.jobs.filter(isActiveJob).length, omitted: snapshot.data.omitted,
  };
  return WorkbenchStatus.parse({ kernel, jobs });
}
