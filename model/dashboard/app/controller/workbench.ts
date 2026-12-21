import { z } from 'zod';
import { isActiveJob } from '@organon/model/sdsl/task-snapshot';
import { KernelSession, WorkbenchStatus } from '@data/schema/workbench';
import { connectApplicationServer } from '@model/application-rest';
import { isWorkbenchHost } from '@model/graph-workbench';
import { FormCatalogModel } from '@model/form-catalog';
import { JobModel } from '@model/jobs';

const version = z.object({ crate: z.literal('gds'), version: z.string().min(1) });

async function kernelStatus() {
  if (!process.env.ORGANON_APP_TOKEN) return { kernel: 'unconfigured', version: null };
  try {
    const port = connectApplicationServer(AbortSignal.timeout(2000));
    const reply = await port.run({ model: { id: 'gds.version' }, input: { op: 'version' } });
    if (reply.ok) return { kernel: 'connected', version: version.parse(reply.output).version };
  } catch { /* A missing session must leave the recording available. */ }
  return { kernel: 'unavailable', version: null };
}

async function catalogCounts() {
  const { entries, datasetSource } = await new FormCatalogModel(connectApplicationServer(AbortSignal.timeout(2000))).inspect();
  const counts = { algorithms: 0, analytic: 0, synthetic: 0, components: 0, graphs: 0, datasets: 0, recipes: 0, models: 0 };
  for (const row of entries) {
    switch (row.type) {
      case 'operation': counts[row.intension ?? 'algorithms']++; break;
      case 'component': counts.components++; break;
      case 'dataset': counts.datasets++; break;
      case 'graph': counts.graphs++; break;
      case 'recipe': counts.recipes++; break;
      case 'model': counts.models++; break;
    }
  }
  if (datasetSource === 'unavailable' || datasetSource === 'unconfigured') {
    return { ...counts, datasets: null };
  }
  return counts;
}

export async function workbenchStatus(host: string | null, session = false) {
  const schema = session ? KernelSession : WorkbenchStatus;
  if (!isWorkbenchHost(host)) {
    return schema.parse({ kernel: 'unconfigured', version: null, catalog: null, jobs: null });
  }
  const [kernel, snapshot, catalog] = await Promise.all([
    kernelStatus(),
    JobModel.snapshot().catch(() => null),
    session && process.env.ORGANON_APP_TOKEN ? catalogCounts().catch(() => null) : null,
  ]);
  const retained = snapshot?.data.jobs ?? [];
  const latest = retained[0];
  const jobs = snapshot && {
    active: retained.filter(isActiveJob).length,
    omitted: snapshot.data.omitted,
    succeeded: retained.filter(job => job.state === 'succeeded').length,
    failed: retained.filter(job => job.state === 'failed').length,
    canceled: retained.filter(job => job.state === 'canceled').length,
    calls: retained.reduce((n, job) => n + job.calls, 0),
    latest: latest ? {
      id: latest.id, state: latest.state,
      plan: latest.gdsl?.components?.map(call => call.component) ?? null,
    } : null,
  };
  return schema.parse({ ...kernel, catalog, jobs });
}
