import { taskContext } from '@organon/model/sdsl/task-context';
import { InvalidSnapshot, JobModel } from '@model/jobs';

export class JobController {
  static async snapshot(view: 'snapshot' | 'agent' = 'snapshot') {
    const headers = { 'Cache-Control': 'no-store' };
    try {
      const response = await JobModel.snapshot();
      return Response.json(view === 'agent' ? taskContext(response.data) : response, { headers });
    } catch (error) {
      const invalid = error instanceof InvalidSnapshot;
      return Response.json({
        ok: false, op: 'task.snapshot',
        error: { code: invalid ? 'INVALID_SNAPSHOT' : 'DAEMON_UNAVAILABLE' },
      }, { headers, status: invalid ? 502 : 503 });
    }
  }
}
