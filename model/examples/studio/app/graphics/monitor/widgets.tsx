'use client';

import { widgetHref } from '@/data/directory/studio-links';
import Link from 'next/link';
import { createContext, useContext, type Dispatch } from 'react';
import { widgets, monitoredWidgets, monitoredActions, watchWidget, watchesEvent, type MonitoredWidgetId, type LocalEvent, type ServerEvent } from '@/data/directory/widgets';
import { activityLimit, activitySelection, type Activity, type ActivityChange } from '@/data/monitor/widget-activity';
import type { WireState } from '@/server/monitor';

export const WidgetRecorder = createContext<{ watch: string; record: Dispatch<ActivityChange> } | null>(null);

// Record explicit user actions only. Keep text, drafts, arguments and results
// out of the log. The same ID can reach several Kernel calls in one action.
export function useWidgetMonitor<Id extends MonitoredWidgetId>(widget: Id) {
  const recorder = useContext(WidgetRecorder);
  function recording(event: string) {
    return recorder && typeof globalThis.crypto?.randomUUID === 'function' && watchesEvent(recorder.watch, widget, event)
      ? recorder.record : undefined;
  }
  return {
    local(event: LocalEvent<Id>, detail: string) {
      recording(event)?.({ type: 'start', entry: {
        kind: 'Local', widget, event, detail, started: Date.now(), id: crypto.randomUUID(),
      } });
    },
    async rpc<T extends { ok: boolean }>(event: ServerEvent<Id>, controller: string, detail: string,
      call: (activityId?: string) => Promise<T>): Promise<T> {
      const record = recording(event);
      if (!record) return call();
      const id = crypto.randomUUID();
      const start = performance.now();
      record({ type: 'start', entry: { kind: 'RPC', widget, event, detail, controller, id, started: Date.now(), status: 'pending' } });
      let ok = false;
      try {
        const result = await call(id);
        ok = result.ok;
        return result;
      } finally {
        record({ type: 'finish', id, ok, elapsed: Math.round(performance.now() - start) });
      }
    },
  };
}

const link = 'font-medium text-blue-700 hover:underline';
const caption = 'text-xs font-semibold uppercase tracking-widest text-slate-500';

