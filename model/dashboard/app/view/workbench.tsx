'use client';

import Link from 'next/link';
import { MetaFrameStudies } from './metaframe-studies';
import { useState } from 'react';
import {
  ArrowRightIcon, ArrowUpRightIcon, BookOpenIcon, CodeBracketIcon, CommandLineIcon,
  PresentationChartLineIcon, PuzzlePieceIcon, RectangleStackIcon,
} from '@heroicons/react/24/outline';
import clsx from 'clsx';
import { DoctrineHelp } from './doctrine';
import { ReturnStudy } from './return-study';
import { SessionStatus } from './workbench-status';
import type { Workbench } from '@model/workbench';

type Graph = Workbench['graph'];
const positions = [[248, 129], [422, 54], [422, 204], [74, 54], [74, 204]];
const metrics = { received: 'Referrals', score: 'PageRank' };
const label = 'text-[0.68rem] font-semibold uppercase tracking-[0.14em]';

function Network({ graph, current, select }: { graph: Graph; current: number; select: (id: number) => void }) {
  const contact = graph.contacts[current];
  const sources = contact.sources.map(id => graph.contacts[id].name);
  return <div className="flex min-w-0 flex-col justify-between bg-slate-950 bg-[radial-gradient(ellipse_at_50%_45%,#1b3a64,#0e1c36_76%)] text-white">
    <div className="flex flex-wrap items-center justify-between gap-2 px-5 pt-5 sm:px-7 sm:pt-6">
      <h2 className="text-xl font-semibold tracking-tight">Contact referrals</h2>
      <span className="rounded-md border border-white/20 bg-white/5 px-2 py-1 text-xs text-blue-100">Recorded example</span>
    </div>
    <svg viewBox="0 0 496 258" className="mx-auto w-full max-w-xl" role="group" aria-label="Select a contact to see incoming referrals">
      <defs>
        <pattern id="dots" width="16" height="16" patternUnits="userSpaceOnUse">
          <circle cx="8" cy="8" r="0.85" fill="#93c5fd" opacity=".2" />
        </pattern>
        {['#7895c2', '#5eead4'].map((color, i) =>
          <marker key={color} id={'edge-' + i} markerWidth="7" markerHeight="7" refX="6" refY="3.5" orient="auto">
            <path d="M0 0 7 3.5 0 7 2 3.5Z" fill={color} />
          </marker>)}
      </defs>
      <rect x="8" y="8" width="480" height="242" fill="url(#dots)" />
      {[86, 113].map(r => <circle key={r} cx="248" cy="129" r={r} fill="none" stroke="#93c5fd" opacity=".17" strokeDasharray="3 6" />)}
      {graph.contacts.map(({ sources }, target) => sources.map(source => {
        const [x, y] = positions[source], [u, v] = positions[target];
        const vertical = x === u;
        const dx = Math.sign(u - x), dy = Math.sign(v - y);
        const path = vertical
          ? `M${x} ${y + 24 * dy} L${u} ${v - 30 * dy}`
          : `M${x + dx * 32} ${y + dy * 13} C${x + dx * 91} ${y + dy * 13} ${u - dx * 91} ${v - dy * 13} ${u - dx * 48} ${v - dy * 13}`;
        return <path key={source} d={path} fill="none" strokeWidth="2" stroke={target === current ? '#5eead4' : '#7895c2'}
          markerEnd={target === current ? 'url(#edge-1)' : 'url(#edge-0)'} />;
      }))}
      {graph.contacts.map(({ name }, id) => {
        const [x, y] = positions[id];
        const active = current === id;
        return <g key={name} role="button" aria-label={'Select ' + name} aria-pressed={active}
          transform={`translate(${x} ${y})`} tabIndex={0} onClick={() => select(id)}
          onKeyDown={e => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); select(id); } }}
          className="group cursor-pointer outline-none">
          {active && <rect x="-53" y="-29" width="106" height="58" rx="29" fill="#5eead4" opacity=".17" />}
          <rect x="-46" y="-22" width="92" height="44" rx="22" fill={active ? '#99f6e4' : '#1e3659'}
            stroke={active ? '#5eead4' : '#7598c8'} strokeWidth="1.5"
            className="group-hover:stroke-white group-focus-visible:stroke-white group-focus-visible:stroke-[4]" />
          <text textAnchor="middle" y="6" fontSize="17" fontWeight="600" fill={active ? '#083344' : '#eff6ff'}>{name}</text>
        </g>;
      })}
    </svg>
    <div className="mx-5 flex flex-wrap items-center justify-between gap-2 border-t border-white/15 py-4 text-sm sm:mx-7">
      <span aria-live="polite" className="text-blue-100">
        {sources.length ? <>{sources.join(', ')} <span className="px-1 text-teal-300">→</span> <strong className="text-white">{contact.name}</strong></>
          : <>No incoming referrals for {contact.name}</>}
      </span>
      <span className="text-xs text-blue-200">{graph.contacts.length} nodes · {graph.linkCount} links</span>
    </div>
  </div>;
}

