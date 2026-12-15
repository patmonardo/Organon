import { contextFromFactTrace } from './fact-trace';
import type { TaskSnapshot } from './task-snapshot';

// Project one confirmed snapshot. Repeated reads do not append duplicate facts
// or infer a transition that was absent from the Kernel ledger.
export function taskContext({ pid, jobs, omitted, version }: TaskSnapshot) {
  const context = contextFromFactTrace(jobs.map(job => ({
    kind: 'task.JobStatus',
    payload: job,
    meta: {
      factStore: {
        store: 'TaskDaemon', op: 'index', kind: job.task, ids: [pid + '/' + job.id],
      },
    },
  })), {
    schema: { id: 'task.snapshot', name: 'TaskDaemon jobs' },
    maxFacts: jobs.length,
  });
  return { source: { pid, omitted, version }, context };
}
