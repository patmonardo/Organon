import Link from 'next/link';
import { SignalIcon } from '@heroicons/react/24/outline';
import { H1 } from '@/runtime/ui';
import type { MonitorData } from '@/model/monitor';
import { examples, methods } from '@/data/directory/methods';
import { MonitorConsole } from './panel';

const targets = methods.filter(m => m.contracts.length).map(({ id, contracts }) =>
  ({ id, models: contracts.map(c => c.model) }));

export default function Monitor({ model }: { model: MonitorData; route: string }) {
  return <main className="mx-auto w-full max-w-6xl space-y-5">
    <header className="flex flex-wrap items-center justify-between gap-4">
      <div className="flex items-center gap-4">
        <span className="rounded-2xl bg-slate-950 p-3 text-teal-300"><SignalIcon className="size-8"/></span>
        <div>
          <p className="text-xs font-bold uppercase tracking-widest text-teal-800">Organon Studio</p>
          <H1 className="mt-1 text-3xl font-semibold">Monitor</H1>
        </div>
      </div>
      <div className="flex gap-5 text-sm font-semibold text-blue-700">
        <Link href="/catalog?view=studio&section=widgets" className="hover:underline">Catalog Widgets →</Link>
        <Link href="/runtime" className="hover:underline">Runtime →</Link>
      </div>
    </header>
    {model.local ? <div className="overflow-hidden rounded-2xl border border-slate-200 bg-white shadow-sm">
      <MonitorConsole key={model.watch ?? model.method} examples={examples} method={model.method} targets={targets} watch={model.watch} />
    </div> : <p>Open Studio on localhost to monitor Kernel requests.</p>}
  </main>;
}
