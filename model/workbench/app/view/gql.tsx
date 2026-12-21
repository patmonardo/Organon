'use client';

import { useState } from 'react';
import Link from 'next/link';
import { ArrowLeftIcon, CommandLineIcon, PlayIcon, EyeIcon } from '@heroicons/react/24/outline';
import { gqlComponent, gqlForm, gqlOperator, type GqlEvidence } from '@organon/model/sdsl/analytics-gql';
import { contextFromFactTrace } from '@organon/model/sdsl/fact-trace';
import { smlComponent, type Measurement } from '@organon/model/sdsl/analytics-sml';
import { StageResult } from './stage-result';
import { runGql } from '@controller/gql';
import { names, referrals } from '@data/referrals';
import { sampleName, type Catalog } from '@data/schema/algorithms';
import type { featureGraph as topology } from '@model/feature-study';
import type { gqlLesson } from '@model/gql-lesson';
import { DoctrineHelp } from './doctrine';
import { GraphHeader } from './algorithm-results';
import { IrInspector, type IrSection } from './ir-inspector';

const consumers = 'MATCH (a)-[:PROVIDES]->(b) RETURN b.id';
const sample = { name: sampleName, nodeCount: referrals.nodes.length, relationshipCount: referrals.relationships.length };
const field = 'w-full rounded-lg border-slate-300 text-sm disabled:bg-slate-50';
const heading = 'text-xs font-semibold uppercase tracking-widest text-slate-500';

function Matches({ evidence, labels }: { evidence: GqlEvidence; labels?: string[] }) {
  const { receipt, jobId } = evidence;
  if (!receipt) return <div role="status" className="p-5">
    <h3 className="font-semibold text-blue-800">AppFrame preview ready</h3>
    <p className="mt-2"><span>{evidence.preview.task?.gdsl.components?.map(c => c.component).join(' → ')}</span>
      <br />Run the query to start a job.</p>
  </div>;
  const { column, values, rowCount, truncated } = receipt.result;
  const counts = new Map<string, number>();
  for (const value of values) counts.set(value, (counts.get(value) ?? 0) + 1);
  const groups = Array.from(counts).sort(([, a], [, b]) => b - a);
  return <section className="space-y-4 p-5">
    <div className="flex flex-wrap items-center justify-between gap-2">
      <h3 className="font-semibold">{rowCount} {rowCount === 1 ? 'match' : 'matches'} · <code>{column}</code></h3>
      <span className="rounded-full bg-teal-50 px-3 py-1 text-xs font-medium text-teal-800">Query admitted</span>
    </div>
    {truncated && <p>Counts below cover the first {values.length} matches. The full table stayed in the Kernel.</p>}
    {groups.length === 0 ? <p>No links matched the pattern.</p> : <>
      <p className="text-xs text-slate-600">Occurrences in the returned rows</p>
      <ul className="max-h-60 space-y-3 overflow-auto">
        {groups.map(([value, count]) => <li key={value} className="grid grid-cols-[minmax(5rem,1fr)_2fr_auto] items-center gap-3">
          <span>{labels && !column.endsWith('.kind') ? labels[Number(value)] + ' · ' : ''}<code>{value}</code></span>
          <div className="h-2 overflow-hidden rounded-full bg-slate-100">
            <div className="h-full rounded-full bg-blue-600" style={{ width: (100 * count / values.length) + '%' }} />
          </div>
          <span className="tabular-nums">{count}</span>
        </li>)}
      </ul>
      <details>
        <summary className="cursor-pointer text-blue-700">Individual matches</summary>
        <ol className="mt-2 max-h-60 list-inside list-decimal overflow-auto font-mono text-xs leading-6">
          {values.map((v, i) => <li key={i}>{v}</li>)}
        </ol>
      </details>
    </>}
    {jobId && <Link href={{ pathname: '/jobs', query: { job: jobId } }} className="inline-block text-blue-700 hover:underline">Inspect job in TaskDaemon →</Link>}
  </section>;
}

