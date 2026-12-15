import { z } from 'zod';

// Versioned, read-only projection of Kernel TaskDaemon and TaskLedger.
// This is also the data an Agent can consume without importing React or Node.
const count = z.number().int().nonnegative();
const terminal = z.enum(['succeeded', 'failed', 'canceled']);
const call = { index: count, component: z.string(), mode: z.string() };

// The Kernel sends the complete plan in execution order, or only its size.
// Call indices always identify declarations, including in the event stream.
export const componentLimit = 64;
export const ComponentPlanSchema = z.object({
  version: z.literal(1),
  componentCount: count,
  components: z.array(z.object({
    ...call,
    intension: z.enum(['analytic', 'synthetic']).nullable(),
    requires: z.array(count).max(componentLimit),
  })).max(componentLimit).nullable(),
}).refine(({ componentCount, components }) => {
  if (components === null) return componentCount > componentLimit;
  if (components.length !== componentCount) return false;
  const scheduled = new Set<number>();
  for (const { index, requires } of components) {
    if (index >= componentCount || scheduled.has(index)) return false;
    if (new Set(requires).size !== requires.length || requires.some(id => !scheduled.has(id))) return false;
    scheduled.add(index);
  }
  return true;
}, 'Expected a complete plan with each prerequisite scheduled before its consumer');

const storeSample = z.object({ nodes: count, relationships: count, estimatedBytes: count });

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
  gdsl: ComponentPlanSchema.optional(),
  graphStore: z.object({ input: storeSample, output: storeSample.optional() }).optional(),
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
