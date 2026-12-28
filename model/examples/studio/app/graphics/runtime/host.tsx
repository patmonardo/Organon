'use client';

import { useState } from 'react';
import Link from 'next/link';
import { ArrowPathIcon, ServerStackIcon } from '@heroicons/react/24/outline';
import type { ApplicationStatus } from '@sdk/execution/application-host';
import { control } from '@/(host)/runtime/host/actions';
import { KernelMonitorButton } from '../monitor/console';
import { RuntimeNav } from '../runtime-nav';

type Reply = Awaited<ReturnType<typeof control>>;
type Resolution = NonNullable<Reply['result']>;
const panel = 'min-w-0 rounded-xl border border-slate-200 bg-white p-5';
const field = 'mt-1.5 block w-full rounded-lg border-slate-300 py-2 text-sm font-normal';
const link = 'font-medium text-cyan-800 hover:underline';
const code = 'mt-2 overflow-auto rounded-lg bg-slate-950 p-3 font-mono text-xs leading-5 text-slate-100';
const timestamp = (time: number) => new Date(time).toISOString().slice(11, 19);

function ResolutionView({ result }: { result: Resolution }) {
  const { candidates, matches, selection } = result;
  const outcome = !candidates.length ? 'Unknown name' : !matches.length ? 'No matching label'
    : matches.length === 1 ? 'Resolved' : 'Ambiguous';
  return <section aria-label="Resolution" className="space-y-4 text-sm">
    <div className="flex flex-wrap items-center justify-between gap-2 border-t border-slate-200 pt-4">
      <h3 className="font-semibold">BaseFrame · {candidates.length} of {result.size} Nodes</h3>
      <span className="text-xs text-slate-600">{result.source.mode} · {result.source.port}</span>
    </div>
    <ul className="space-y-2">
      {candidates.map(row => <li key={row.path} className="flex flex-wrap items-center gap-2 rounded-lg bg-slate-50 p-3">
        <span className="rounded bg-white px-2 py-1 text-xs font-semibold text-slate-700">{row.kind}</span>
        <code className="text-xs">{row.path}</code>
      </li>)}
    </ul>
    <div className={'rounded-lg p-4 ' + (matches.length === 1 ? 'bg-teal-50 text-teal-950' : 'bg-amber-50 text-amber-950')}>
      <h3 className="font-semibold">{selection ? 'MetaFrame · ' : ''}{outcome}</h3>
      {selection ? <>
        <p className="mt-1">{matches.length} of {candidates.length} selected with label <strong>{result.label}</strong>.</p>
        {matches.map(row => <p className="mt-2 font-mono" key={row.path}>
          {row.href ? <Link href={row.href} prefetch={false} className="underline underline-offset-4 hover:text-teal-700">
            {row.path} ↗
          </Link> : row.path}
        </p>)}
      </> : <p>No Node has this key. MetaFrame did not run.</p>}
    </div>
    <details><summary className={'cursor-pointer ' + link}>Inspect the Frame programs</summary>
      <pre className={code}>{result.gql}</pre>
      {selection && <pre className={code}>{selection.script}</pre>}
    </details>
  </section>;
}