function GraphStudy({ graph, reading }: Pick<Workbench, 'graph' | 'reading'>) {
  const [current, select] = useState(0);
  const [metric, setMetric] = useState<keyof typeof metrics>('received');
  const contact = graph.contacts[current];
  const ranking = metric === 'score';
  const rows = graph.contacts.map((contact, id) => ({ ...contact, id })).sort((a, b) => b[metric] - a[metric]);
  const largest = rows[0][metric] || 1;
  return <>
    <header className="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h2 id="graph" className="scroll-mt-6 text-xl font-semibold tracking-tight">What did PageRank measure?</h2>
        <p className="mt-1 text-sm text-slate-600">Explore the same graph through a query and an algorithm.</p>
      </div>
      <div className="flex flex-wrap items-center gap-4 text-sm font-medium">
        <DoctrineHelp reading={reading}>
          <section className="space-y-3 rounded-xl bg-slate-900 p-4 text-white">
            <h3 className="font-semibold">{contact.name} · {metrics[metric]}</h3>
            <p className="text-slate-200">{contact.received
              ? <>{contact.sources.map(id => graph.contacts[id].name).join(', ')} → {contact.name}</>
              : <>No links point to {contact.name}.</>}</p>
            <p className="text-teal-200">{contact.received} of {graph.linkCount} referrals</p>
            {ranking ? <p>PageRank also weighs the referring contacts. After {graph.pageRank.iterations} iterations,
              the recorded score for {contact.name} was {contact.score.toFixed(4)}.
              {!graph.pageRank.converged && ' The run had not converged.'}</p>
              : <code className="block text-xs leading-5">{graph.query.text}</code>}
          </section>
        </DoctrineHelp>
        <a href={`/workbench/context?contact=${current}&measure=${metric}`} className="flex items-center gap-1.5 text-blue-700 hover:underline">
          <CodeBracketIcon className="size-5" />Agent context
        </a>
      </div>
    </header>
    <section aria-label="Referral study" className="grid overflow-hidden rounded-2xl border border-slate-200 lg:grid-cols-[1.45fr_1fr]">
      <Network graph={graph} current={current} select={select} />
      <div className="flex flex-col p-4 sm:p-6">
        <div role="group" aria-label="Measure" className="grid grid-cols-2 gap-1 rounded-lg bg-slate-100 p-1 text-sm">
          {(Object.keys(metrics) as (keyof typeof metrics)[]).map(key =>
            <button key={key} type="button" onClick={() => setMetric(key)} aria-pressed={metric === key}
              className="rounded-md px-3 py-2 font-medium text-slate-600 hover:text-slate-950 aria-pressed:bg-white aria-pressed:text-blue-800 aria-pressed:shadow-sm">
              {metrics[key]}
            </button>)}
        </div>
        <p className="mt-4 text-sm text-slate-600">{ranking
          ? `PageRank after ${graph.pageRank.iterations} iterations. ${graph.pageRank.converged ? 'Converged.' : 'Convergence was not reached.'}`
          : 'Who received the most referrals? Select a name to trace the incoming links.'}</p>
        <div className="my-3 flex-1 space-y-0.5">
          {rows.map(row => <button key={row.id} type="button" onClick={() => select(row.id)} aria-pressed={current === row.id}
            className="grid w-full grid-cols-[3rem_1fr_3.5rem] items-center gap-2 rounded-lg px-3 py-2 text-left text-sm hover:bg-slate-50 aria-pressed:bg-blue-50 aria-pressed:text-blue-900">
            <span className="font-medium">{row.name}</span>
            <span className="overflow-hidden rounded bg-slate-100">
              <span className={clsx('block h-2 rounded motion-safe:transition-[width]', row.id === current ? 'bg-blue-600' : 'bg-blue-300')}
                style={{ width: 100 * row[metric] / largest + '%' }} />
            </span>
            <span className="text-right tabular-nums">{ranking ? row.score.toFixed(4) : row.received}</span>
          </button>)}
        </div>
        <Link href={ranking ? '/algorithms' : '/analytics/gql'}
          className="flex items-center justify-center gap-2 rounded-lg bg-blue-700 px-3 py-2.5 text-sm font-medium text-white hover:bg-blue-800">
          {ranking ? 'Open Algorithms' : 'Open Analytics GQL'} <ArrowRightIcon className="size-4" />
        </Link>
      </div>
    </section>
  </>;
}