export function GqlBrowser({ lesson, graphs, unavailable, measure, featureGraph, features }: {
  featureGraph?: typeof topology; features?: boolean;
  lesson: typeof gqlLesson; graphs?: Catalog['graphs']; unavailable?: boolean; measure?: boolean;
}) {
  const [unit, setUnit] = useState<Measurement | undefined>(graphs && measure ? 'both' : undefined);
  const [selection, select] = useState(features && featureGraph ? 'features' : 'contacts');
  const study = selection === 'features' ? featureGraph : undefined;
  const contacts = selection === 'contacts';
  const [query, setQuery] = useState(study ? consumers : graphs && measure ? 'MATCH (a)-[e]->(b) RETURN e.kind' : lesson.query);
  const [response, setResponse] = useState<GqlEvidence>();
  const [pending, setPending] = useState(false);
  const [error, setError] = useState('');
  const evidence: GqlEvidence | undefined = graphs ? response : lesson;
  const selected = study ?? graphs?.find(g => 'graph/' + g.name === selection) ?? sample;
  const action = evidence && !evidence.receipt ? 'evaluate' : 'preview';
  const examples = [
    study ? ['Consumers', consumers] : ['Recipients', lesson.query],
    [study ? 'Providers' : 'Senders', 'MATCH (a)-->(b) RETURN a.id'],
    ['Link types', 'MATCH (a)-[e]->(b) RETURN e.kind'],
  ];
  function edit(text: string) { setQuery(text); setResponse(undefined); setError(''); }
  async function run() {
    setPending(true);
    setError('');
    try {
      const graph = study ? { study: 'features' as const } : contacts ? null : selected.name;
      const answer = await runGql({ query, graph, action, unit });
      if ('error' in answer) { setResponse(undefined); setError(answer.error); }
      else setResponse(answer.result);
    } catch {
      setResponse(undefined);
      setError('Lost contact with the Dashboard. Check Jobs before trying again.');
    } finally { setPending(false); }
  }

  const form = gqlForm(selected.name, query.trim(), evidence?.receipt ? 'evaluate' : action, unit);
  const sections: IrSection[] = [{ label: 'Form', description: 'The Shell pattern and its typed input.', value: form }];
  if (evidence) {
    sections.push({ label: 'AppFrame', description: 'The graph and scheduled Shell calls.', value: evidence.preview });
    if (evidence.receipt) sections.push({
      label: 'Agent context', description: 'The query, projected values and the query judgment.',
      value: contextFromFactTrace([
        { kind: gqlComponent, payload: { form, receipt: evidence.receipt, labels: study?.labels,
          source: graphs ? 'live' : 'recorded', jobId: response?.jobId } },
        ...(evidence.stage ? [{ kind: smlComponent, payload: {
          source: 'live', stage: evidence.stage, jobId: response?.jobId,
        } }] : []),
      ], { schema: { id: gqlComponent, name: 'Analytics GQL matches' } }),
    });
  }
  return <main className="mx-auto max-w-6xl space-y-5 text-slate-900 [overflow-wrap:anywhere]">
    <header>
      <div className="flex flex-wrap items-center justify-between gap-2 text-sm text-blue-700">
        <Link href="/analytics" className="flex items-center gap-1 hover:underline"><ArrowLeftIcon className="size-4" />Analytics</Link>
        <div className="flex flex-wrap items-center gap-4">
          <Link href="/baseframe" className="hover:underline">BaseFrame design</Link>
          <Link href="/doctrine?view=designer" className="text-blue-700 hover:underline">Query a Model →</Link>
          {study ? <Link href="/doctrine/features">Doctrine 038</Link> : <DoctrineHelp reading={lesson.reading} />}
          <Link href={'/doctrine/shell?component=' + gqlComponent} className="flex items-center gap-1 hover:underline">
            <CommandLineIcon className="size-5" />Shell
          </Link>
        </div>
      </div>
      <div className="mt-4 flex flex-wrap items-center gap-3">
        <h1 className="text-2xl font-semibold tracking-tight">Analytics GQL</h1>
        <span className="rounded-full bg-blue-50 px-3 py-1 text-xs font-medium text-blue-800">{graphs ? 'Live · Form Application' : 'Recorded example'}</span>
      </div>
      <p className="mt-1 text-sm text-slate-600"><code>{gqlOperator}</code> reads one directed link at a time through BaseFrame. Each match returns one field.</p>
    </header>
    {!graphs && <p className="rounded-lg bg-blue-50 px-4 py-3 text-sm text-blue-950">
      {unavailable ? 'Application Server unavailable. Check the port and token, then refresh.' :
        <>To edit and run queries, start <code>pnpm --filter dashboard-v4 workbench</code> from the Organon root.</>}
    </p>}
    <div className="grid items-start gap-5 lg:grid-cols-2">
      <div className="min-w-0 space-y-4">
        <section className="space-y-4 rounded-xl border border-slate-200 p-5 text-sm">
          <fieldset disabled={pending || !graphs} className="min-w-0 space-y-4">
            <label className="block font-medium">Graph
              <select className={field + ' mt-2'} value={selection} onChange={e => {
                select(e.target.value);
                edit(e.target.value === 'features' ? consumers : study ? lesson.query : query);
              }}>
                <option value="contacts">Contact referrals · Sample</option>
                {featureGraph && <option value="features">Feature dependencies · Doctrine 038</option>}
                {graphs?.map(g => <option key={g.name} value={'graph/' + g.name}>{g.name}</option>)}
              </select>
            </label>
            {graphs && <div className="flex flex-wrap gap-2">
              {examples.map(([label, text]) => <button key={label} type="button" aria-pressed={query === text} onClick={() => edit(text)}
                className="rounded-lg border border-slate-200 px-3 py-2 text-xs hover:bg-slate-50 aria-pressed:border-blue-500 aria-pressed:bg-blue-50 aria-pressed:text-blue-800">{label}</button>)}
            </div>}
            <label className="block font-medium">GQL query
              <textarea className="mt-2 block w-full rounded-lg border-slate-800 bg-slate-950 p-4 font-mono text-sm leading-6 text-sky-100 disabled:opacity-100"
                spellCheck={false} rows={4} maxLength={4096} value={query} onChange={e => edit(e.target.value)} />
            </label>
            {graphs && <div className="space-y-2 rounded-lg bg-slate-50 p-3">
              <label className="block font-medium">MetaFrame · Model schema
                <select className={field + ' mt-2'} value={unit ?? ''}
                  onChange={e => { setUnit((e.target.value || undefined) as Measurement | undefined); edit(query); }}>
                  <option value="">BaseFrame only</option>
                  <option value="both">Allow characters and bytes</option>
                  <option value="characters">Allow characters only</option>
                  <option value="bytes">Allow bytes only</option>
                </select>
              </label>
              <p className="text-xs leading-5 text-slate-600">{unit
                ? 'The Plan proposes characters first, then UTF-8 bytes for the same field. Change the permitted units and compare the grounds.'
                : 'Choose a unit to measure the projected text in the same job.'}</p>
              <Link href="/doctrine/shell?component=analytics.sml" className="text-xs text-blue-700 hover:underline">shell.analytics.sml →</Link>
            </div>}
            {graphs && <button type="button" onClick={run} disabled={!query.trim()}
              className="flex w-full items-center justify-center gap-2 rounded-lg bg-blue-700 px-4 py-2.5 font-semibold text-white hover:bg-blue-800 disabled:opacity-60">
              {action === 'preview' ? <EyeIcon className="size-4" /> : <PlayIcon className="size-4" />}
              {pending ? 'Working…' : action === 'preview' ? 'Preview query' : 'Run query'}
            </button>}
          </fieldset>
          {error && <p role="alert" className="rounded-lg bg-rose-50 p-3 text-rose-900">{error}</p>}
          <div className="space-y-2 border-t border-slate-200 pt-4 text-slate-600">
            <h2 className={heading}>Topology fields</h2>
            <p>Nodes have <code>id</code>. Name a link with <code>-[e]-&gt;</code> to select <code>e.source</code>, <code>e.target</code> or <code>e.kind</code>.</p>
            <p>Use <code>-[:{study ? 'PROVIDES' : 'REFERS_TO'}]-&gt;</code> to match a single link type. This view supports one hop.</p>
          </div>
        </section>
        <IrInspector title="Form IR" source={graphs ? 'Workbench' : 'Recorded Form evaluation'} sections={sections} />
      </div>
      <section className="min-w-0 overflow-hidden rounded-xl border border-slate-200 text-sm">
        <GraphHeader graph={selected} sample={contacts} />
        {study && <div className="space-y-2 border-b bg-slate-50 p-5">
          <Link className="font-medium text-blue-700" href="/doctrine/features">Doctrine 038 · Recorded dependencies →</Link>
          <p>Each link runs from a provider to the Feature that reads its column.</p>
          <p className="font-mono text-xs">{study.labels.map((name, i) => i + ' ' + name).join(' · ')}</p>
        </div>}
        {evidence ? <Matches evidence={evidence} labels={contacts ? names : study?.labels} /> :
          <div className="space-y-2 p-5 text-slate-600">
            <h3 className="font-medium text-slate-900">{study && query === consumers ? 'Which Feature reads two columns?' : contacts && query === lesson.query ? 'Who receives the most referrals?' : 'Inspect the plan before execution'}</h3>
            <p>Preview checks the pattern and shows which graph and Shell Component AppFrame will use.</p>
          </div>}
        {evidence?.stage && <StageResult stage={evidence.stage} projection={evidence.receipt?.result} />}
      </section>
    </div>
  </main>;
}
