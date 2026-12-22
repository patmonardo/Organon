import { z } from 'zod';
import { KernelRunResultStrictSchema, TraceEventSchema } from './invariants';
import { KernelRunRequestSchema, type KernelPort, type KernelRunRequest, type KernelRunResult } from './kernel-port';
import { KERNEL_TRACE_KINDS } from './kernel-trace';
import { KERNEL_EXCEPTION, KernelMonitor, snapshot, type KernelSource } from './kernel-monitor';

export { KernelMonitor, type KernelRun, type KernelSource } from './kernel-monitor';

// JSON object order is immaterial. Array order, including Form patterns, is significant.
function key(value: unknown) {
  return JSON.stringify(value, (_key, item) =>
    item && typeof item === 'object' && !Array.isArray(item)
      ? Object.fromEntries(Object.keys(item).sort().map(k => [k, item[k]]))
      : item);
}

export function mockKernel(
  respond: (request: KernelRunRequest) => KernelRunResult | Promise<KernelRunResult>,
  name = 'mock',
): KernelPort {
  return {
    name, mode: 'mock',
    async run(request) {
      const result = await respond(snapshot(request));
      return KernelRunResultStrictSchema.parse(snapshot(result));
    },
  };
}

// Keep the original recording entry point. Monitoring is always opt-in.
export function recordKernel(port: KernelPort) {
  return new KernelMonitor(port);
}

const exchange = z.object({ request: KernelRunRequestSchema, result: KernelRunResultStrictSchema });
const failure = z.object({
  request: KernelRunRequestSchema,
  exception: z.object({ name: z.string(), message: z.string() }),
});
const source = z.object({
  port: z.string(), mode: z.enum(['mock', 'live', 'replay', 'unknown']),
  runId: z.string(), traceId: z.string().optional(),
});
type ReplayCall = {
  key: string;
  origin?: KernelSource;
  response: z.infer<typeof exchange> | z.infer<typeof failure>;
};

// Replay never falls through to a live adapter. A mismatch leaves the cursor in place.
export function replayKernel(trace: unknown) {
  const events = z.array(TraceEventSchema).parse(snapshot(trace));
  const calls: ReplayCall[] = [];
  for (let i = 0; i < events.length; i += 2) {
    const start = events[i];
    const end = events[i + 1];
    const failed = end?.kind === KERNEL_EXCEPTION;
    if (start.kind !== KERNEL_TRACE_KINDS.request || (!failed && end?.kind !== KERNEL_TRACE_KINDS.result)) {
      throw new Error('Expected paired Kernel request and result events');
    }
    const request = KernelRunRequestSchema.parse(start.payload);
    const pair = failed ? failure.parse(end.payload) : exchange.parse(end.payload);
    const id = start.meta?.factStore?.ids?.[0];
    if (key(request) !== key(pair.request) ||
        start.meta?.traceId !== end.meta?.traceId || start.meta?.runId !== end.meta?.runId ||
        start.meta?.port !== end.meta?.port || start.meta?.mode !== end.meta?.mode ||
        key(start.meta?.origin) !== key(end.meta?.origin) ||
        (start.meta?.origin !== undefined && start.meta.mode !== 'replay') ||
        (start.meta?.runId !== undefined && start.meta.runId !== id) ||
        id !== end.meta?.factStore?.ids?.[0]) {
      throw new Error('Inconsistent Kernel trace pair');
    }
    // Older request/result pairs carried the run id only in factStore.
    const meta = start.meta;
    const original = meta?.origin ?? (meta?.port !== undefined && id !== undefined ? {
      port: meta.port, mode: meta.mode ?? 'unknown', traceId: meta.traceId, runId: id,
    } : undefined);
    calls.push({ key: key(request), response: pair, origin: source.optional().parse(original) });
  }
  let index = 0;
  return {
    name: 'replay', mode: 'replay' as const,
    originFor(request: KernelRunRequest) {
      const next = calls[index];
      return next && next.key === key(request) && next.origin ? { ...next.origin } : undefined;
    },
    async run(request: KernelRunRequest) {
      const next = calls[index];
      if (!next) throw new Error('Kernel replay exhausted');
      if (key(snapshot(request)) !== next.key) {
        throw new Error(`Kernel replay mismatch at request ${index + 1} (${request.model.id})`);
      }
      index++;
      if ('exception' in next.response) {
        const { name, message } = next.response.exception;
        throw Object.assign(new Error(message), { name });
      }
      return next.response.result;
    },
    get remaining() { return calls.length - index; },
  };
}
