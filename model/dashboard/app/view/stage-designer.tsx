'use client';

import { useState } from 'react';
import Link from 'next/link';
import { ArrowLongRightIcon, ChevronRightIcon } from '@heroicons/react/24/outline';
import type { ModelDraft, StageVocabulary } from '@organon/model/sdsl/analytics-sml';
import type { ModelEvidence, StageQueryReceipt } from '@organon/model/sdsl/analytics-gql';

type Path = {
  labels: string[];
  kinds: string[];
  fields: string[];
  where?: { field: string; op: '=' | '<>'; value: string };
};
type Exercise = { name: string; question: string; path: Path };
const exercises: Exercise[] = [
  { name: 'Dependencies', question: 'What does each reader depend on? Follow the arrow from reader to provider.',
    path: { labels: ['Feature', 'Feature'], kinds: ['DEPENDS_ON'], fields: ['a.name', 'a.status', 'b.name', 'b.status'] } },
  { name: 'Typed links', question: 'Can a well-typed link depend on a refused provider? Change citations to provide Quantity and compare the two decisions.',
    path: { labels: ['Feature', 'Feature'], kinds: ['DEPENDS_ON'],
      fields: ['a.name', 'r1.requires', 'b.name', 'r1.provides', 'r1.typing', 'a.status', 'b.status'] } },
  { name: 'Plan decisions', question: 'Which necessary marks did the Plan refuse, and on what grounds?',
    path: { labels: ['Plan', 'Feature'], kinds: ['CONSIDERS'], fields: ['b.name', 'b.modality', 'b.status', 'b.ground'],
      where: { field: 'b.modality', op: '=', value: 'Necessary' } } },
  { name: 'Two hops', question: 'Can a refusal travel across two dependencies? Compare the three decisions.',
    path: { labels: ['Feature', 'Feature', 'Feature'], kinds: ['DEPENDS_ON', 'DEPENDS_ON'],
      fields: ['a.name', 'a.status', 'b.name', 'b.status', 'c.name', 'c.status'] } },
  { name: 'Model & Plan', question: 'Which Model governs the Plan in this fit?',
    path: { labels: ['MetaFrame', 'Plan', 'Model'], kinds: ['HAS_PLAN', 'UNDER_MODEL'],
      fields: ['a.mode', 'b.id', 'c.name'] } },
];
const variable = (i: number) => String.fromCharCode(97 + i);
const button = 'rounded-md border border-slate-300 bg-white px-3 py-1.5 font-medium hover:border-blue-500 disabled:opacity-50';
const select = 'min-w-0 max-w-full rounded-md border-slate-300 py-1.5 pl-2 pr-8 text-sm';
const toggle = (on: boolean) => on ? 'rounded-md bg-teal-800 px-3 py-1.5 font-medium text-white' : button;

// A pattern editor only writes GQL. The parser, bindings and matches live in the Kernel.
function pattern(path: Path) {
  const { labels, kinds, fields, where } = path;
  const nodes = labels.map((label, i) => (i ? '-[r' + i + ':' + kinds[i - 1] + ']->' : '') +
    '(' + variable(i) + ':' + label + ')');
  const filter = where ? '\nWHERE ' + where.field + ' ' + where.op + " '" + where.value.replaceAll("'", "''") + "'" : '';
  return 'MATCH ' + nodes.join('') + filter + '\nRETURN ' + fields.join(', ');
}

