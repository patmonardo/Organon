import { z } from 'zod';
import { KernelRunResultStrictSchema, TraceEventSchema } from './invariants';
import { KernelRunRequestSchema, type KernelPort, type KernelRunRequest, type KernelRunResult } from './kernel-port';
import { KERNEL_TRACE_KINDS, kernelRunToTraceEvents } from './kernel-trace';
import type { TraceEvent } from './trace';

// Snapshot the TSJSON value. Optional object keys behave as on the wire.
// Sort object keys for comparison only. Array order matters for Programs.
function snapshot<T>(value: T): T {
  return JSON.parse(JSON.stringify(value, (_key, item) => {
    if (typeof item === 'function' || typeof item === 'symbol' ||
        (typeof item === 'number' && !Number.isFinite(item))) {
      throw new TypeError('Expected a TSJSON value');
    }
    return item;
  }));
}

function key(request: KernelRunRequest) {
  return JSON.stringify(request, (_key, item) =>
    item && typeof item === 'object' && !Array.isArray(item)
      ? Object.fromEntries(Object.keys(item).sort().map(k => [k, item[k]]))
      : item);
}

export function mockKernel(
  respond: (request: KernelRunRequest) => KernelRunResult | Promise<KernelRunResult>,
): KernelPort {
  return {
    name: 'mock', mode: 'mock',
    async run(request) {
      const result = await respond(snapshot(request));
      return KernelRunResultStrictSchema.parse(snapshot(result));
    },
  };
}

// Recording is opt-in. Traces include full payloads and stay in memory until
// a caller explicitly saves them. Keep submission order across async answers.
export function recordKernel(port: KernelPort) {
  const runs: (TraceEvent[] | undefined)[] = [];
  const mode = port.mode ?? 'unknown';
  return {
    name: port.name, mode,
    async run(request: KernelRunRequest) {
      const input = snapshot(request);
      const index = runs.push(undefined) - 1;
      const result = await port.run(request);
      const output = KernelRunResultStrictSchema.parse(snapshot(result));
      runs[index] = kernelRunToTraceEvents(input, output, {
        runId: String(index + 1), meta: { port: port.name, mode },
      });
      return result;
    },
    trace() {
      if (runs.includes(undefined)) throw new Error('Incomplete Kernel trace');
      return snapshot(runs.flatMap(pair => pair ?? []));
    },
  };
}

const exchange = z.object({ request: KernelRunRequestSchema, result: KernelRunResultStrictSchema });

// Replay never falls through to a live adapter. A mismatch leaves the cursor in place.
export function replayKernel(trace: unknown) {
  const events = z.array(TraceEventSchema).parse(snapshot(trace));
  const calls: { key: string; result: KernelRunResult }[] = [];
  for (let i = 0; i < events.length; i += 2) {
    const start = events[i];
    const end = events[i + 1];
    if (start.kind !== KERNEL_TRACE_KINDS.request || end?.kind !== KERNEL_TRACE_KINDS.result) {
      throw new Error('Expected paired Kernel request and result events');
    }
    const request = KernelRunRequestSchema.parse(start.payload);
    const pair = exchange.parse(end.payload);
    if (key(request) !== key(pair.request) ||
        start.meta?.factStore?.ids?.[0] !== end.meta?.factStore?.ids?.[0]) {
      throw new Error('Inconsistent Kernel trace pair');
    }
    calls.push({ key: key(request), result: pair.result });
  }
  let index = 0;
  return {
    name: 'replay', mode: 'replay' as const,
    async run(request: KernelRunRequest) {
      const next = calls[index];
      if (!next) throw new Error('Kernel replay exhausted');
      if (key(snapshot(request)) !== next.key) {
        throw new Error(`Kernel replay mismatch at request ${index + 1} (${request.model.id})`);
      }
      index++;
      return next.result;
    },
    get remaining() { return calls.length - index; },
  };
}
