import { KernelRunResultStrictSchema } from './invariants';
import { KernelRunRequestSchema, type KernelMode, type KernelPort, type KernelRunRequest, type KernelRunResult } from './kernel-port';
import { kernelRunRequestToTraceEvent, kernelRunResultToTraceEvent } from './kernel-trace';
import type { TraceEvent } from './trace';

// Use the same TSJSON boundary for submission, observation and playback.
export function snapshot<T>(value: T): T {
  return JSON.parse(JSON.stringify(value, (_key, item) => {
    if (typeof item === 'function' || typeof item === 'symbol' ||
        (typeof item === 'number' && !Number.isFinite(item))) {
      throw new TypeError('Expected a TSJSON value');
    }
    return item;
  }));
}

export type KernelSource = { port: string; mode: KernelMode; runId: string; traceId?: string };

type Submission = KernelSource & {
  request: KernelRunRequest;
  submittedAt: number;
  startedAt?: number;
  origin?: KernelSource;
};

export type KernelRun = Submission & (
  | { status: 'held' | 'running' }
  | { status: 'returned' | 'refused'; result: KernelRunResult; finishedAt: number }
  | { status: 'threw' | 'cancelled'; exception: { name: string; message: string }; finishedAt: number }
);

export const KERNEL_EXCEPTION = 'kernel.run.exception';

function events(run: KernelRun): TraceEvent[] {
  const { request, port, mode, runId, traceId, origin, submittedAt, startedAt } = run;
  if (!('finishedAt' in run)) throw new Error('Incomplete Kernel trace at run ' + runId);
  const meta = { port, mode, runId, traceId, origin, submittedAt, startedAt };
  const start = kernelRunRequestToTraceEvent(request, { runId, meta });
  const end = { ...meta, status: run.status, finishedAt: run.finishedAt };
  if ('result' in run) {
    return [start, kernelRunResultToTraceEvent(run.result, { runId, request, meta: end })];
  }
  // A local cancellation or thrown adapter error is never a Kernel judgment.
  return [start, {
    kind: KERNEL_EXCEPTION, payload: { request, exception: run.exception },
    meta: { ...end, factStore: { store: 'kernel', kind: 'kernel.run', op: 'index', ids: [runId] } },
  }];
}

type SourcePort = KernelPort & { originFor?(request: KernelRunRequest): KernelSource | undefined };
type Observer = (run: KernelRun) => void;
type Held = { start(): void; cancel(reason: string): void };

function exceptionDetails(error: unknown) {
  if (error instanceof Error) return { name: error.name, message: error.message };
  return { name: 'Error', message: typeof error === 'string' ? error : 'Non-Error thrown by Kernel port' };
}

// One monitor per session. Control affects admission only. Work already sent
// to a live port cannot be recalled by changing the monitor's state.
export class KernelMonitor implements KernelPort {
  readonly mode: KernelMode;
  readonly name: string;
  readonly traceId = globalThis.crypto.randomUUID();
  private sequence = 0;
  private stopped = false;
  private readonly runs = new Map<string, KernelRun>();
  private readonly queue = new Map<string, Held>();
  private readonly observers = new Set<Observer>();
  private observerErrors = 0;

  constructor(private readonly port: SourcePort) {
    this.name = port.name;
    this.mode = port.mode ?? 'unknown';
  }

  get paused() { return this.stopped; }
  get observerFailures() { return this.observerErrors; }
  pause() { this.stopped = true; }

  step(): string | undefined {
    const next = this.queue.entries().next();
    if (next.done) return;
    const [id, call] = next.value;
    this.queue.delete(id);
    call.start();
    return id;
  }

  resume() {
    this.stopped = false;
    while (!this.stopped && this.queue.size) this.step();
  }

  cancel(runId: string, reason = 'Cancelled before Kernel dispatch'): boolean {
    const call = this.queue.get(runId);
    if (!call) return false;
    this.queue.delete(runId);
    call.cancel(reason);
    return true;
  }

  subscribe(observer: Observer) {
    this.observers.add(observer);
    return () => { this.observers.delete(observer); };
  }

  // A broken display must never turn a completed write into a failed call.
  private async notify(observe: Observer, run: KernelRun) {
    try {
      await observe(snapshot(run));
    } catch {
      this.observerErrors++;
    }
  }

  private update(run: KernelRun) {
    this.runs.set(run.runId, run);
    for (const observe of this.observers) void this.notify(observe, run);
  }

  history(filter: { modelId?: string; status?: KernelRun['status'] } = {}) {
    return snapshot([...this.runs.values()].filter(run =>
      (filter.modelId === undefined || run.request.model.id === filter.modelId) &&
      (filter.status === undefined || run.status === filter.status)));
  }

  trace(runId?: string): TraceEvent[] {
    if (runId === undefined) return snapshot([...this.runs.values()].flatMap(events));
    const run = this.runs.get(runId);
    if (!run) throw new Error('Unknown Kernel run ' + runId);
    return snapshot(events(run));
  }

  clear() {
    for (const run of this.runs.values()) {
      if (!('finishedAt' in run)) throw new Error('Incomplete Kernel trace at run ' + run.runId);
    }
    this.runs.clear();
  }

  async run(request: KernelRunRequest): Promise<KernelRunResult> {
    const input = snapshot(request);
    KernelRunRequestSchema.parse(input);
    const run: Submission = {
      port: this.name, mode: this.mode, traceId: this.traceId, runId: String(++this.sequence),
      request: input, submittedAt: Date.now(),
    };
    if (!this.paused) return this.dispatch(run);
    return new Promise((resolve, reject) => {
      this.queue.set(run.runId, {
        start: () => resolve(this.dispatch(run)),
        cancel: message => {
          const exception = { name: 'KernelCancelled', message };
          this.update({ ...run, status: 'cancelled', exception, finishedAt: Date.now() });
          reject(Object.assign(new Error(message), { name: exception.name }));
        },
      });
      this.update({ ...run, status: 'held' });
    });
  }

  private async dispatch(run: Submission): Promise<KernelRunResult> {
    run.startedAt = Date.now();
    try {
      run.origin = this.port.originFor?.(run.request);
      this.update({ ...run, status: 'running' });
      const reply = await this.port.run(snapshot(run.request));
      const result = KernelRunResultStrictSchema.parse(snapshot(reply));
      this.update({ ...run, status: result.ok ? 'returned' : 'refused', result, finishedAt: Date.now() });
      return reply;
    } catch (error) {
      this.update({ ...run, status: 'threw', exception: exceptionDetails(error), finishedAt: Date.now() });
      throw error;
    }
  }
}
