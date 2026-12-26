import { useState } from 'react';
import Link from 'next/link';
import type { BaseFrameInput } from './index';
import { directoryEntries, methodHref } from '@/data/pinakes/entries';
import { coverageStudy, entryStudy, registrationStudy, sharedMethodsStudy } from '@/data/pinakes/baseframe';
import { compare } from '@/data/pinakes/coverage';
import { Choices } from './choices';
import { Query } from './gql';

const queries = { entries: 'Entries', registry: 'Registry', shared: 'Shared methods', distinct: 'Distinct Plugins', counts: 'Method counts', coverage: 'Coverage' };

export function Directory({ model }: { model: BaseFrameInput }) {
  const [query, select] = useState<keyof typeof queries>(model.directory.query);
  const { registry } = model.directory;
  const [without, omit] = useState('');
  const [path, setPath] = useState(model.directory.path);
  function navigate(next: keyof typeof queries, entry?: string) {
    select(next);
    setPath(entry);
    const params = new URLSearchParams({ study: 'directory' });
    if (next === 'entries' && entry) params.set('entry', entry);
    if (next !== 'entries') params.set('query', next);
    window.history.replaceState(null, '', '?' + params);
  }
  return <section aria-label="Organon Directory" className="space-y-4">
    <header className="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h2 className="text-xl font-semibold">Pinakes · Organon Directory</h2>
        <p className="mt-1 text-sm text-slate-600">{query === 'entries'
          ? 'Follow the Directory from Studio to a Plugin and its methods. Open a method to trace its owner.'
          : query === 'shared' ? 'Which other Plugins share method names with BaseFrame?'
          : query === 'distinct' ? 'Which three Plugins come first alphabetically, and which methods do they share with BaseFrame?'
          : query === 'counts' ? 'How many methods does each Plugin share with BaseFrame?'
          : query === 'coverage' ? 'Which workflow steps and methods have a matching operation and mode in the recorded Shell?'
          : 'Which API methods does each installed Studio Plugin provide?'}</p>
      </div>
      <Choices label="Directory query" options={queries} value={query} select={next => navigate(next, path)} />
    </header>
    {query === 'entries' && <Browser model={model} path={path} open={value => navigate('entries', value)} />}
    {query === 'registry' && <Query model={model} study={registrationStudy(registry)} name="registry"
      summary={registry.length + ' Plugins · ' + registry.flatMap(p => p.methods).length + ' methods'} />}
    {query === 'shared' && <Query model={model} study={sharedMethodsStudy(registry)} name="shared"
      summary="Methods shared with BaseFrame" />}
    {query === 'distinct' && <Query model={model} study={sharedMethodsStudy(registry, 'distinct')} name="distinct"
      summary="First three Plugins by name" />}
    {query === 'counts' && <Query model={model} study={sharedMethodsStudy(registry, 'counts')} name="counts"
      summary="Shared methods per Plugin" />}
    {query === 'coverage' && <Coverage model={model} without={without} omit={omit} />}
  </section>;
}

function Coverage({ model, without, omit }: {
  model: BaseFrameInput; without: string; omit: (value: string) => void;
}) {
  const { catalog, requirements } = model.directory;
  const baseline = compare(requirements, catalog);
  const options = [...new Set(baseline.calls.filter(r => r.listed).map(r => r.capability))].sort();
  const observation = without ? compare(requirements, catalog, without) : baseline;
  const study = coverageStudy(observation);
  return <>
    <div className="flex flex-wrap items-center justify-between gap-3 rounded-lg bg-slate-50 px-4 py-3 text-sm">
      <label className="flex flex-wrap items-center gap-3 font-medium">Omit a listing
        <select value={without} onChange={event => omit(event.target.value)}
          className="max-w-full rounded-lg border-slate-300 text-sm">
          <option value="">None · recorded Shell</option>
          {options.map(key => <option key={key} value={key}>{key}</option>)}
        </select>
      </label>
      <span>Simulation only. The recording stays intact and no workflow runs.</span>
    </div>
    {observation.missing.length > 0 && <div role="status" className="rounded-lg bg-amber-50 p-4 text-sm text-amber-950">
      <h3 className="font-semibold">Unmatched requirements</h3>
      {observation.missing.map(r => <p key={r.id} className="mt-1">
        {r.kind} <code>{r.name}</code> requires <code>{r.capability}</code>
      </p>)}
    </div>}
    <Query key={without} model={model} study={study} name="coverage"
      summary={study.expected.length + ' of ' + requirements.length + ' requirements listed'} />
  </>;
}

function Browser({ model, path: requested, open }: {
  model: BaseFrameInput; path?: string; open: (path: string) => void;
}) {
  const tree = directoryEntries(model.directory.registry);
  const path = requested ?? tree.root.path;
  const entry = tree.entries.get(path);
  if (!entry) return <p role="alert">Unknown Directory path <code>{path}</code>.{' '}
    <button type="button" className="text-blue-700 hover:underline" onClick={() => open(tree.root.path)}>Return to Studio</button>
  </p>;
  const study = entryStudy(tree, path);
  const method = entry.label === 'Method';
  const leaf = method || entry.label === 'Component';
  const parent = entry.parent && tree.entries.get(entry.parent);
  const link = 'font-medium text-blue-700 hover:underline';
  return <>
    <div className="space-y-3 rounded-xl border border-slate-200 bg-slate-50 p-4 text-sm">
      <nav aria-label="Directory path" className="flex flex-wrap items-center gap-2">
        {parent && <><button type="button" className={link} onClick={() => open(tree.root.path)}>{tree.root.name}</button> /</>}
        {leaf && parent && <><button type="button" className={link} onClick={() => open(parent.path)}>{parent.name}</button> /</>}
        <strong aria-current="page">{entry.name}</strong>
        <span className="rounded bg-slate-200 px-2 py-1 text-xs">{entry.label}</span>
      </nav>
      <div className="flex flex-wrap items-center justify-between gap-3">
        <code>{path}</code>
        {!leaf && <label className="flex max-w-full flex-wrap items-center gap-2">Open
          <select key={path} aria-label="Open Directory entry" className="max-w-full rounded-lg border-slate-300 text-sm"
            value="" onChange={event => open(event.target.value)}>
            <option disabled value="">{entry.label === 'Application' ? 'Choose a Plugin' : 'Choose a Component or method'}</option>
            {study.expected.map(row => <option key={row.path} value={row.path}>{tree.entries.get(row.path)?.name}</option>)}
          </select>
        </label>}
      </div>
      {entry.label === 'Plugin' && <p>{entry.plugin.kind} · <Link className={link} href={entry.plugin.href}>Open {entry.plugin.name} →</Link></p>}
      {entry.label === 'Component' && <Link className={link} href={entry.href}>Open {entry.id} →</Link>}
      {method && <div className="space-y-1">
        <p>API <code>{entry.id}</code> · Source <strong>{entry.method.source}</strong></p>
        <p>{entry.method.description}</p>
        <Link className={link} href={methodHref(entry.id)}>View method in Catalog →</Link>
      </div>}
    </div>
    <Query key={path} model={model} study={study} name={path} open={open}
      summary={leaf ? 'Parent Plugin' : 'Children of ' + entry.name}
      topic={entry.label === 'Application' ? undefined : entry.plugin.id} />
  </>;
}
