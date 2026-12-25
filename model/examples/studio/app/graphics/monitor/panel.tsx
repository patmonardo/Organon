'use client';

import Link from 'next/link';
import { usePathname } from 'next/navigation';
import { createContext, useContext, useEffect, useReducer, useRef, useState, type ReactNode } from 'react';
import {
  ArrowsPointingOutIcon, ChevronRightIcon, ForwardIcon, PauseIcon, PlayIcon,
  SignalIcon, TrashIcon, XMarkIcon,
} from '@heroicons/react/24/outline';
import { methodHref } from '@/data/pinakes/entries';
import type { StudioMonitor, WireCommand, WireState } from '@/server/monitor';
import { widgetActivity } from '@/data/monitor/widget-activity';
import { WidgetRecorder, WidgetTimeline } from './widgets';

const Console = createContext<{ content: ReactNode; studio: boolean; connected: boolean; collect: (id: string) => Promise<void> } | null>(null);

export function MonitorConsole({ examples, method }: { examples: { id: string; title: string }[]; method?: string }) {
  const wire = useContext(Console);
  const [id, choose] = useState(examples.find(e => e.id === method)?.id ?? 'baseframe.collect');
  const [pending, setPending] = useState(false);
  if (!wire) return null;
  return <>
    {!wire.studio && <section aria-label="Pinakes examples" className="space-y-2 border-b border-slate-200 bg-blue-50 p-4 text-sm">
      <div className="flex flex-wrap items-center gap-3">
        <h2 className="font-semibold">Pinakes · DirectCollect</h2>
        <select aria-label="Frame example" value={id} disabled={pending} onChange={e => choose(e.target.value)}
          className="rounded-lg border-slate-300 py-1.5 text-sm">
          {examples.map(e => <option value={e.id} key={e.id}>{e.title}</option>)}
        </select>
        <button disabled={!wire.connected || pending} onClick={async () => {
          setPending(true);
          try { await wire.collect(id); } finally { setPending(false); }
        }} className="rounded-lg bg-blue-700 px-3 py-2 font-semibold text-white hover:bg-blue-800 disabled:opacity-50">
          {pending ? 'Awaiting Kernel…' : 'Collect example'}
        </button>
        <Link className="font-medium text-blue-700 hover:underline" href={methodHref(id)}>Catalog input →</Link>
      </div>
      <p className="leading-6 text-slate-700">This runs the installed example for <code>{id}</code>. To inspect it before dispatch,
        choose <strong>Pause</strong>, then <strong>Collect example</strong>. Use <strong>Step</strong> to release one request.</p>
    </section>}
    {wire.content}
  </>;
}

type Detail = NonNullable<ReturnType<StudioMonitor['detail']>>;
const button = 'inline-flex items-center justify-center gap-1.5 rounded-md border border-slate-300 bg-white px-2.5 py-2 text-xs font-semibold text-slate-700 hover:bg-slate-100 disabled:cursor-not-allowed disabled:opacity-40';
const colors = {
  held: 'bg-amber-100 text-amber-900', running: 'bg-blue-100 text-blue-800',
  returned: 'bg-teal-100 text-teal-900', refused: 'bg-rose-100 text-rose-900',
  threw: 'bg-rose-100 text-rose-900', cancelled: 'bg-slate-100 text-slate-600',
};

function time(ms: number) {
  return new Date(ms).toLocaleTimeString('en-GB', { hour12: false });
}

const storageKey = 'studio.monitor';
export function MonitorPanel({ children, route }: { children: ReactNode; route?: string }) {
  const path = usePathname();
  if (!route) return children;
  return <Wire route={route} full={path === route}>{children}</Wire>;
}

