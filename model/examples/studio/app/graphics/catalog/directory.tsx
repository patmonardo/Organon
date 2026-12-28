import { Fragment, useState } from 'react';
import Link from 'next/link';
import type { CatalogModel } from '@/model/catalog';
import { ImageStudy } from '../baseframe/image-study';
import { directoryEntries, methodHref } from '@/data/directory/entries';
import { coverageStudy, entryStudy, registrationStudy, sharedMethods, sharedMethodsStudy } from '@/data/directory/baseframe';
import { compare } from '@/data/directory/coverage';
import { Choices } from '../baseframe/choices';
import { Query } from '../baseframe/gql';

export type DirectoryInput = Awaited<ReturnType<typeof CatalogModel.directory>> & {
  collect: typeof import('@/(controller)/baseframe/actions').collect;
};

function methods(name?: string) {
  return `MATCH (s:Application)
  -[a:CONTAINS]->(p:Plugin)
  -[b:CONTAINS]->(m:Method${name ? ' {name: ' + JSON.stringify(name) + '}' : ''})
RETURN p.name AS plugin,
       m.key AS method, m.id AS path`;
}
const allMethods = methods();
const collectors = methods('collect');

const examples = [{ label: 'Try two hops', text: allMethods }, { label: 'Find collect', text: collectors }];

const queries = { entries: 'Entries', registry: 'Registry', shared: 'Shared methods', distinct: 'Distinct Plugins', counts: 'Method counts', methods: 'Method identity', coverage: 'Coverage' };

export function Directory({ model }: { model: DirectoryInput }) {
  const [query, select] = useState<keyof typeof queries>(model.directory.query);
  const { registry } = model.directory;
  const [path, setPath] = useState(model.directory.path);
  function navigate(next: keyof typeof queries, entry?: string) {
    select(next);
    setPath(entry);
    const params = new URLSearchParams({ view: 'gql' });
    if (next === 'entries' && entry) params.set('entry', entry);
    if (next !== 'entries') params.set('query', next);
    window.history.replaceState(null, '', '?' + params);
  }
  return <section aria-label="Query" className="space-y-4">
    <header className="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h2 className="text-xl font-semibold">Query</h2>
        <p className="mt-1 text-sm text-slate-600">{query === 'entries'
          ? 'Browse Studio’s Plugins and methods, or open a method to find its owner.'
          : query === 'shared' ? 'Which other Plugins share method names with BaseFrame?'
          : query === 'distinct' ? 'Which three Plugins come first alphabetically, and which methods do they share with BaseFrame?'
          : query === 'counts' ? 'How many methods does each Plugin share with BaseFrame?'
          : query === 'methods' ? 'Which combinations of Plugin and method names identify an entry?'
          : query === 'coverage' ? 'Which workflow steps and methods have a matching operation and mode in the current Kernel catalog?'
          : 'Which API methods does each installed Studio Plugin provide?'}</p>
      </div>
      <Choices label="Query options" options={queries} value={query} select={next => navigate(next, path)} />
    </header>
    {query === 'entries' && <Browser model={model} path={path} open={value => navigate('entries', value)} />}
    {query === 'registry' && <Query editor="Directory" model={model} study={registrationStudy(registry)} name="registry"
      summary={registry.length + ' Plugins · ' + registry.flatMap(p => p.methods).length + ' methods'} />}
    {query === 'shared' && <Query editor="Directory" model={model} study={sharedMethodsStudy(registry)} name="shared"
      summary="Methods shared with BaseFrame" />}
    {query === 'distinct' && <Query editor="Directory" model={model} study={sharedMethodsStudy(registry, 'distinct')} name="distinct"
      summary="First three Plugins by name" />}
    {query === 'counts' && <Query editor="Directory" model={model} study={sharedMethodsStudy(registry, 'counts')} name="counts"
      summary="Shared methods per Plugin"
      hint={<p className="text-sm leading-6 text-slate-700">
        <strong>What counts as one observation?</strong> Each match pairs a BaseFrame method with a method of the same name.
        WITH groups the pairs by Plugin. Select a count and switch paths to see each pair.
        Try adding <code>AND b.name = "collect"</code> to WHERE and collect again.
      </p>} />}
    {query === 'methods' && <Methods model={model} />}
    {query === 'coverage' && <Coverage model={model} />}
    <div className="flex gap-5 text-sm font-medium text-blue-700">
      <Link href="/runtime/map" className="hover:underline">Runtime map →</Link>
      <Link href="/catalog" className="hover:underline">Open Catalog →</Link>
    </div>
  </section>;
}