export function WidgetTimeline({ events, calls, full, selected, select, inspect, clear, recording, toggle, watch, choose }: {
  watch: string;
  choose: (target: string) => void;
  events: readonly Activity[];
  calls: WireState['calls'];
  full: boolean;
  selected: string;
  select: (id: string) => void;
  inspect: (key: string) => void;
  clear: () => void;
  recording: boolean;
  toggle: () => void;
}) {
  const { current, exchanges, rpc, local } = activitySelection(events, calls, selected);
  const widget = widgets.find(w => w.id === current?.widget);
  const example = watchWidget(watch || 'tokens');
  return <section aria-label="Studio Monitor" className="min-w-0 text-sm text-slate-900 [overflow-wrap:anywhere]">
    <header className="space-y-3 border-b border-slate-200 bg-slate-50 p-4">
      <div className="flex flex-wrap items-center gap-3">
        <label htmlFor="studio-watch" className="font-semibold">Record in this tab</label>
        <select id="studio-watch" className="max-w-full rounded-lg border-slate-300 py-1.5 text-sm"
          value={watch} onChange={e => choose(e.target.value)}>
          <option value="">All instrumented Widgets</option>
          <optgroup label="Widgets">{monitoredWidgets.map(w => <option key={w.id} value={w.id}>{w.name}</option>)}</optgroup>
          <optgroup label="Server actions">{monitoredActions.map(id => <option key={id}>{id}</option>)}</optgroup>
        </select>
        <button className="rounded-lg border border-slate-300 bg-white px-3 py-2 text-xs font-semibold hover:border-teal-600" onClick={toggle}>
          {recording ? 'Stop recording' : 'Start recording'}
        </button>
      </div>
      {example && <div className="space-y-1 text-sm leading-6 text-slate-700">
        <div className="flex flex-wrap gap-x-4">
          <Link className={link} prefetch={false} href={'/' + example.owner + '?' + example.query}>Open {example.name} →</Link>
          <Link className={link} prefetch={false} href={widgetHref({ widget: example.id })}>Widget in Catalog →</Link>
        </div>
        <p>{example.try}</p>
      </div>}
    </header>
    <p className="border-b border-slate-200 px-4 py-3 text-xs font-medium text-slate-600">
      Last {activityLimit} actions · {local} local · {rpc} server · Changes apply to new actions
    </p>
    <div className={full ? 'grid xl:grid-cols-[22rem_minmax(0,1fr)]' : ''}>
      <div className="min-w-0 border-b border-slate-200">
        <div className="flex flex-wrap items-center justify-between gap-2 p-4 text-xs">
          <button disabled={!selected} onClick={() => select('')} className={link + ' disabled:text-slate-500'}>
            {selected ? 'Follow latest' : 'Following latest'}
          </button>
          <button disabled={!events.length} onClick={clear} className={link + ' disabled:text-slate-400'}>Clear events</button>
        </div>
        {!events.length && <p className="px-4 pb-4 text-slate-600">{recording ? 'Waiting for a Widget action.' : 'Recording is off.'}</p>}
        <div className={'overflow-y-auto ' + (full ? 'max-h-[55vh]' : 'max-h-48')}>
          {events.map(e => <button key={e.id} aria-pressed={current === e} onClick={() => select(e.id)}
            className="block w-full border-l-4 border-transparent px-3 py-2 text-left hover:bg-slate-50 aria-pressed:border-teal-700 aria-pressed:bg-teal-50">
            <span className="flex items-center justify-between gap-2 font-semibold">{e.event}
              <span className={'rounded px-2 py-0.5 text-xs ' + (e.kind === 'Local' ? 'bg-teal-100 text-teal-900'
                : e.status === 'failed' ? 'bg-rose-100 text-rose-900' : 'bg-blue-100 text-blue-900')}>
                {e.kind === 'Local' ? 'Local' : 'RPC · ' + e.status}
              </span>
            </span>
            <span className="text-xs text-slate-600">{new Date(e.started).toLocaleTimeString('en-GB')} · {widgets.find(w => w.id === e.widget)?.name ?? e.widget}</span>
          </button>)}
        </div>
      </div>
      {!current && full && <div className="border-slate-200 p-5 xl:border-l">
        <h3 className="font-semibold">Follow a Widget action</h3>
        <p className="mt-2 max-w-xl leading-6 text-slate-600">Use the example in this tab. Select an action here to see what stayed in the View and which requests reached the Kernel wire.</p>
      </div>}
      {current && <section aria-label="Selected Widget action" className="min-w-0 space-y-3 p-4 xl:border-l xl:border-slate-200">
        <div>
          <p className={caption}>{widget?.owner} · {widget?.name}</p>
          <h3 className="mt-1 text-lg font-semibold">{current.event}</h3>
          <p className="mt-1 text-slate-600">{current.detail}</p>
        </div>
        {current.kind === 'Local' ? <p className="rounded-lg bg-teal-50 p-3 text-teal-950">Local TSX event · The View uses the current model.</p>
          : <>
            <div className="rounded-lg bg-blue-50 p-3 text-blue-950">
              <p className="font-mono text-xs">{current.controller}</p>
              <p className="mt-1">Server action · {current.status}{current.elapsed !== undefined && ' · ' + current.elapsed + ' ms round trip'}</p>
            </div>
            <p className={caption}>Linked Kernel requests · {exchanges.length}</p>
            {!exchanges.length && <p className="text-xs text-slate-600">No matching request in the current Kernel history.</p>}
            {exchanges.map((c, i) => <button key={c.key} onClick={() => inspect(c.key)}
              className="block w-full rounded-lg border border-slate-200 p-3 text-left hover:border-blue-500">
              <span className="block font-mono text-xs">{i + 1} · {c.model}</span>
              <span className={link + ' text-xs'}>{c.status} · Inspect in Kernel →</span>
            </button>)}
          </>}
        {widget && <div className="space-y-2 border-t border-slate-200 pt-3 text-xs leading-5">
          <p className={caption}>Widget design</p>
          <p>{widget.question}</p>
          <p className="text-slate-600">{widget.evidence}</p>
          <Link className={link} prefetch={false} href={widgetHref({ widget: widget.id })}>Open Widget card and source →</Link>
        </div>}
      </section>}
    </div>
  </section>;
}
