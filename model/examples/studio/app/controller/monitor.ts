import { NextRequest, NextResponse } from 'next/server';
import { activeMonitor, connectMonitor, localHost, sessionCookie } from '@/server/monitor';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { frameExample } from '@/data/directory/methods';
import { inspectorReads } from '@/api.generated';
import { studioApi } from '@/server/plugin-api';
import { MonitorModel } from '@/model/monitor';
import { MonitorView } from '@/view/monitor';

const headers = { 'Cache-Control': 'private, no-store' };

function allowed(request: NextRequest) {
  const host = request.headers.get('host');
  const origin = request.headers.get('origin');
  const site = request.headers.get('sec-fetch-site');
  return localHost(host) && (!site || site === 'same-origin') &&
    (origin === request.nextUrl.protocol + '//' + host || (!origin && request.method === 'GET'));
}

function failure(message: string, status = 400) {
  return NextResponse.json({ message }, { status, headers });
}

export class MonitorController {
  static display(request: PluginRequest) {
    const view = new MonitorView(MonitorModel.load(request));
    return view.display();
  }

  static stream(request: NextRequest) {
    if (!allowed(request)) return failure('Open Studio locally.', 403);
    const cookie = request.cookies.get(sessionCookie)?.value;
    const key = request.nextUrl.searchParams.get('run');
    if (key !== null) {
      const detail = activeMonitor(cookie)?.detail(key);
      return detail ? NextResponse.json(detail, { headers }) : failure('Run no longer available.', 404);
    }
    if (!request.headers.get('accept')?.includes('text/event-stream')) return failure('Expected an event stream.');

    const encoder = new TextEncoder();
    let close: () => void;
    const wire = connectMonitor(cookie, () => send());
    let send: () => void;
    const stream = new ReadableStream({
      start(controller) {
        let ended = false;
        function write(text: string) {
          if (ended) return;
          try { controller.enqueue(encoder.encode(text)); } catch { close(); }
        }
        const timer = setInterval(() => write(': connected\n\n'), 15_000);
        close = () => {
          if (ended) return;
          ended = true;
          clearInterval(timer);
          request.signal.removeEventListener('abort', close);
          wire.close();
          try { controller.close(); } catch { /* already cancelled */ }
        };
        send = () => write('data: ' + JSON.stringify(wire.session.state()) + '\n\n');
        if (request.signal.aborted) return close();
        request.signal.addEventListener('abort', close);
        send();
      },
      cancel() { close(); },
    });
    const response = new NextResponse(stream, {
      headers: { ...headers, 'Content-Type': 'text/event-stream', 'X-Accel-Buffering': 'no', 'Content-Encoding': 'identity' },
    });
    response.cookies.set(sessionCookie, wire.id, { httpOnly: true, sameSite: 'strict', path: '/' });
    return response;
  }

  static async control(request: NextRequest) {
    if (!allowed(request)) return failure('Only Studio can control this monitor.', 403);
    const session = activeMonitor(request.cookies.get(sessionCookie)?.value);
    if (!session) return failure('Reconnect the monitor.', 409);
    if (request.headers.get('content-type') !== 'application/json') return failure('Expected JSON.');
    const body = await request.json().catch(() => null);
    if (typeof body?.command !== 'string' || (body.key !== undefined && typeof body.key !== 'string')) {
      return failure('Invalid control.');
    }
    try {
      if (body.command === 'watch' && typeof body.key !== 'string') return failure('Choose a watch target.');
      if (body.command === 'example') {
        const example = frameExample(body.key);
        if (!example) return failure('Choose an installed Frame collector.');
        const { watch } = session.state();
        if (watch && watch !== body.key) return failure('Choose a Frame example covered by the Kernel watch.', 409);
        const api = studioApi({ host: request.headers.get('host'), monitor: session });
        const collect = inspectorReads(api).get(body.key);
        if (!collect) return failure('Example unavailable.');
        // The example has a separate pending button. Pause and Step remain
        // available while the ordinary Plugin API checks the Kernel reply.
        await collect(example);
        return new Response(null, { status: 204, headers });
      }
      // A held call must leave the controls usable. The stream reports completion
      // and any exception from dispatch, including a cancelled call or replay.
      const pending = session.control(body.command, body.key);
      if (pending) void pending.catch(() => {});
      return new Response(null, { status: 202, headers });
    } catch (error) {
      return failure(error instanceof Error ? error.message : 'Control failed.', 409);
    }
  }
}