function Coverage({ model }: { model: DirectoryInput }) {
  const { catalog, requirements } = model.directory;
  if (catalog.source !== 'live' && catalog.source !== 'cli') {
    return <p role="status">Coverage is unavailable because Studio could not read the Kernel catalog.</p>;
  }
  const observation = compare(requirements, catalog);
  const study = coverageStudy(observation);
  return <>
    <p className="text-sm text-slate-600">
      {catalog.source === 'cli' ? 'Kernel · tsjson_cli' : 'Kernel · Application Server'} · Coverage checks declarations. It does not run the workflows.
    </p>
    {observation.missing.length > 0 && <div role="status" className="rounded-lg bg-amber-50 p-4 text-sm text-amber-950">
      <h3 className="font-semibold">Unmatched requirements</h3>
      {observation.missing.map(r => <p key={r.id} className="mt-1">
        {r.kind} <code>{r.name}</code> requires <code>{r.capability}</code>
      </p>)}
    </div>}
    <Query editor="Directory" model={model} study={study} name="coverage"
      summary={study.expected.length + ' of ' + requirements.length + ' requirements listed'} />
  </>;
}

function Browser({ model, path: requested, open }: {
  model: DirectoryInput; path?: string; open: (path: string) => void;
}) {
  const tree = directoryEntries(model.directory.registry);
  const path = requested ?? tree.root.path;
  const entry = tree.entries.get(path);
  if (!entry) return <p role="alert">Unknown Directory path <code>{path}</code>.{' '}
    <button type="button" className="text-blue-700 hover:underline" onClick={() => open(tree.root.path)}>Return to Directory</button>
  </p>;
  const study = entryStudy(tree, path);
  const method = entry.label === 'Method';
  const leaf = method || entry.label === 'Component';
  const ancestors = [];
  for (let path = entry.parent; path; ) {
    const parent = tree.entries.get(path)!;
    ancestors.unshift(parent);
    path = parent.parent;
  }
  const link = 'font-medium text-blue-700 hover:underline';
  return <>
    <div className="space-y-3 rounded-xl border border-slate-200 bg-slate-50 p-4 text-sm">
      <nav aria-label="Directory path" className="flex flex-wrap items-center gap-2">
        {ancestors.map(parent => <Fragment key={parent.path}>
          <button type="button" className={link} onClick={() => open(parent.path)}>{parent.name}</button> /
        </Fragment>)}
        <strong aria-current="page">{entry.name}</strong>
        <span className="rounded bg-slate-200 px-2 py-1 text-xs">{entry.label}</span>
      </nav>
      <div className="flex flex-wrap items-center justify-between gap-3">
        <code>{path}</code>
        {!leaf && <label className="flex max-w-full flex-wrap items-center gap-2">Open
          <select key={path} aria-label="Open Directory entry" className="max-w-full rounded-lg border-slate-300 text-sm"
            value="" onChange={event => open(event.target.value)}>
            <option disabled value="">{entry.label === 'Directory' ? 'Choose an entry' : entry.label === 'Application' ? 'Choose a Plugin' : 'Choose a Component or method'}</option>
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
    <Query editor="Directory" key={path} model={model} study={study} name={path} examples={examples}
      summary={leaf ? 'Parent Plugin' : 'Children of ' + entry.name}
      openRow={row => <button type="button" className={link}
        onClick={() => open(String(row.path))}>Open {row.entry} →</button>} />
  </>;
}

function Methods({ model }: { model: DirectoryInput }) {
  const registry = model.directory.registry;
  const matches = sharedMethodsStudy(registry);
  const counts = sharedMethodsStudy(registry, 'counts');
  const [view, choose] = useState<'matches' | 'counts'>('counts');
  return <>
    <section className="min-w-0 space-y-3 rounded-xl border border-slate-200 bg-white p-5">
      <h2 className="text-xl font-semibold">Does a method name identify one Directory entry?</h2>
      <p className="text-sm leading-6 text-slate-600">The Directory lists Studio Plugins and their methods. Start with BaseFrame and find methods
        with the same name in other Plugins. P is this set of matches from the Registry.
        Try <code>method[P]</code>, then <code>plugin[P]</code>. Only the pair tells us which entry to open.</p>
      <ImageStudy hol={model.hol} domain={sharedMethods(registry)} identity={m => m.id}
        projections={{ method: m => m.method, plugin: m => m.plugin, entry: m => m.id }}
        describe={m => m.id} />
    </section>
    <div className="flex flex-wrap items-center justify-between gap-2">
      <h3 className="font-semibold">Check the Registry prediction with a GQL walk</h3>
      <Choices label="Method query" options={{ matches: 'Matches', counts: 'Counts by Plugin' }} value={view} select={choose} />
    </div>
    <p className="text-sm leading-6 text-slate-600">Collect the original query to check it against the declarations. Select a count to follow the paths behind it.
      Edits below run separately from the Registry example above.</p>
    <Query editor="Directory" key={view} model={model} study={view === 'counts' ? counts : matches} name={'study-' + view}
      summary={view === 'counts' ? 'Matching methods per Plugin' : 'One row per matching method'} />
  </>;
}