export function WorkbenchView({ model }: { model: Workbench }) {
  const { examples, lessons, components, guides } = model.catalog;
  const paths = [
    { name: 'Doctrine', icon: BookOpenIcon, tone: 'bg-blue-50 text-blue-700', href: '/doctrine',
      title: 'Build a Model or browse recordings', detail: `${examples} BaseFrame examples · ${lessons} lessons` },
    { name: 'Shell', icon: CommandLineIcon, tone: 'bg-teal-50 text-teal-800', href: '/doctrine/shell',
      title: 'Explore components and their inputs', detail: `${components} components · ${guides} pipelines` },
    { name: 'Automation', icon: PuzzlePieceIcon, tone: 'bg-violet-50 text-violet-700', href: '/automation',
      title: 'Build a Form program', detail: 'Compose Shell calls and preview a job' },
    { name: 'Forms', icon: RectangleStackIcon, tone: 'bg-indigo-50 text-indigo-700', href: '/forms',
      title: 'Follow a Form through the Kernel', detail: 'Program, plan and execution receipts' },
  ];
  return <main id="workbench" className="mx-auto max-w-6xl scroll-mt-6 space-y-7 text-slate-900">
    <header className="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 className="text-3xl font-semibold tracking-tight">Workbench</h1>
        <p className="mt-1 text-sm text-slate-600">Follow a Program from its declaration to the evidence an Agent can use.</p>
      </div>
      <SessionStatus />
    </header>
    <ReturnStudy study={model.study} />
    <section aria-label="Explore" className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
      {paths.map(({ name, icon: Icon, tone, href, title, detail }) => <Link key={href} href={href}
        className="group rounded-xl border border-slate-200 p-5 hover:border-blue-400">
        <div className="flex items-center gap-3">
          <span className={clsx('rounded-lg p-2', tone)}><Icon className="size-5" /></span>
          <span className={label}>{name}</span>
          <ArrowUpRightIcon className="ml-auto size-4 text-slate-400 group-hover:text-blue-700" />
        </div>
        <h2 className="mt-4 font-semibold">{title}</h2>
        <p className="mt-1 text-sm text-slate-600">{detail}</p>
      </Link>)}
    </section>
    <MetaFrameStudies />
    <GraphStudy graph={model.graph} reading={model.reading} />
    <footer className="flex flex-wrap items-center justify-between gap-3 border-t border-slate-200 pt-5 text-sm text-slate-600">
      <a href="#workbench" className="text-blue-700 hover:underline">Back to Workbench</a>
      <Link href="/dashboard" className="flex items-center gap-2 font-medium text-blue-700 hover:underline">
        <PresentationChartLineIcon className="size-5" />Open business demo <ArrowRightIcon className="size-4" />
      </Link>
    </footer>
  </main>;
}
