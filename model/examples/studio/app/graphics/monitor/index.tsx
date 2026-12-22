import Link from 'next/link';
import { H1 } from '@/runtime/ui';
import type { load } from '@/model/monitor';
import { MonitorConsole } from './panel';

export default function Monitor({ model }: { model: ReturnType<typeof load>; route: string }) {
  return <main className="mx-auto w-full max-w-6xl space-y-6">
    <header className="space-y-2">
      <H1 className="text-3xl font-semibold">Logic Monitor</H1>
      <p className="text-sm leading-6 text-slate-600">
        Follow <Link href="/metaframe" prefetch={false} className="text-blue-700 underline">MetaFrame</Link>,{' '}
        <Link href="/baseframe" prefetch={false} className="text-blue-700 underline">BaseFrame</Link>,{' '}
        <Link href="/dataframe" prefetch={false} className="text-blue-700 underline">DataFrame</Link>,{' '}<Link href="/catalog" prefetch={false} className="text-blue-700 underline">Form Catalog</Link> and{' '}
        <Link href="/shell" prefetch={false} className="text-blue-700 underline">Shell</Link> requests across Studio.
        Pause holds new calls before dispatch.
      </p>
    </header>
    {model.local ? <div className="overflow-hidden rounded-xl border border-slate-200"><MonitorConsole /></div>
      : <p>Open Studio on localhost to monitor Kernel requests.</p>}
  </main>;
}
