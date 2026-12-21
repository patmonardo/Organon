import { z } from 'zod';

const count = z.number().int().nonnegative();

// A reachable Application Server and a readable TaskDaemon are independent.
export const WorkbenchStatus = z.object({
  kernel: z.enum(['connected', 'unavailable', 'unconfigured']),
  jobs: z.object({ active: count, omitted: count }).nullable(),
});

// Only the Workbench requests live counts and a link to the latest job.
// No user names, application inputs, graph contents or ledger payloads.
export const KernelSession = WorkbenchStatus.extend({
  version: z.string().min(1).nullable(),
  catalog: z.object({
    algorithms: count, analytic: count, synthetic: count, components: count,
    graphs: count, datasets: count.nullable(), recipes: count, models: count,
  }).nullable(),
  jobs: WorkbenchStatus.shape.jobs.unwrap().extend({
    succeeded: count, failed: count, canceled: count, calls: count,
    latest: z.object({
      id: z.string().min(1),
      state: z.enum(['accepted', 'running', 'succeeded', 'failed', 'canceled']),
      plan: z.array(z.string()).nullable(),
    }).nullable(),
  }).nullable(),
});
export type KernelSession = z.infer<typeof KernelSession>;
