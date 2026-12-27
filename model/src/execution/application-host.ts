import { ApplicationIdentitySchema, type ApplicationIdentity } from '../sdsl/idea';

// A host runs trusted TypeScript in its own process. Keep per-request capabilities
// (Agent scope, credentials, Monitor) on the caller's side of run().
export type ResidentApplication<API> = ApplicationIdentity & {
  activate: () => Promise<Resident<API>> | Resident<API>;
};

type Resident<API> = { api: API; deactivate?: () => void | Promise<void> };
type Event = { time: number; action: string; outcome: 'started' | 'completed' | 'failed' };
export type ApplicationStatus = ApplicationIdentity & {
  state: 'inactive' | 'activating' | 'active' | 'deactivating';
  activatedAt?: number;
  running: number;
  events: Event[];
};

export class ApplicationHost {
  private readonly applications = new Map<string, () => ApplicationStatus>();

  inspect() {
    return Array.from(this.applications.values(), read => read());
  }

  register<API>({ activate, ...identity }: ResidentApplication<API>) {
    const { id, name } = ApplicationIdentitySchema.parse(identity);
    if (this.applications.has(id)) throw new Error('Application already registered: ' + id);

    let resident: Resident<API> | undefined;
    let pending: Promise<void> | undefined;
    let stopping = false;
    let running = 0;
    let activatedAt: number | undefined;
    const events: Event[] = [];
    function record(action: string, outcome: Event['outcome']) {
      events.unshift({ time: Date.now(), action, outcome });
      events.length = Math.min(events.length, 24);
    }
    function status(): ApplicationStatus {
      const state = stopping ? 'deactivating' : pending ? 'activating' : resident ? 'active' : 'inactive';
      return { id, name, state, activatedAt, running, events: events.map(event => ({ ...event })) };
    }
    this.applications.set(id, status);

    // Share the first activation across callers. A failed start is retryable.
    async function start() {
      if (stopping) throw new Error(name + ' is deactivating.');
      if (resident) return;
      pending ??= Promise.resolve().then(async () => {
        record('Activate', 'started');
        try {
          resident = await activate();
          activatedAt = Date.now();
          record('Activate', 'completed');
        } catch (error) {
          record('Activate', 'failed');
          throw error;
        } finally {
          pending = undefined;
        }
      });
      return pending;
    }

    async function run<T>(action: string, invoke: (api: API) => T | Promise<T>): Promise<T> {
      running++;
      try {
        await start();
        record(action, 'started');
        try {
          const result = await invoke(resident!.api);
          record(action, 'completed');
          return result;
        } catch (error) {
          record(action, 'failed');
          throw error;
        }
      } finally {
        running--;
      }
    }

    async function deactivate() {
      if (running || pending || stopping) throw new Error(name + ' is busy. Wait for pending work to finish.');
      if (!resident) return;
      stopping = true;
      record('Deactivate', 'started');
      try {
        await resident.deactivate?.();
        resident = undefined;
        activatedAt = undefined;
        record('Deactivate', 'completed');
      } catch (error) {
        record('Deactivate', 'failed');
        throw error;
      } finally {
        stopping = false;
      }
    }
    return { status, activate: start, run, deactivate };
  }
}
