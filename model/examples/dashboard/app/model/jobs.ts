import { createConnection } from 'node:net';
import { join } from 'node:path';
import { TaskSnapshotResponse } from '@organon/model/sdsl/task-snapshot';

const maxBytes = 4 * 1024 * 1024;

export class InvalidSnapshot extends Error {}

// The server chooses one local Kernel session. No request value can select a
// socket, start a process or send a command to the daemon.
export class JobModel {
  static async snapshot() {
    const path = process.env.ORGANON_TASK_SOCKET ||
      (process.env.XDG_RUNTIME_DIR && join(process.env.XDG_RUNTIME_DIR, 'organon-jobs.sock'));
    if (!path) throw new Error('No task socket configured');

    const socket = createConnection(path);
    const timeout = setTimeout(() => socket.destroy(new Error('Snapshot timed out')), 2000);
    try {
      const chunks: Buffer[] = [];
      let bytes = 0;
      for await (const chunk of socket) {
        bytes += chunk.length;
        if (bytes > maxBytes) throw new InvalidSnapshot();
        chunks.push(chunk);
      }
      try {
        return TaskSnapshotResponse.parse(JSON.parse(Buffer.concat(chunks).toString('utf8')));
      } catch {
        throw new InvalidSnapshot();
      }
    } finally {
      clearTimeout(timeout);
      socket.destroy();
    }
  }
}
