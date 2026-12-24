import Link from 'next/link';
import { H1 } from '@/runtime/ui';
import type { load } from '@/model/monitor';
import { examples } from '@/data/pinakes/methods';
import { MonitorConsole } from './panel';

export default function Monitor({ model }: { model: ReturnType<typeof load>; route: string }) {
  return <main className="mx-auto w-full max-w-6xl space-y-6">
    <header className="space-y-2">
      <H1 className="text-3xl font-semibold">Monitor</H1>
      <p className="text-sm leading-6 text-slate-600">
        Inspect Kernel requests across Studio. Pause new calls before dispatch, step through a workflow or replay a recorded response.
        {' '}<Link href="/runtime" className="text-blue-700 underline">View installed runtime modules</Link>
      </p>
    </header>
    {model.local ? <div className="overflow-hidden rounded-xl border border-slate-200"><MonitorConsole key={model.method} examples={examples} method={model.method} /></div>
      : <p>Open Studio on localhost to monitor Kernel requests.</p>}
  </main>;
}
