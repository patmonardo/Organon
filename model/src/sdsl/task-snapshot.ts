import { z } from 'zod';

// Versioned, read-only projection of Kernel TaskDaemon and TaskLedger.
// This is also the data an Agent can consume without importing React or Node.
const count = z.number().int().nonnegative();
const terminal = z.enum(['succeeded', 'failed', 'canceled']);
const call = { index: count, component: z.string(), mode: z.string() };

export const TaskEventSchema = z.object({
  sequence: count,
  atMs: count,
  observation: z.discriminatedUnion('event', [
    z.object({ event: z.literal('job_begun') }),
    z.object({ event: z.literal('stage_begun'), stage: z.string() }),
    z.object({ event: z.literal('stage_ended'), stage: z.string() }),
    z.object({ event: z.literal('call_begun'), ...call }),
    z.object({
      event: z.literal('call_ended'), ...call,
      outcome: z.enum(['completed', 'failed', 'skipped', 'canceled']),
    }),
    z.object({ event: z.literal('stop_requested') }),
    z.object({ event: z.literal('job_failed'), class: z.string() }),
    z.object({ event: z.literal('job_ended'), state: terminal }),
  ]),
});

export const TaskJobSchema = z.object({
  id: z.string(),
  owner: z.string(),
  task: z.string(),
  state: z.enum(['accepted', 'running', ...terminal.options]),
  stage: z.string().nullable(),
  stopRequested: z.boolean(),
  calls: count,
  events: z.array(TaskEventSchema),
});

export const TaskSnapshotSchema = z.object({
  version: z.literal(1),
  pid: count,
  omitted: count,
  jobs: z.array(TaskJobSchema),
});

export const TaskSnapshotResponse = z.object({
  ok: z.literal(true),
  op: z.literal('task.snapshot'),
  data: TaskSnapshotSchema,
});

export type TaskSnapshot = z.infer<typeof TaskSnapshotSchema>;
export type TaskJob = z.infer<typeof TaskJobSchema>;
export type TaskEvent = z.infer<typeof TaskEventSchema>;

export function isActiveJob(job: TaskJob) {
  return job.state === 'accepted' || job.state === 'running';
}
