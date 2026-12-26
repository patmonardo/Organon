'use client';

import Link from 'next/link';
import { usePathname } from 'next/navigation';
import { createContext, useContext, useEffect, useReducer, useRef, useState, type ReactNode } from 'react';
import {
  ArrowsPointingOutIcon, ChevronRightIcon, ForwardIcon, PauseIcon, PlayIcon,
  SignalIcon, TrashIcon, XMarkIcon,
} from '@heroicons/react/24/outline';
import { watchWidget } from '@/data/pinakes/widgets';
import { methodHref, runtimeHref } from '@/data/pinakes/entries';
import type { StudioMonitor, WireCommand, WireState } from '@/server/monitor';
import { widgetActivity } from '@/data/monitor/widget-activity';
import { WidgetRecorder, WidgetTimeline } from './widgets';

const Console = createContext<{
  views: ReactNode;
  content: ReactNode;
  studio: boolean;
  connected: boolean;
  paused: boolean;
  watch: string;
  control: (command: WireCommand | 'example', method?: string) => Promise<void>;
} | null>(null);

export function MonitorConsole({ examples, method, targets, watch }: {
  examples: { id: string; title: string }[];
  method?: string;
  targets: { id: string; models: string[] }[];
  watch?: string;
}) {
  const wire = useContext(Console);
  const [id, choose] = useState(examples.find(e => e.id === method)?.id ?? 'baseframe.collect');
  const [proposal, propose] = useState(targets.find(t => t.id === watch)?.id);
  const [pending, setPending] = useState(false);
  if (!wire) return null;
  const target = proposal ?? wire.watch;
  const models = targets.find(t => t.id === target)?.models;
  const covered = !wire.watch || wire.watch === id;
  return <>
    {wire.views}
    {!wire.studio && <section aria-label="Kernel watch" className="space-y-2 border-b border-slate-200 p-4 text-sm">
      <div className="flex flex-wrap items-center gap-3">
        <label className="font-semibold" htmlFor="contract">Watch in this session</label>
        <select id="contract" value={target} onChange={e => propose(e.target.value)}
          className="max-w-full rounded-lg border-slate-300 py-1.5 text-sm">
          <option value="">All Kernel calls</option>
          {targets.map(t => <option key={t.id}>{t.id}</option>)}
        </select>
        <button className="rounded-lg bg-teal-800 px-3 py-2 text-xs font-semibold text-white hover:bg-teal-900 disabled:opacity-50"
          disabled={!wire.connected || wire.paused || target === wire.watch}
          onClick={async () => { await wire.control('watch', target); propose(undefined); }}>Apply watch</button>
        {target && <Link href={methodHref(target)} className="font-medium text-blue-700 hover:underline">Catalog method →</Link>}
      </div>
      <p className="text-xs leading-5 text-slate-600 [overflow-wrap:anywhere]">
        {wire.paused ? 'Resume before changing the watch. ' : target !== wire.watch ? 'Pending change. ' : ''}
        {models ? <>Matches <code>{models.join(', ')}</code>. Other methods can share these contracts.</>
          : 'Record new calls through the Studio wire.'} Changes affect recording and Pause across connected tabs. History stays available.
      </p>
    </section>}
    {!wire.studio && <section aria-label="Pinakes examples" className="space-y-2 border-b border-slate-200 bg-slate-50 p-4 text-sm">
      <div className="flex flex-wrap items-center gap-3">
        <h2 className="font-semibold">Frame example</h2>
        <select aria-label="Frame example" value={id} disabled={pending} onChange={e => choose(e.target.value)}
          className="rounded-lg border-slate-300 py-1.5 text-sm">
          {examples.map(e => <option value={e.id} key={e.id}>{e.title}</option>)}
        </select>
        <button disabled={!wire.connected || pending || !covered} onClick={async () => {
          setPending(true);
          try { await wire.control('example', id); } finally { setPending(false); }
        }} className="rounded-lg bg-blue-700 px-3 py-2 font-semibold text-white hover:bg-blue-800 disabled:opacity-50">
          {pending ? 'Awaiting Kernel…' : 'Collect example'}
        </button>
        <Link className="font-medium text-blue-700 hover:underline" href={methodHref(id)}>Catalog input →</Link>
      </div>
      {!covered && <p className="text-xs text-slate-600">The active watch excludes this example. Choose a matching collector or apply All Kernel calls.</p>}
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
  const [recording, setCapture] = useState(false);
  const [watch, setWatch] = useState('');
  const trigger = useRef<HTMLButtonElement>(null);
  const close = useRef<HTMLButtonElement>(null);

  function openMonitor(expanded = true) {
    setOpen(expanded);
    sessionStorage.setItem(storageKey, expanded ? 'open' : 'minimized');
    setEnabled(sessionStorage.getItem(storageKey + '.wire') !== 'off');
    setCapture(sessionStorage.getItem(storageKey + '.record') !== 'off');
  }

  function chooseWatch(target: string) {
    setWatch(target);
    sessionStorage.setItem(storageKey + '.watch', target);
  }

  useEffect(() => {
    const saved = sessionStorage.getItem(storageKey);
    const target = sessionStorage.getItem(storageKey + '.watch');
    if (target && watchWidget(target)) setWatch(target);
    if (saved) openMonitor(saved === 'open');
  }, []);

  useEffect(() => {
    if (!full) return;
    // On small screens the floating panel would obscure the example
    // when leaving the full inspector. Keep recording with it minimized.
    openMonitor(window.matchMedia('(min-width: 80rem)').matches);
    const query = new URLSearchParams(window.location.search);
    const target = query.get('watch');
    if (query.get('view') === 'studio') {
      showStudio(true);
      if (target && watchWidget(target)) chooseWatch(target);
    } else if (query.has('method') || target) showStudio(false);
  }, [full]);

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
    sessionStorage.setItem(storageKey, 'minimized');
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
  const paused = state?.paused ?? false;
  const run = detail && detail.run.traceId + '/' + detail.run.runId === key &&
    detail.run.status === status ? detail.run : undefined;
  const observation = run && detail?.observation;
  const payload = tab === 'Request' ? run?.request : tab === 'Trace' ? run && detail?.trace
    : run && 'result' in run ? run.result : run && 'exception' in run ? run.exception : undefined;
  const indicator = <span className={'size-2 shrink-0 rounded-full ' +
    (!connected ? 'bg-slate-400' : paused ? 'bg-amber-400' : 'bg-teal-400')} />;
  const kernel = <div className="min-w-0 text-sm text-slate-900">
    <div className="space-y-2 border-b border-slate-200 p-4">
      <div className="flex flex-wrap items-center gap-2">
        <button className={button} disabled={disabled} onClick={() => control(paused ? 'resume' : 'pause')}>
          {paused ? <PlayIcon className="size-4" /> : <PauseIcon className="size-4" />}{paused ? 'Resume' : 'Pause'}
        </button>
        <button className={button} disabled={disabled || !held} onClick={() => control('step')}>
          <ForwardIcon className="size-4" />Step
        </button>
        <span className="mx-1 h-5 border-l border-slate-300" aria-hidden />
        <button className={button} disabled={disabled} onClick={() => control('mock')}>Mock preview</button>
        <button className={button} disabled={disabled || !state?.live} onClick={() => control('catalog')}>Live catalog</button>
        <button className={button + ' ml-auto'} disabled={disabled || !calls.length || calls.some(c => !c.finishedAt)}
          onClick={() => control('clear')}><TrashIcon className="size-4" />Clear</button>
      </div>
      <div className="flex flex-wrap items-center justify-between gap-2 text-xs text-slate-600">
        <span>{connected ? (state?.live ? 'Application Server configured' : 'Local Kernel CLI · Live catalog unavailable') : 'No active wire in this tab'}</span>
        <button className="ml-auto text-xs font-medium text-slate-600 underline underline-offset-2"
          onClick={() => {
            sessionStorage.setItem(storageKey + '.wire', enabled ? 'off' : 'on');
            if (enabled) {
              setConnected(false);
              setState(undefined);
              select('');
              setError('');
            }
            setEnabled(!enabled);
          }}>{enabled ? 'Disconnect wire' : 'Connect wire'}</button>
      </div>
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
          {!calls.length && <p className="px-4 pb-5 leading-6 text-slate-600">{connected ? 'Waiting for a request.' : 'Connect the wire to inspect requests.'}</p>}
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
      {!current && full && <div className="border-slate-200 p-5 xl:border-l">
        <h3 className="font-semibold">Step through a request</h3>
        <p className="mt-2 max-w-xl leading-6 text-slate-600">Choose <strong>Pause</strong>, then <strong>Mock preview</strong>. Inspect the request, use <strong>Step</strong> to release it and open Response. Choose <strong>Resume</strong> when done.</p>
        <p className="mt-2 text-xs leading-5 text-slate-600">Mock preview, Live catalog and Replay always enter the wire, even with a watch selected.</p>
      </div>}
      {current && <section className="min-w-0 space-y-3 p-4 xl:border-l xl:border-slate-200" aria-label="Selected request">
        <p className="break-all font-mono text-sm font-semibold">{current.model}</p>
        <div className="flex flex-wrap items-center justify-between gap-2">
          <p className="min-w-0 break-words text-xs font-medium">{current.api ?? 'Unregistered operation'} · {current.port}{current.mode !== current.port && ' · ' + current.mode}</p>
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
            {observation.methods.map(id => <span key={id} className="flex gap-2">
              <Link className="font-mono text-blue-700 hover:underline" href={methodHref(id)}>{id}</Link>
              <Link className="text-blue-700 hover:underline" href={runtimeHref(id)}>Binding →</Link>
            </span>)}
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

  const scope = 'min-w-0 space-y-1 rounded-xl border border-transparent px-3 py-3 text-left text-white hover:bg-white/10 aria-pressed:border-teal-400/60 aria-pressed:bg-teal-900/70';
  const views = <div role="group" aria-label="Monitor views" className="grid grid-cols-2 gap-1 bg-linear-to-br from-slate-950 to-slate-800 p-2">
    <button className={scope} aria-pressed={studio} onClick={() => showStudio(true)}>
      <span className="block text-sm font-semibold">Studio · {events.length}</span>
      <span className="flex items-center gap-2 text-xs text-teal-100">
        <span className={'size-2 shrink-0 rounded-full ' + (recording ? 'bg-teal-400' : 'bg-slate-400')} />
        {recording ? 'Recording' : 'Stopped'}
      </span>
      <span className="block text-xs text-slate-300 [overflow-wrap:anywhere]">This tab · {watch || 'All instrumented Widgets'}</span>
    </button>
    <button className={scope} aria-pressed={!studio} onClick={() => showStudio(false)}>
      <span className="block text-sm font-semibold">Kernel · {calls.length}{held ? ' · ' + held + ' held' : ''}</span>
      <span className="flex items-center gap-2 text-xs text-teal-100">{indicator}
        {!enabled ? 'Disconnected' : !connected ? 'Connecting…' : paused ? 'Paused' : 'Connected'}
      </span>
      <span className="block text-xs text-slate-300 [overflow-wrap:anywhere]">Shared session · {connected ? state?.watch || 'All Kernel calls' : 'Offline'}</span>
    </button>
  </div>;
  const content = <>
    {error && <p className="bg-rose-50 px-4 py-3 text-sm text-rose-800" role="alert">{error}</p>}
    {studio ? <WidgetTimeline events={events} calls={calls} full={full} selected={activity} select={selectActivity}
      watch={watch} choose={chooseWatch}
      recording={recording} toggle={() => {
        sessionStorage.setItem(storageKey + '.record', recording ? 'off' : 'on');
        setCapture(!recording);
      }}
      clear={() => { record({ type: 'clear' }); selectActivity(''); }}
      inspect={id => { select(id); setTab('Request'); showStudio(false); }} /> : kernel}
  </>;
  return <Console.Provider value={{ views, content, studio, connected: !disabled, paused, watch: state?.watch ?? '', control }}>
    <WidgetRecorder.Provider value={recording ? { watch, record } : null}>{children}</WidgetRecorder.Provider>
    {!full && <button ref={trigger} aria-expanded={open} aria-controls="logic-monitor" hidden={open}
      onClick={() => openMonitor()}
      className="fixed bottom-5 right-5 z-40 flex items-center gap-2 rounded-full bg-slate-950 px-4 py-3 text-sm font-semibold text-white shadow-lg hover:bg-slate-800">
      {indicator}<SignalIcon className="size-4" />Monitor{held ? ' · ' + held + ' held' : paused ? ' · Paused' : recording ? ' · Recording' : ''}
    </button>}
    {!full && open && <aside id="logic-monitor" aria-label="Monitor"
      onClick={event => {
        if (event.target instanceof Element && event.target.closest('a[href]:not([target])') && !window.matchMedia('(min-width: 80rem)').matches) minimize();
      }}
      className="fixed inset-y-0 right-0 z-40 w-full max-w-md shrink-0 overflow-y-auto overscroll-contain border-l border-slate-200 bg-white shadow-xl xl:sticky xl:top-0 xl:h-dvh xl:w-[26rem] xl:shadow-none">
      <header className="sticky top-0 z-10 flex items-center justify-between border-b border-slate-200 bg-white px-4 py-3">
        <h2 className="flex items-center gap-2 font-bold"><SignalIcon className="size-5 text-blue-700" />Monitor</h2>
        <div className="flex gap-2">
          <Link href={route} aria-label="Expand Monitor" className={button}><ArrowsPointingOutIcon className="size-4" /></Link>
          <button ref={close} aria-label="Minimize Monitor" className={button} onClick={minimize}><XMarkIcon className="size-4" /></button>
        </div>
      </header>
      {views}
      {content}
    </aside>}
  </Console.Provider>;
}