function Wire({ children, route, full }: { children: ReactNode; route: string; full: boolean }) {
  const endpoint = route + '/wire';
  const [open, setOpen] = useState(false);
  const [enabled, setEnabled] = useState(false);
  const [connected, setConnected] = useState(false);
  const [state, setState] = useState<WireState>();
  const [selection, select] = useState('');
  const [tab, setTab] = useState<'Request' | 'Response' | 'Trace'>('Request');
  const [detail, setDetail] = useState<Detail>();
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const [studio, showStudio] = useState(false);
  const [events, record] = useReducer(widgetActivity, []);
  const [activity, selectActivity] = useState('');
  const [capture, setCapture] = useState<boolean>();
  const recording = capture ?? enabled;
  const trigger = useRef<HTMLButtonElement>(null);
  const close = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    const saved = sessionStorage.getItem(storageKey);
    setEnabled(Boolean(saved));
    setOpen(saved === 'open');
  }, []);
  useEffect(() => {
    if (full) {
      setOpen(true);
      setEnabled(true);
      const query = new URLSearchParams(window.location.search);
      if (query.has('method')) showStudio(false);
      else if (query.get('view') === 'studio') showStudio(true);
    }
  }, [full]);
  useEffect(() => {
    if (!enabled) return;
    sessionStorage.setItem(storageKey, open ? 'open' : 'minimized');
  }, [open, enabled]);

  useEffect(() => {
    if (!enabled) return;
    const stream = new EventSource(endpoint);
    stream.onmessage = event => {
      setState(JSON.parse(event.data));
      setConnected(true);
      setError('');
    };
    stream.onerror = () => {
      setConnected(false);
      setError(stream.readyState === EventSource.CLOSED ? 'Wire unavailable. Open Studio locally.' : 'Reconnecting…');
    };
    return () => stream.close();
  }, [enabled, endpoint]);

  const calls = state?.calls ?? [];
  const current = calls.find(c => c.key === selection) ?? calls.at(-1);
  const key = current?.key;
  const status = current?.status;
  const held = calls.filter(c => c.status === 'held').length;
  const visible = open || full;

  useEffect(() => {
    setDetail(undefined);
    if (!key || !visible || !connected || studio) return;
    const controller = new AbortController();
    fetch(endpoint + '?run=' + encodeURIComponent(key), { cache: 'no-store', signal: controller.signal })
      .then(async response => {
        if (!response.ok) throw new Error('Run no longer available.');
        const data = await response.json();
        if (!controller.signal.aborted) setDetail(data);
      })
      .catch(err => { if (!controller.signal.aborted) setError(err.message); });
    return () => controller.abort();
  }, [key, status, visible, connected, endpoint, studio]);

  function minimize() {
    setOpen(false);
    requestAnimationFrame(() => trigger.current?.focus());
  }
  useEffect(() => {
    if (!open || full) return;
    close.current?.focus();
    function escape(event: KeyboardEvent) {
      if (event.key === 'Escape' && !document.querySelector('dialog[open]')) minimize();
    }
    window.addEventListener('keydown', escape);
    return () => window.removeEventListener('keydown', escape);
  }, [open, full]);

  async function control(command: WireCommand | 'example', method?: string) {
    if (command !== 'example') setBusy(true);
    setError('');
    if (command === 'mock' || command === 'catalog' || command === 'replay' || command === 'example') select('');
    try {
      const response = await fetch(endpoint, {
        method: 'POST', headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ command, key: method ?? key }),
      });
      if (!response.ok) throw new Error((await response.json()).message);
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Unable to send control.');
    } finally { if (command !== 'example') setBusy(false); }
  }

  const disabled = !connected || busy;
  const paused = state?.paused;
  const run = detail && detail.run.traceId + '/' + detail.run.runId === key &&
    detail.run.status === status ? detail.run : undefined;
  const observation = run && detail?.observation;
  const payload = tab === 'Request' ? run?.request : tab === 'Trace' ? run && detail?.trace
    : run && 'result' in run ? run.result : run && 'exception' in run ? run.exception : undefined;
  const indicator = <span className={'size-2 shrink-0 rounded-full ' +
    (!connected ? 'bg-slate-400' : paused ? 'bg-amber-400' : 'bg-teal-400')} />;
  const kernel = <div className="min-w-0 text-sm text-slate-900">
    <div className="flex flex-wrap items-center justify-between gap-2 bg-slate-950 px-4 py-3 text-white">
      <div>
        <p className="flex items-center gap-2 text-xs font-semibold uppercase tracking-widest text-teal-200">
          {indicator}Live Wire · {!connected ? 'Offline' : paused ? 'Paused' : 'Connected'}
        </p>
        <p className="mt-1 text-xs text-slate-300">{current?.model.startsWith('gds.collections.') ? 'Collections'
          : current?.model.startsWith('gds.algorithms.') ? 'Algorithms' : state?.formMode ?? 'No active mode'} · {held} held</p>
      </div>
      <div className="flex gap-1.5">
        <button className={button} disabled={disabled} onClick={() => control(paused ? 'resume' : 'pause')}>
          {paused ? <PlayIcon className="size-4" /> : <PauseIcon className="size-4" />}{paused ? 'Resume' : 'Pause'}
        </button>
        <button className={button} disabled={disabled || !held} onClick={() => control('step')}>
          <ForwardIcon className="size-4" />Step
        </button>
      </div>
    </div>
    <div className="space-y-2 border-b border-slate-200 bg-slate-50 p-4">
      <div className="flex flex-wrap gap-2">
        <button className={button} disabled={disabled} onClick={() => control('mock')}>Mock preview</button>
        <button className={button} disabled={disabled || !state?.live} onClick={() => control('catalog')}>Live catalog</button>
        <button className={button + ' ml-auto'} disabled={disabled || !calls.length || calls.some(c => !c.finishedAt)}
          onClick={() => control('clear')}><TrashIcon className="size-4" />Clear</button>
      </div>
      {connected && !state?.live && <p className="text-xs text-slate-600">No Application Server configured. Design and Operations use the local Kernel CLI.</p>}
      <button className="text-xs font-medium text-slate-600 underline underline-offset-2"
        onClick={() => {
          if (enabled) {
            sessionStorage.removeItem(storageKey);
            setConnected(false);
            setState(undefined);
            select('');
            setError('');
          }
          setEnabled(!enabled);
        }}>{enabled ? 'Disconnect wire' : 'Connect wire'}</button>
      {error && <p className="text-sm text-rose-700" role="alert">{error}</p>}
    </div>
    <div className={full ? 'grid min-w-0 xl:grid-cols-[22rem_minmax(0,1fr)]' : ''}>
      <section aria-label="Kernel requests" className="min-w-0 border-b border-slate-200">
        <div className="flex items-center justify-between px-4 py-3">
          <h3 className="font-semibold">Requests <span className="font-mono text-slate-500">{calls.length}</span></h3>
          <button disabled={!selection} onClick={() => select('')} className="text-xs font-semibold text-blue-700 disabled:text-slate-500">
            {selection ? 'Follow latest' : 'Following latest'}
          </button>
        </div>
        <div className={'overflow-y-auto overscroll-contain ' + (full ? 'max-h-80 xl:max-h-[60dvh]' : 'max-h-56')}>
          {!calls.length && <p className="px-4 pb-5 leading-6 text-slate-600">Try Pause, then Mock preview. Inspect the held request before you step it.</p>}
          {[...calls].reverse().map(call => <button key={call.key} aria-pressed={call.key === key}
            onClick={() => select(call.key)} className="flex w-full items-center gap-2 border-l-2 border-transparent px-4 py-2.5 text-left hover:bg-slate-50 aria-pressed:border-blue-600 aria-pressed:bg-blue-50">
            <span className="min-w-0 flex-1">
              <span className="block break-all font-mono text-xs font-semibold">{call.model}</span>
              <span className="mt-1 block text-xs text-slate-600">{time(call.submittedAt)} · {call.mode}
                {call.origin && ' from ' + call.origin.mode}
                {call.finishedAt && call.startedAt ? ' · ' + (call.finishedAt - call.startedAt) + ' ms' : ''}
              </span>
            </span>
            <span className={'rounded px-2 py-1 text-xs font-medium ' + colors[call.status]}>{call.status}</span>
            <ChevronRightIcon className="size-3.5 text-slate-400" />
          </button>)}
        </div>
      </section>
      {current && <section className="min-w-0 space-y-3 p-4 xl:border-l xl:border-slate-200" aria-label="Selected request">
        <div className="flex items-center justify-between gap-2">
          <p className="min-w-0 break-words font-semibold">{current.port}{current.mode !== current.port && ' · ' + current.mode}</p>
          {status === 'held' && <button className={button} disabled={disabled} onClick={() => control('cancel')}>Cancel</button>}
          {(status === 'returned' || status === 'refused') &&
            <button className={button} disabled={disabled} onClick={() => control('replay')}>Replay</button>}
        </div>
        <div className="flex flex-wrap gap-4 text-xs font-semibold text-blue-700">
          <a target="_blank" rel="noopener" className="hover:underline"
            href={'/runtime/map?model=' + encodeURIComponent(current.model)}>Browse code ↗</a>
          {current.activityId && events.some(e => e.id === current.activityId) &&
            <button className="hover:underline" onClick={() => {
              selectActivity(current.activityId!);
              showStudio(true);
            }}>Back to Widget action →</button>}
        </div>
        {observation && <div className="space-y-2 rounded-lg bg-slate-50 p-3 text-xs [overflow-wrap:anywhere]">
          <div className="flex flex-wrap gap-2">
            <span className="font-semibold">Related Pinakes methods</span>
            {observation.methods.map(id => <Link key={id} className="font-mono text-blue-700 hover:underline" href={methodHref(id)}>{id}</Link>)}
          </div>
          {!!observation.facts.length && <dl className="grid grid-cols-[auto_1fr] gap-x-3 gap-y-1.5">
            {observation.facts.map(([label, value]) => <div className="contents" key={label}>
              <dt className="text-slate-600">{label}</dt><dd className="font-medium">{value}</dd>
            </div>)}
          </dl>}
          {observation.gql && <details><summary className="cursor-pointer font-semibold text-blue-700">Submitted program as GQL</summary>
            <pre className="mt-2 overflow-auto whitespace-pre-wrap break-all font-mono leading-5">{observation.gql}</pre>
          </details>}
        </div>}
        {current.origin && <p className="text-xs text-slate-600">Recorded from {current.origin.port} · {current.origin.mode} · trace {current.origin.traceId?.slice(0, 8)}</p>}
        <div className="flex gap-4 border-b border-slate-200">
          {(['Request', 'Response', 'Trace'] as const).map(name =>
            <button key={name} aria-pressed={tab === name} onClick={() => setTab(name)}
              className="border-b-2 border-transparent pb-2 text-xs font-semibold aria-pressed:border-blue-600 aria-pressed:text-blue-700">{name}</button>)}
        </div>
        {payload ? <pre className={'overflow-auto overscroll-contain whitespace-pre-wrap break-all rounded-lg bg-slate-950 p-4 font-mono text-xs leading-5 text-slate-100 ' +
          (full ? 'max-h-[55dvh]' : 'max-h-[40dvh]')}>{JSON.stringify(payload, null, 2)}</pre>
          : <p className="text-slate-600">{!connected ? 'Wire disconnected.' : !run ? 'Loading…' : 'Waiting for completion.'}</p>}
      </section>}
    </div>
  </div>;

  const scope = 'flex-1 rounded-md px-3 py-2 text-sm font-semibold text-slate-600 hover:bg-white aria-pressed:bg-white aria-pressed:text-blue-800 aria-pressed:shadow-sm';
  const content = <>
    <div role="group" aria-label="Monitor views" className="flex gap-1 bg-slate-100 p-1.5">
      <button className={scope} aria-pressed={studio} onClick={() => showStudio(true)}>Studio · {events.length}</button>
      <button className={scope} aria-pressed={!studio} onClick={() => showStudio(false)}>
        Kernel · {held ? held + ' held' : paused ? 'Paused' : calls.length}
      </button>
    </div>
    {studio ? <WidgetTimeline events={events} calls={calls} full={full} selected={activity} select={selectActivity}
      recording={recording} toggle={() => setCapture(!recording)}
      clear={() => { record({ type: 'clear' }); selectActivity(''); }}
      inspect={id => { select(id); setTab('Request'); showStudio(false); }} /> : kernel}
  </>;
  return <Console.Provider value={{ content, studio, connected: connected && !busy, collect: id => control('example', id) }}>
    <WidgetRecorder.Provider value={recording ? record : null}>{children}</WidgetRecorder.Provider>
    {!full && <button ref={trigger} aria-expanded={open} aria-controls="logic-monitor" hidden={open}
      onClick={() => { setEnabled(true); setOpen(true); }}
      className="fixed bottom-5 right-5 z-40 flex items-center gap-2 rounded-full bg-slate-950 px-4 py-3 text-sm font-semibold text-white shadow-lg hover:bg-slate-800">
      {indicator}<SignalIcon className="size-4" />Monitor{held ? ' · ' + held + ' held' : paused ? ' · Paused' : ''}
    </button>}
    {!full && open && <aside id="logic-monitor" aria-label="Monitor"
      className="fixed inset-y-0 right-0 z-40 w-full max-w-md shrink-0 overflow-y-auto overscroll-contain border-l border-slate-200 bg-white shadow-xl xl:sticky xl:top-0 xl:h-dvh xl:w-[26rem] xl:shadow-none">
      <header className="sticky top-0 z-10 flex items-center justify-between border-b border-slate-200 bg-white px-4 py-3">
        <h2 className="flex items-center gap-2 font-bold"><SignalIcon className="size-5 text-blue-700" />Monitor</h2>
        <div className="flex gap-2">
          <Link href={route} aria-label="Expand Monitor" className={button}><ArrowsPointingOutIcon className="size-4" /></Link>
          <button ref={close} aria-label="Minimize Monitor" className={button} onClick={minimize}><XMarkIcon className="size-4" /></button>
        </div>
      </header>
      {content}
    </aside>}
  </Console.Provider>;
}