function Pattern({ graph, path, change }: { graph: StageVocabulary; path: Path; change: (path: Path) => void }) {
  const { labels, kinds, fields, where } = path;
  const properties = (label: string) => graph.nodes.find(([key]) => key === label)?.[1] ?? [];
  const options = labels.flatMap((label, i) => [
    ...new Set([...properties(label), ...graph.common].map(name => variable(i) + '.' + name)),
    ...(i ? [...graph.linkFields, ...(graph.fieldsByLink?.[kinds[i - 1]] ?? [])]
      .map(name => 'r' + i + '.' + name) : []),
  ]);
  function resize(count: number, edge?: StageVocabulary['links'][number]) {
    const next = labels.slice(0, count);
    const links = kinds.slice(0, count - 1);
    const keep = (name: string) => next.some((_, i) => name.startsWith(variable(i) + '.') || (i > 0 && name.startsWith('r' + i + '.')));
    const columns = fields.filter(keep);
    const filter = where && keep(where.field) ? where : undefined;
    if (edge) {
      links.push(edge[1]);
      next.push(edge[2]);
      if (columns.length < graph.maxFields) columns.push(variable(count) + '.' + properties(edge[2])[0]);
    }
    change({ labels: next, kinds: links, fields: columns, where: filter });
  }
  const outgoing = graph.links.filter(([from]) => from === labels.at(-1));
  return <div className="space-y-3">
    <div className="flex flex-wrap items-center gap-2 rounded-lg bg-slate-50 p-3">
      <select className={select} aria-label="Start label" value={labels[0]} onChange={e => {
        const label = e.target.value;
        change({ labels: [label], kinds: [], fields: ['a.' + properties(label)[0]] });
      }}>
        {graph.nodes.map(([label]) => <option key={label} value={label}>a · {label}</option>)}
      </select>
      {kinds.map((kind, i) => <div key={i} className="flex items-center gap-2">
        <span className="font-mono text-xs text-teal-800">{kind}<ArrowLongRightIcon className="h-5 w-full" /></span>
        <span className="rounded-md border border-teal-300 bg-teal-50 px-2.5 py-2 font-medium text-teal-950">{variable(i + 1)} · {labels[i + 1]}</span>
      </div>)}
      {outgoing.length > 0 && kinds.length < graph.maxLinks && <select aria-label="Extend path" value="" className={select}
        onChange={e => resize(labels.length, outgoing.find(([, kind]) => kind === e.target.value))}>
        <option disabled value="">+ Follow link</option>
        {outgoing.map(([, kind, to]) => <option key={kind} value={kind}>{kind} → {to}</option>)}
      </select>}
      {kinds.length > 0 && <button type="button" className="text-xs text-slate-700 hover:underline" onClick={() => resize(labels.length - 1)}>Remove last hop</button>}
    </div>
    <div className="flex flex-wrap items-center gap-2">
      <span className="w-16 font-mono text-xs font-semibold text-slate-600">WHERE</span>
      <select aria-label="Filter property" className={select} value={where?.field ?? ''} onChange={e =>
        change({ ...path, where: e.target.value ? { field: e.target.value, op: where?.op ?? '=', value: where?.value ?? '' } : undefined })}>
        <option value="">All matches</option>
        {options.map(field => <option key={field}>{field}</option>)}
      </select>
      {where && <>
        <select aria-label="Comparison" value={where.op} className={select} onChange={e =>
          change({ ...path, where: { ...where, op: e.target.value === '=' ? '=' : '<>' } })}>
          <option>=</option><option value="<>">≠</option>
        </select>
        <input aria-label="Filter value" className="min-w-0 rounded-md border-slate-300 py-1.5 text-sm" value={where.value}
          onChange={e => change({ ...path, where: { ...where, value: e.target.value } })} />
      </>}
    </div>
    <div className="flex flex-wrap items-center gap-2">
      <span className="w-16 font-mono text-xs font-semibold text-slate-600">RETURN</span>
      {fields.map(field => <button type="button" key={field} aria-label={'Remove ' + field} className="rounded-md bg-blue-50 px-2 py-1 font-mono text-xs text-blue-900 hover:bg-blue-100"
        onClick={() => change({ ...path, fields: fields.filter(f => f !== field) })}>{field} ×</button>)}
      {fields.length < graph.maxFields && <select aria-label="Return another property" value="" className={select}
        onChange={e => change({ ...path, fields: [...fields, e.target.value] })}>
        <option disabled value="">+ Property</option>
        {options.filter(f => !fields.includes(f)).map(field => <option key={field}>{field}</option>)}
      </select>}
    </div>
  </div>;
}

type Result = StageQueryReceipt['result'];
type Row = (string | null)[];
function rows(result: Result) {
  return result.columns[0].values.map((_, i) => result.columns.map(c => c.values[i]));
}