export function HostInspector({ initial, method }: { initial: ApplicationStatus; method?: string }) {
  const [status, show] = useState(initial);
  const [key, setKey] = useState(method ?? 'baseframe.collect');
  const [label, setLabel] = useState(method ? 'Method' : 'Action');
  const [result, setResult] = useState<Resolution>();
  const [verification, setVerification] = useState<Reply['verification']>();
  const [error, fail] = useState('');
  const [pending, wait] = useState<string>();
  const busy = !!pending;
  const active = status.state === 'active';

  async function send(command: Parameters<typeof control>[0]) {
    wait(typeof command === 'string' ? command : 'resolve');
    fail('');
    if (typeof command === 'object') setResult(undefined);
    if (command === 'verify') setVerification(undefined);
    try {
      const reply = await control(command);
      show(reply.status);
      if (reply.error) fail(reply.error);
      const changed = reply.status.activatedAt !== status.activatedAt;
      if (changed || typeof command === 'object') setResult(reply.result);
      if (changed || command === 'verify') setVerification(reply.verification);
    } catch (cause) { fail(cause instanceof Error ? cause.message : 'Unable to reach Studio.'); }
    finally { wait(undefined); }
  }

  return <main className="mx-auto w-full min-w-0 max-w-6xl space-y-5 pb-12 text-slate-900 [overflow-wrap:anywhere]">
    <RuntimeNav active="host" local method={method} />
    <section className="rounded-2xl bg-linear-to-br from-[#10203e] via-[#133350] to-[#115368] p-5 text-white @3xl/studio:p-6">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-3">
          <ServerStackIcon className="size-8 text-teal-200"/>
          <div>
            <p className="text-xs font-semibold tracking-wider text-cyan-200 uppercase">Application Host</p>
            <h2 className="text-2xl font-semibold">{status.name}</h2>
          </div>
          <span role="status" className="rounded-full bg-white/10 px-3 py-1 text-sm font-medium capitalize">{status.state}</span>
        </div>
        <div className="flex gap-2">
          <button className="rounded-lg border border-white/30 p-2 hover:bg-white/10 disabled:opacity-50"
            disabled={busy} onClick={() => send('refresh')} aria-label="Refresh host status"><ArrowPathIcon className="size-5"/></button>
          <button className="rounded-lg bg-white px-4 py-2 text-sm font-semibold text-slate-900 hover:bg-cyan-50 disabled:opacity-60"
            disabled={busy || (!active && status.state !== 'inactive')} onClick={() => send(active ? 'deactivate' : 'activate')}>
            {active ? 'Deactivate' : 'Activate'}
          </button>
        </div>
      </div>
      <p className="mt-4 text-sm leading-6 text-cyan-50">The resolver reads Studio’s declarations on first use. Its copy stays in this server process until deactivation or restart.</p>
      <p className="mt-2 text-xs text-cyan-200">TypeScript · {status.running} {status.running === 1 ? 'request' : 'requests'} in progress{status.activatedAt && ' · Active since ' + timestamp(status.activatedAt) + ' UTC'}</p>
    </section>
    {error && <p role="alert" className="rounded-lg bg-rose-50 p-3 text-sm text-rose-800">{error}</p>}
    <div className="grid items-start gap-5 @4xl/studio:grid-cols-[1.6fr_1fr]">
      <div className="min-w-0 space-y-5">
        <section className={panel + ' space-y-4'}>
          <h2 className="text-lg font-semibold">Resolve a Directory name</h2>
          <p className="text-sm leading-6 text-slate-600">A Method and a Server Action can share a name. BaseFrame finds the candidates. MetaFrame selects the requested label.</p>
          <form onSubmit={e => { e.preventDefault(); void send({ key, label }); }}>
            <fieldset disabled={busy} className="grid min-w-0 items-end gap-3 @xl/studio:grid-cols-[1fr_8rem_auto]">
              <label className="min-w-0 text-sm font-medium">Directory key
                <input className={field + ' font-mono'} value={key} required maxLength={160} spellCheck={false}
                  onChange={e => { setKey(e.target.value); setResult(undefined); }} />
              </label>
              <label className="text-sm font-medium">Node label
                <select className={field} value={label} onChange={e => { setLabel(e.target.value); setResult(undefined); }}>
                  {['Action', 'Method', 'Widget', 'Plugin', 'Directory', 'Application', 'Component', 'MVC'].map(n => <option key={n}>{n}</option>)}
                </select>
              </label>
              <button disabled={!key.trim()} className="rounded-lg bg-blue-700 px-4 py-2.5 text-sm font-semibold text-white hover:bg-blue-800 disabled:opacity-60">Resolve</button>
            </fieldset>
          </form>
          {pending === 'resolve' ? <p role="status" className="text-sm text-slate-600">Waiting for the host. Check Monitor if paused.</p>
            : result ? <ResolutionView result={result} />
            : <p className="text-sm text-slate-600">Resolve activates the Directory and looks up the name without invoking the target.</p>}
          <div className="flex flex-wrap items-center justify-between gap-3 border-t border-slate-200 pt-4 text-sm text-cyan-800">
            <KernelMonitorButton/>
            <Link prefetch={false} className={link} href="/runtime/map?topic=apphost">Trace services →</Link>
          </div>
        </section>
        <section className={panel + ' space-y-3 text-sm'}>
          <header className="flex flex-wrap items-center justify-between gap-3">
            <h2 className="text-lg font-semibold">Directory Dataset</h2>
            <button type="button" disabled={busy} onClick={() => send('verify')}
              className="rounded-lg border border-slate-300 px-3 py-2 font-medium hover:bg-slate-50 disabled:opacity-60">
              {pending === 'verify' ? 'Verifying…' : 'Verify Directory'}
            </button>
          </header>
          <p className="leading-6 text-slate-600">Check every Link against its declaration. Studio runs the native Dataset executable separately from the Monitor wire.</p>
          {verification && <p role="status" className={'rounded-lg p-3 ' +
            (verification.agreed === verification.links ? 'bg-teal-50 text-teal-950' : 'bg-amber-50 text-amber-950')}>
            {verification.nodes} Nodes · {verification.agreed} of {verification.links} Links agree
          </p>}
          <Link prefetch={false} className={link + ' inline-block'} href="/catalog?view=dataset">Inspect Dataset in Catalog →</Link>
        </section>
      </div>
      <aside className={panel + ' space-y-4'}>
        <header className="flex items-center justify-between gap-2">
          <h2 className="text-lg font-semibold">Host activity</h2>
          <span className="text-xs text-slate-500">UTC · latest first</span>
        </header>
        {status.events.length ? <ol className="max-h-72 divide-y divide-slate-100 overflow-auto text-sm">
          {status.events.map((event, i) => <li key={i} className="flex flex-wrap items-center gap-2 py-2">
            <time className="font-mono text-xs text-slate-500">{timestamp(event.time)}</time>
            <span>{event.action}</span>
            <span className={'ml-auto text-xs ' + (event.outcome === 'failed' ? 'text-rose-700' :
              event.outcome === 'completed' ? 'text-teal-700' : 'text-slate-500')}>{event.outcome}</span>
          </li>)}
        </ol> : <p className="text-sm text-slate-600">Registered. No activity in this process yet.</p>}
        <p className="border-t border-slate-200 pt-3 text-xs leading-5 text-slate-600">Refresh for activity from other tabs. Connect Monitor before resolving to inspect each Kernel call.</p>
        <div className="flex flex-wrap gap-x-5 gap-y-2 text-sm">
          <Link prefetch={false} className={link} href="/runtime/source?file=model/src/execution/application-directory.ts">App source →</Link>
          <Link prefetch={false} className={link} href="/runtime/source?file=model/src/execution/application-host.ts">Host source →</Link>
        </div>
      </aside>
    </div>
  </main>;
}
