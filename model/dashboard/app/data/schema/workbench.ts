import { z } from 'zod';

// A reachable Application Server and a readable TaskDaemon are independent.
export const WorkbenchStatus = z.object({
  kernel: z.enum(['connected', 'unavailable', 'unconfigured']),
  jobs: z.object({
    active: z.number().int().nonnegative(),
    omitted: z.number().int().nonnegative(),
  }).nullable(),
});