// Compare tuples as a multiset. A changed row order carries no new judgment.
export function difference(current: Row[], pinned: Row[]) {
  const rest = [...pinned];
  const added: Row[] = [];
  for (const row of current) {
    const match = rest.findIndex(old => old.length === row.length && old.every((v, i) => row[i] === v));
    if (match < 0) added.push(row);
    else rest.splice(match, 1);
  }
  return { added, removed: rest };
}

function Matches({ result, baseline, features, edit, filter }: {
  result: Result; baseline?: Result; features: string[]; edit: (name: string) => void;
  filter?: (field: string, value: string) => void;
}) {
  const current = rows(result);
  const diff = baseline && difference(current, rows(baseline));
  const data = diff ? [...current, ...diff.removed] : current;
  return <div className="space-y-2">
    <p className="font-semibold">{result.rowCount} {result.rowCount === 1 ? 'match' : 'matches'}
      {result.truncated && ' · first 100 shown'}
      {diff && <span className="ml-2 font-normal text-slate-700">{diff.added.length} added · {diff.removed.length} removed</span>}
    </p>
    {!data.length ? <p>The pattern matched no rows in this fit.</p> :
      <div className="max-h-80 overflow-auto rounded-lg border border-slate-200">
        <table className="w-full text-left text-sm">
          <caption className="sr-only">Live stage matches</caption>
          <thead className="sticky top-0 bg-slate-100 text-xs"><tr>
            {diff && <th className="px-3 py-2">Change</th>}
            {result.columns.map(c => <th className="px-3 py-2 font-mono" key={c.name}>{c.name}</th>)}
          </tr></thead>
          <tbody>{data.map((row, i) => {
            const removed = i >= current.length;
            const added = diff?.added.includes(row);
            return <tr key={i} className={removed ? 'bg-rose-50' : added ? 'bg-teal-50' : 'border-t border-slate-100'}>
              {diff && <td className="px-3 py-2 text-xs">{removed ? 'Removed' : added ? 'Added' : 'Same'}</td>}
              {row.map((value, j) => <td key={j} className="max-w-sm px-3 py-2 align-top">
                {value === null ? <span className="italic text-slate-500">null</span> :
                  !removed && result.columns[j].name.endsWith('.name') && value && features.includes(value)
                    ? <button type="button" className="inline-flex items-center text-blue-700 hover:underline" aria-label={'Edit Feature ' + value}
                        onClick={() => edit(value)}>{value}<ChevronRightIcon className="size-3" /></button>
                    : !removed && filter && /\.(status|modality|kind|typing|provides|requires)$/.test(result.columns[j].name)
                      ? <button type="button" className="underline decoration-dotted underline-offset-4 hover:text-blue-700"
                          title={'Filter on ' + result.columns[j].name} onClick={() => filter(result.columns[j].name, value)}>{value}</button>
                      : <span className="block max-w-80 [overflow-wrap:anywhere]">{value}</span>}
              </td>)}
            </tr>;
          })}</tbody>
        </table>
      </div>}
  </div>;
}

export type Evidence = ModelEvidence & { model: ModelDraft; query?: string };

