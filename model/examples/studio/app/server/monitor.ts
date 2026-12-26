import { createLogicApi, mockFormKernel, recordKernel, replayKernel,
  type KernelMonitor, type KernelPort, type KernelRun } from '@organon/logic';
import { applicationScope, connectApplicationServer } from '@sdk/execution/application-rest';
import { z } from 'zod';
import { requestContract, runtimeContracts } from '../data/pinakes/runtime-contract';
import { observeCall } from '../data/monitor/frame-observation';

export function localHost(host: string | null) {
  return Boolean(host && /^(localhost|127\.0\.0\.1)(:\d+)?$/.test(host));
}

// Start the transport timeout when a held request is actually dispatched.
export const livePort: KernelPort = {
  name: 'applications-rest', mode: 'live',
  run: request => connectApplicationServer(AbortSignal.timeout(5000)).run(request),
};

const sample = {
  user: { username: 'example' }, databaseId: 'demo',
  program: { shape: { required_fields: ['email'] }, morph: { patterns: ['form.return'] } },
};

type Exchange = { run: KernelRun; monitor: KernelMonitor; activityId?: string };
type Listener = () => void;
const activity = z.uuid().optional();
export type WireState = ReturnType<StudioMonitor['state']>;
export type WireCommand = 'watch' | 'pause' | 'resume' | 'step' | 'cancel' | 'clear' | 'mock' | 'catalog' | 'replay';

// Form mode identifies the Logic API under observation. Each exchange has
// its own source (live, mock or replay) within that mode.
export class StudioMonitor {
  readonly formMode = 'Absolute Form' as const;
  private readonly calls = new Map<string, Exchange>();
  private readonly listeners = new Set<Listener>();
  private readonly live: KernelPort;
  private readonly mock: KernelPort;
  private paused = false;
  private watch = '';
  private expiry?: NodeJS.Timeout;

  constructor(port: KernelPort = livePort) {
    this.live = port;
    this.mock = mockFormKernel('Contact preview', {
      preview: {
        ok: true, output: {
          version: 1, operator: 'form_server.prepare', linkedFormId: 'mock-contact',
          state: 'ready_for_evaluation', selectedForms: ['Contact'], logicBinding: null,
          graph: null, task: null,
        },
      },
    });
  }

  // Each exchange owns its recording. Evicting a completed exchange releases
  // its trace without disturbing held or running calls on the same port.
  private record(port: KernelPort, activityId?: string) {
    if (this.calls.size >= 32) {
      const oldest = [...this.calls].find(([, { run }]) => 'finishedAt' in run);
      if (!oldest) throw new Error('Finish a pending request before submitting another.');
      this.calls.delete(oldest[0]);
    }
    const monitor = recordKernel(port);
    monitor.subscribe(run => {
      const key = run.traceId + '/' + run.runId;
      this.calls.set(key, { monitor, run, activityId });
      this.publish();
    });
    if (this.paused) monitor.pause();
    return monitor;
  }

  private publish() {
    for (const notify of this.listeners) notify();
  }

  subscribe(notify: Listener) {
    clearTimeout(this.expiry);
    this.listeners.add(notify);
    return () => { this.listeners.delete(notify); };
  }

  get connected() { return this.listeners.size > 0; }

  state() {
    return {
      formMode: this.formMode, watch: this.watch, paused: this.paused, live: Boolean(process.env.ORGANON_APP_TOKEN),
      calls: Array.from(this.calls, ([key, { run, activityId }]) => ({
        activityId,
        key, model: run.request.model.id, api: requestContract(run.request)?.api, mode: run.mode, port: run.port, status: run.status,
        submittedAt: run.submittedAt, startedAt: run.startedAt, origin: run.origin,
        finishedAt: 'finishedAt' in run ? run.finishedAt : undefined,
      })),
    };
  }

  detail(key: string) {
    const entry = this.calls.get(key);
    if (!entry) return;
    const { run, monitor } = entry;
    return { run, observation: observeCall(run), trace: 'finishedAt' in run ? monitor.trace(run.runId) : undefined };
  }

  private clear() {
    for (const { run } of this.calls.values()) {
      if (!('finishedAt' in run)) throw new Error('Finish pending requests before clearing the trace.');
    }
    this.calls.clear();
    this.publish();
  }

  liveKernel(port: KernelPort = this.live, activityId?: string): KernelPort {
    // An optional client correlation label, never part of the Kernel request,
    // credentials, replay or control key. Ignore malformed labels.
    const id = activity.safeParse(activityId).data;
    return {
      name: port.name, mode: port.mode,
      run: async request => {
        // Match the validated wire address at submission time. Unwatched
        // work must bypass both recording and the pause queue.
        if (this.watch && !requestContract(request)?.methods.includes(this.watch)) return port.run(request);
        return this.record(port, id).run(request);
      },
    };
  }

  private held() {
    return [...this.calls.values()].filter(({ run }) => run.status === 'held');
  }

  control(command: WireCommand, key = '') {
    const entry = this.calls.get(key);
    switch (command) {
      case 'watch':
        if (this.paused) throw new Error('Resume before changing the Kernel watch.');
        if (key && !runtimeContracts.some(c => c.methods.includes(key))) throw new Error('Unknown Kernel contract.');
        this.watch = key;
        break;
      case 'pause':
        this.paused = true;
        break;
      case 'step':
        this.held()[0]?.monitor.step();
        break;
      case 'resume':
        this.paused = false;
        for (const { monitor } of this.held()) monitor.step();
        break;
      case 'cancel':
        if (!entry?.monitor.cancel(entry.run.runId)) throw new Error('Request is no longer held.');
        break;
      case 'clear':
        return this.clear();
      case 'mock':
        return createLogicApi(this.record(this.mock)).form.preview(sample);
      case 'catalog':
        if (!process.env.ORGANON_APP_TOKEN) throw new Error('No live Kernel configured.');
        return createLogicApi(this.record(this.live)).form.catalog(applicationScope());
      case 'replay': {
        if (!entry || !('result' in entry.run)) throw new Error('Select a completed exchange.');
        const replay = replayKernel(entry.monitor.trace(entry.run.runId));
        return this.record(replay).run(entry.run.request);
      }
      default: throw new Error('Unknown monitor control.');
    }
    this.publish();
  }

  disconnect(expire: () => void) {
    this.paused = false;
    for (const { monitor, run } of this.held()) monitor.cancel(run.runId, 'Monitor disconnected');
    this.expiry = setTimeout(expire, 60_000).unref();
  }
}

// Next can load the wire endpoint and the Form pages in separate bundles.
// The opaque cookie selects a session inside this Studio process only.
const host = globalThis as typeof globalThis & { studioWires?: Map<string, StudioMonitor> };
const sessions = host.studioWires ??= new Map<string, StudioMonitor>();
export const sessionCookie = 'organon-studio-monitor';

export function activeMonitor(id?: string) {
  const session = id && sessions.get(id);
  return session && session.connected ? session : undefined;
}

export function connectMonitor(cookie: string | undefined, notify: Listener) {
  const id = cookie && sessions.has(cookie) ? cookie : crypto.randomUUID();
  const session = sessions.get(id) ?? new StudioMonitor();
  sessions.set(id, session);
  const unsubscribe = session.subscribe(notify);
  return {
    id, session,
    close() {
      unsubscribe();
      if (session.connected) return;
      session.disconnect(() => sessions.delete(id));
    },
  };
}