export function StageDesigner({ graph, evidence, pending, enabled, error, submit, invalidate, edit }: {
  graph?: StageVocabulary; evidence?: Evidence; pending: boolean; enabled: boolean; error: string;
  submit: (query: string) => void; invalidate: () => void; edit: (name: string) => void;
}) {
  const [path, setPath] = useState(exercises[0].path);
  const [custom, setCustom] = useState<string>();
  const [pin, setPin] = useState<Evidence>();
  const query = (custom ?? pattern(path)).trim();
  const exercise = exercises.find(item => item.path === path);
  const current = evidence?.query === query ? evidence : undefined;
  const ready = current && !current.stage;
  const result = current?.receipt?.result;
  const baseline = pin?.query === query && !result?.truncated ? pin.receipt?.result : undefined;
  function change(next: Path) { invalidate(); setPath(next); setCustom(undefined); }
  return <fieldset disabled={pending} className="min-w-0 space-y-4 rounded-xl border border-slate-200 bg-white p-4 sm:p-5">
    <div className="flex flex-wrap items-center justify-between gap-2">
      <h2 className="text-lg font-semibold">GQL designer</h2>
      <code className="text-xs text-teal-800">analytics.sml → analytics.gql</code>
    </div>
    <div className="flex flex-wrap gap-2">
      {exercises.map(item => <button type="button" key={item.name} className={toggle(exercise === item && custom === undefined)}
        aria-pressed={exercise === item && custom === undefined} onClick={() => change(item.path)}>{item.name}</button>)}
    </div>
    {exercise && custom === undefined && <p>{exercise.question}</p>}
    {graph && custom === undefined && <Pattern graph={graph} path={path} change={change} />}
    <div className="rounded-lg bg-slate-950 p-4 text-slate-100">
      <div className="mb-2 flex justify-between gap-2 text-xs text-teal-200">
        <code>metaframe.sml.stage</code>
        <button type="button" className="hover:underline" onClick={() => {
          invalidate(); setCustom(custom === undefined ? pattern(path) : undefined);
        }}>{custom === undefined ? 'Edit GQL' : 'Restore visual pattern'}</button>
      </div>
      {custom === undefined ? <pre className="whitespace-pre-wrap break-all font-mono text-sm leading-6">{query}</pre> :
        <textarea className="w-full rounded border-slate-700 bg-slate-900 font-mono text-sm" aria-label="Stage GQL" rows={4} maxLength={4096}
          value={custom} onChange={e => { invalidate(); setCustom(e.target.value); }} />}
    </div>
    <div className="flex flex-wrap items-center justify-between gap-3">
      <p className="max-w-2xl text-xs leading-5 text-slate-600">
        {custom !== undefined && "Use MATCH with up to three outgoing links, an optional WHERE property = 'text' or <> 'text', and RETURN up to eight fields. "}
        {!graph ? 'Preview to load the available labels, links and properties from the Kernel. ' : ''}
        Each run fits the draft below and queries that fit in one job. Preview starts no job.
      </p>
      <button type="button" disabled={!enabled || pending || !query || (custom === undefined && !path.fields.length)}
        onClick={() => submit(query)} className="rounded-lg bg-blue-700 px-4 py-2 font-semibold text-white hover:bg-blue-800 disabled:opacity-50">
        {pending ? 'Working…' : ready ? 'Fit & query' : 'Preview query'}
      </button>
    </div>
    {error && <p role="alert" className="text-rose-800 [overflow-wrap:anywhere]">{error}</p>}
    {ready && <p role="status" className="rounded-md bg-teal-50 p-3 text-teal-950">Plan ready · GQL will read this Model’s fitted stage.</p>}
    {result && current && <Matches result={result} baseline={baseline} features={current.model.features.map(f => f.name)} edit={edit}
      filter={custom === undefined ? (field, value) => change({ ...path, where: { field, op: '=', value } }) : undefined} />}
    <div className="flex flex-wrap items-center gap-3 text-xs">
      {current?.jobId && <Link href={{ pathname: '/jobs', query: { job: current.jobId } }} className="text-blue-700 hover:underline">Inspect job →</Link>}
      {result && !result.truncated && <button type="button" className={button} onClick={() => setPin(current)}>Pin for comparison</button>}
      {pin && <>
        <details className="min-w-0 flex-1">
          <summary className="cursor-pointer text-teal-800">Pinned fit · {baseline ? 'same query' : 'comparison paused'}</summary>
          <pre className="mt-2 max-h-56 overflow-auto rounded bg-slate-100 p-2">{JSON.stringify({ query: pin.query, jobId: pin.jobId, model: pin.model, result: pin.receipt?.result }, null, 2)}</pre>
        </details>
        <button type="button" className={button} onClick={() => setPin(undefined)}>Unpin</button>
      </>}
    </div>
    {result && <p className="text-xs text-slate-600">Select a Feature name to edit it. {custom === undefined && 'Select a status or sort to filter the next query. '}Pin the result and run the same query after changing a mark to compare rows.</p>}
  </fieldset>;
}
