import { useEffect, useRef, useState, useTransition } from 'react';
import { ArrowPathIcon, ArrowTopRightOnSquareIcon, ChevronLeftIcon, ChevronRightIcon } from '@heroicons/react/24/outline';
import { findAgents, checkHubs } from '@/(controller)/baseframe/actions';
import type { HubsPage } from '@/data/pinakes/bibframe';
import { HubCorpus } from './hub-corpus';
import { HubCatalog } from './hubs';
import { ImageStudy } from './image-study';
import { runImage } from '@/data/pinakes/identity';
import { Choices } from './choices';

const views = { logic: 'Logic', schema: 'Schemas', script: 'RSX · RustScript' };
const perspectives = { logic: 'Explore', corpus: 'Corpus', schema: 'Schemas', script: 'RSX · RustScript' };
const panel = 'min-w-0 rounded-xl border border-slate-200 bg-white p-4 sm:p-5';
const button = 'rounded-lg border border-slate-300 bg-white px-3 py-1.5 text-sm font-medium text-slate-700 hover:bg-slate-50 disabled:opacity-40';
const primary = 'inline-flex items-center gap-2 rounded-lg bg-blue-700 px-4 py-2 text-sm font-semibold text-white hover:bg-blue-800 disabled:opacity-60';
const label = 'text-xs font-semibold uppercase tracking-widest text-slate-500';
const hint = 'text-sm leading-6 text-slate-600';
const code = 'overflow-auto rounded-lg bg-slate-950 p-4 text-sm leading-6 text-cyan-100';
const num = (n: number) => n.toLocaleString('en-US');
type Agent = HubsPage['rows'][number];
const identifier = (a: Agent) => a.uri.startsWith('http://id.loc.gov/') ? a.uri.split('/').at(-1) : a.id;

export function Bibframe({ hol, corpusWord }: { hol?: string; corpusWord?: string }) {
  const [data, setData] = useState<HubsPage>();
  const [error, fail] = useState('');
  const [view, select] = useState<keyof typeof views>('logic');
  const [perspective, change] = useState<keyof typeof perspectives>(corpusWord ? 'corpus' : 'logic');
  const [word, remember] = useState(corpusWord ?? 'Hegel');
  function navigate(next: keyof typeof perspectives, term = word) {
    change(next);
    remember(term);
    const url = new URL(window.location.href);
    if (next === 'corpus') {
      url.searchParams.set('view', 'corpus');
      url.searchParams.set('word', term);
    } else {
      url.searchParams.delete('view');
      url.searchParams.delete('word');
    }
    window.history.replaceState(null, '', url);
  }
  const [checking, check] = useTransition();
  const [status, report] = useState('');
  useEffect(() => {
    let active = true;
    findAgents('', 0).then(page => { if (active) setData(page); },
      () => { if (active) fail('Could not open the Hubs recording. Check the BaseFrame fixtures.'); });
    return () => { active = false; };
  }, []);

  function collect() {
    report('');
    check(async () => {
      try {
        const result = await checkHubs();
        report(result.error ?? 'Verified against Parquet. All schemas, counts and path bindings agree.');
      } catch { report('Studio could not reach the Kernel. The recording is still available.'); }
    });
  }

  if (!hol) return <section className="space-y-4">
    <header className="flex flex-wrap items-center justify-between gap-3">
      <div>
        <p className="text-xs font-semibold uppercase tracking-widest text-blue-700">Pinakes · Library of Congress</p>
        <h2 className="mt-1 text-2xl font-semibold">BIBFRAME catalog</h2>
      </div>
      <Choices label="BIBFRAME perspective" options={perspectives} value={perspective} select={navigate} />
    </header>
    <p className={hint}>A Hub brings together the titles, contributors and relationships of a work.
      {data && <> Explore {num(data.hubs)} Hubs in this sample. </>}
      <a className="text-blue-700 hover:underline" href="/baseframe?study=studies&topic=hubs">Study contribution paths →</a></p>
    <div hidden={perspective !== 'logic'}><HubCatalog /></div>
    {perspective === 'corpus' && <HubCorpus initialWord={word} remember={term => navigate('corpus', term)} />}
    {(perspective === 'schema' || perspective === 'script') && (error ? <p role="alert">{error}</p> : data ? <>
      {perspective === 'schema' ? <Schemas data={data} /> : <Script script={data.script} />}
    </> : <p role="status">Opening the Kernel recording…</p>)}
    <details className="rounded-lg border border-slate-200 bg-white p-4 text-sm">
      <summary className="cursor-pointer font-medium">Source and verification</summary>
      <p className={hint}>Studio reads a local recording of the Library of Congress Hubs sample. English readings supplied by Studio are marked.
        Related records outside the sample open at the Library. Verify the recording with the local RustScript and Parquet files.</p>
      <div className="mt-3 flex flex-wrap items-center gap-3">
        <button className={primary} disabled={checking || !data} onClick={collect}>{checking ? 'Checking Parquet…' : 'Collect & verify'}</button>
        <span role="status">{status || error}</span>
      </div>
    </details>
  </section>;

  return <section className="space-y-4">
    <header className="flex flex-wrap items-center justify-between gap-3">
      <div>
        <p className="text-xs font-semibold uppercase tracking-widest text-blue-700">Pinakes · Library of Congress</p>
        <h2 className="mt-1 text-2xl font-semibold">Do two paths always mean two Hubs?</h2>
        <p className={hint}>Choose the first Agent, then the second. Watch what changes when you count each Hub once.</p>
      </div>
      <button type="button" className={primary} disabled={checking || !data} onClick={collect}>
        <ArrowPathIcon className={'size-4 ' + (checking ? 'animate-spin' : '')} />
        {checking ? 'Checking Parquet…' : 'Collect & verify'}
      </button>
    </header>
    {error ? <p role="alert">{error}</p> : data ? <>
      <dl className="grid grid-cols-2 gap-4 rounded-xl border border-slate-200 bg-white px-5 py-4 sm:grid-cols-5">
        {Object.entries({ Nodes: data.nodes, Links: data.links, Hubs: data.hubs, Paths: data.paths, Agents: data.agents }).map(([k,v]) =>
          <div key={k}><dt className={label}>{k}</dt><dd className="text-2xl font-semibold tabular-nums">{num(v)}</dd></div>)}
      </dl>
      <div className="flex flex-wrap items-center justify-between gap-2">
        <Choices label="BIBFRAME perspective" options={views} value={view} select={select} />
        <span className="text-sm text-slate-600" role="status">{checking ? 'Running both GQL queries and replaying their Paths…'
          : status || 'Recorded results · Collect & verify reruns both queries'}</span>
      </div>
      <div hidden={view !== 'logic'}><Logic initial={data} hol={hol} /></div>
      {view === 'schema' && <Schemas data={data} />}
      {view === 'script' && <Script script={data.script} />}
    </> : <p role="status">Opening the Kernel recording…</p>}
  </section>;
}

function Logic({ initial, hol }: { initial: HubsPage; hol: string }) {
  const [page, setPage] = useState(initial);
  const [selected, select] = useState(0);
  const [path, pick] = useState(0);
  const [input, edit] = useState('');
  const [term, setTerm] = useState('');
  const [pending, start] = useTransition();
  const [error, fail] = useState(false);
  const evidence = useRef<HTMLDivElement>(null);
  const agent = page.rows[selected];
  const end = page.start + page.rows.length;

  function browse(text: string, index = 0) {
    start(async () => {
      try {
        const next = !text && !index ? initial : await findAgents(text, index);
        start(() => {
          fail(false); setTerm(text); setPage(next); select(0); pick(next.rows[0]?.index ?? 0);
        });
      } catch { fail(true); }
    });
  }

  return <div className="grid items-start gap-4 lg:grid-cols-[minmax(18rem,2fr)_minmax(0,3fr)]">
    <section className={panel} aria-busy={pending}>
      <h3 className="font-semibold">Agents ranked by paths</h3>
      <p className={hint}>Each row represents one Agent. The Hub title is one example linked to that Agent. Try <button className="text-blue-700 underline" disabled={pending}
        onClick={() => { edit('Buddha'); browse('Buddha'); }}>Buddha</button> or <button className="text-blue-700 underline" disabled={pending}
        onClick={() => { edit('Hegel'); browse('Hegel'); }}>Hegel</button>.</p>
      <form className="my-3 flex gap-2" onSubmit={e => { e.preventDefault(); if (!pending) browse(input.trim()); }}>
        <input type="search" aria-label="Agent name, Hub title or identifier" value={input} maxLength={120}
          onChange={e => edit(e.target.value)} placeholder="Agent name, title or ID"
          className="min-w-0 flex-1 rounded-lg border-slate-300 text-sm" />
        <button className={button} disabled={pending}>Find</button>
      </form>
      {error && <p role="alert">Search failed. Try again.</p>}
      {term && <p className="mb-2 text-xs leading-5 text-slate-600">Search locates Agents and titles. Both counts still cover all paths for each Agent.</p>}
      <div className="flex items-center justify-between gap-1 pb-2 text-xs font-medium text-slate-500">
        <span>{page.total ? num(page.start + 1) + '–' + num(end) + ' of ' + num(page.total) : 'No matches'} {term && 'for “' + term + '”'}</span>
        {term && <button disabled={pending} className="text-blue-700" onClick={() => { edit(''); browse(''); }}>Clear search</button>}
      </div>
      <div className="grid grid-cols-[1fr_3rem_3rem] gap-1 px-2 text-xs font-semibold text-slate-500">
        <span>Agent</span><span className="text-right">Paths</span><span className="text-right">Hubs</span>
      </div>
      {page.rows.map((a, i) => {
        const example = a.paths[a.index];
        return <button type="button" key={a.id} aria-pressed={selected === i}
          className="grid w-full grid-cols-[minmax(0,1fr)_3rem_3rem] gap-1 rounded-lg px-2 py-2 text-left text-sm hover:bg-slate-50 aria-pressed:bg-blue-50 aria-pressed:text-blue-800 aria-pressed:ring-1 aria-pressed:ring-inset aria-pressed:ring-blue-200"
          onClick={() => { select(i); pick(a.index); }}>
          <span className="font-semibold">{a.name ?? identifier(a)}</span>
          <strong className="text-right tabular-nums">{num(a.paths.length)}</strong>
          <strong className="text-right tabular-nums">{num(a.hubs)}</strong>
          <span className="col-span-3 line-clamp-2 text-xs leading-5 text-slate-600">
            {a.name && <span className="font-mono">{identifier(a)} · </span>}Hub · {example.english || example.title || 'Untitled'}
          </span>
        </button>;
      })}
      <div className="mt-3 flex justify-between">
        <button disabled={!page.page || pending} className={button} onClick={() => browse(term, page.page - 1)}>Previous</button>
        <button disabled={end >= page.total || pending} className={button} onClick={() => browse(term, page.page + 1)}>Next</button>
      </div>
      <p className="mt-3 text-xs leading-5 text-slate-600">Studio supplies names and English readings for the opening examples.
        Other records may show only the Agent ID and original title.</p>
    </section>
    <div className="min-w-0 space-y-4">
      {agent && <section className={panel + ' space-y-3'}>
        <h3 className="font-semibold">One Agent · {agent.name ?? identifier(agent)}</h3>
        <p className={hint}>A Hub connects to an Agent through a Contribution. Let P contain every matched path for this Agent.
          Read <code>hub[P]</code> as the set of Hub IDs reached by those paths. Try <code>contribution[P]</code> next.</p>
        <ImageStudy key={agent.id} domain={agent.paths} hol={hol} identity={p => JSON.stringify(p.links)}
          projections={{ hub: p => p.hub, contribution: p => p.contribution, path: p => p.links.join(' / ') }}
          expected={{ hub: agent.hubs, path: agent.paths.length }}
          describe={p => 'Path ' + (agent.paths.indexOf(p) + 1) + ' · Contribution ' + p.contribution}
          inspect={p => {
            pick(agent.paths.indexOf(p));
            evidence.current?.scrollIntoView({ block: 'center' });
          }} />
        <p className={hint}>Select a path above to see its three Links below.</p>
      </section>}
      {agent ? <div ref={evidence}><Evidence agent={agent} index={path} pick={pick} hubClass={initial.hubClass} /></div> :
        <p className={panel}>No matching Agents. Try a shorter title or clear the search.</p>}
      <Components data={initial} />
      {agent && <Counting agent={agent} index={path} pick={pick} />}
    </div>
  </div>;
}

// Both counts are recorded by dataset_bf_rdf. The selector changes only the
// explanation and the displayed projection, keeping the Agent and path fixed.
function Counting({ agent, index, pick }: { agent: Agent; index: number; pick: (i: number) => void }) {
  const [rule, choose] = useState<'paths' | 'hubs'>('paths');
  const distinct = rule === 'hubs';
  const current = agent.paths[index];
  const groups = runImage(['image', 'hub', 'P'], agent.paths.map((_, i) => i),
    i => JSON.stringify(agent.paths[i].links), { hub: i => agent.paths[i].hub });
  const group = groups.find(([id]) => id === current.hub)![1];
  const largest = groups[0][1];
  const total = distinct ? agent.hubs : agent.paths.length;
  return <section aria-label="GQL counts" className={panel + ' space-y-3'}>
    <h3 className="text-lg font-semibold">GQL · What does each row count?</h3>
    <p className={hint}>A Hub groups catalog information about a work. A Contribution connects it to an Agent.
      Follow the same path below, then switch the counting rule.</p>
    <div className="flex flex-wrap items-center gap-2 rounded-lg bg-slate-50 p-3 text-sm">
      <span>Hub <code>{current.hub}</code></span> → <span>Contribution <code>{current.contribution}</code></span> →
      <strong>{agent.name ?? identifier(agent)}</strong>
    </div>
    <Choices label="GQL counting rule" options={{ paths: 'Every path', hubs: 'Each Hub once' }} value={rule} select={choose} />
    <div aria-live="polite" className="space-y-1">
      <p className="text-lg font-semibold tabular-nums">{num(total)} {distinct
        ? total === 1 ? 'distinct Hub' : 'distinct Hubs'
        : total === 1 ? 'matched path' : 'matched paths'} for this Agent</p>
      <p className={hint}>{distinct
        ? 'Keep one row per Agent and Hub pair before counting. Several Contributions can connect the same pair.'
        : 'Count one for each complete match. Two Contributions from the same Hub to this Agent add two.'}</p>
      {group.length > 1 ? <p className="text-sm text-teal-800">
        Hub {current.hub} reaches this Agent on {group.length} paths. It adds <strong>{distinct ? 1 : group.length}</strong> to this count.
      </p> : largest.length > 1
        ? <button className="text-left text-sm font-medium text-blue-700 hover:underline" onClick={() => pick(largest[0])}>
          Inspect a Hub with {largest.length} paths →</button>
        : <p className={hint}>Every Hub reaches this Agent once, so both counts agree.</p>}
    </div>
    {group.length > 1 && <div className="flex flex-wrap items-center gap-1">
      {group.map(i => <button className={button + ' aria-pressed:bg-blue-100'} key={i} aria-pressed={i === index}
        onClick={() => pick(i)}>Path {i + 1}</button>)}
    </div>}
    <details>
      <summary className="cursor-pointer text-sm font-medium text-blue-700">Read the GQL for this count</summary>
      <p className={'my-2 ' + hint}>MATCH checks the Hub type and follows its two outgoing steps.
        WITH groups matches by Agent. Titles enter the display after counting.
        This is abbreviated, read-only notation for the query in RSX · RustScript.</p>
      <pre className={code} tabIndex={0}>{`MATCH (class:Iri {
  value: "http://id.loc.gov/ontologies/bibframe/Hub"
})
  <-[t:rdf:type]-(hub)
  -[r:bf:contribution]->(contribution)
  -[s:bf:agent]->(agent)
${distinct ? `WITH DISTINCT agent.id AS id, hub.id AS hub
RETURN id, count(hub) AS hubs` : `WITH agent.id AS id, agent.value AS agent,
     count(contribution.id) AS contributions
RETURN id, agent, contributions`}`}</pre>
    </details>
  </section>;
}

function Components({ data }: { data: HubsPage }) {
  return <section className={panel + ' space-y-3'}>
    <h3 className="font-semibold">Collections Components · Two BaseFrames</h3>
    <p className={hint}>Both queries start with the same walk. The second groups by Agent and Hub before counting by Agent.
      Across {num(data.agents)} Agents, {num(data.paths)} paths give {num(data.pairs)} distinct Agent–Hub pairs.
      The count changes for {num(data.changed)} Agents.</p>
    {data.components.map((c, i) => <details key={i} className="text-sm leading-6">
      <summary className="cursor-pointer font-semibold text-blue-800">{i ? 'Distinct Hubs' : 'Contribution paths'} · {c.path.filter(op => op === 'GroupBy').length} × GroupBy</summary>
      <p className="mt-2"><strong>Node</strong> · {num(c.rows)} rows in the result DataFrame</p>
      <p className="font-mono text-xs">{c.columns.map(f => f.name + ' ' + f.dtype).join(' · ')}</p>
      <p className="mt-2"><strong>Link</strong> · LazyFrame operations</p>
      <p className="font-mono text-xs leading-5">{c.link.join(' · ')}</p>
      <p className="mt-2"><strong>Path</strong> · Replay the stored Plan</p>
      <p className="font-mono text-xs leading-5">{c.path.join(' · ')}</p>
      <p className="mt-2">Node and replay share this fingerprint</p>
      <code className="break-all text-xs">{c.replay}</code>
    </details>)}
    <details><summary className="cursor-pointer text-sm font-semibold text-blue-800">Rust · Inspect Node, Link and Path</summary>
      <pre className={code} tabIndex={0}>{data.inspect}</pre>
    </details>
  </section>;
}

function Resource({ uri }: { uri: string }) {
  const prefix = 'http://id.loc.gov/';
  return uri.startsWith(prefix) ? <a className="inline-flex max-w-full items-center gap-1 text-blue-700 hover:underline"
    target="_blank" rel="noreferrer" href={uri.replace('http:', 'https:')}>
    <span>{uri.slice(prefix.length)}</span><ArrowTopRightOnSquareIcon className="size-3.5 shrink-0" />
  </a> : <span>{uri}</span>;
}

function Evidence({ agent, index, pick, hubClass }: { agent: Agent; index: number; pick: (index: number) => void; hubClass: string }) {
  const path = agent.paths[index];
  const n = agent.paths.length;
  return <section className={panel + ' space-y-3'} aria-label="Contribution evidence">
    <div className="flex flex-wrap items-center justify-between gap-2">
      <h3 className="text-lg font-semibold">{num(n)} contribution {n === 1 ? 'path' : 'paths'}</h3>
      <div className="flex items-center gap-2 text-sm">
        <button aria-label="Previous path" disabled={!index} className={button} onClick={() => pick(index - 1)}><ChevronLeftIcon className="size-4" /></button>
        <label>Path <select aria-label="Contributing path" className="rounded-md border-slate-300 py-1 text-sm"
          value={index} onChange={e => pick(Number(e.target.value))}>
          {agent.paths.map((_,i) => <option key={i} value={i}>{i+1}</option>)}
        </select> of {n}</label>
        <button aria-label="Next path" disabled={index + 1 === n} className={button} onClick={() => pick(index + 1)}><ChevronRightIcon className="size-4" /></button>
      </div>
    </div>
    <div className="rounded-lg bg-slate-50 p-3 text-sm" aria-live="polite">
      <p className={label}>{path.english ? 'Hub title · Studio translation into English' : 'Hub title · Catalog'}</p>
      <p className="mb-1 font-semibold">{path.english || path.title || 'Untitled Hub'}</p>
      {path.english && <p className="mb-2 text-slate-600">Catalog title · <cite>{path.title}</cite></p>}
      <p>Hub · <Resource uri={path.uri} /></p>
      <p>Agent · <Resource uri={agent.uri} /></p>
      {agent.authority && <p>Library of Congress name · <a className="text-blue-700 hover:underline"
        href={agent.authority} target="_blank" rel="noreferrer">{agent.name} ↗</a></p>}
    </div>
    <div className="overflow-x-auto">
      <table className="w-full text-left text-sm whitespace-nowrap">
        <caption className="pb-2 text-left text-slate-600">Stored triples for this path</caption>
        <thead><tr>{['Subject', 'Predicate', 'Object', 'Link ID'].map(k => <th key={k} className="pr-4 pb-1 font-medium">{k}</th>)}</tr></thead>
        <tbody className="font-mono text-xs">{[
          [path.hub, 'rdf:type', hubClass], [path.hub, 'bf:contribution', path.contribution], [path.contribution, 'bf:agent', agent.id],
        ].map(([s,p,o],i) => <tr className="border-t border-slate-200" key={p}>
          <td className="py-2 pr-4">{s}</td><td className="pr-4 text-teal-800">{p}</td>
          <td className="pr-4">{o}</td><td>{path.links[i]}</td>
        </tr>)}</tbody>
      </table>
    </div>
    <p className={hint}>The first Link confirms that <code>{path.hub}</code> is a Hub. The next two trace Contribution <code>{path.contribution}</code> to Agent <code>{agent.id}</code>.</p>
  </section>;
}

const fields = [
  ['Graph-local Node ID', 'Iri, BlankNode or Literal', 'IRI, blank node identifier or literal text', 'Literal datatype IRI', 'Optional language tag'],
  ['Graph-local Link ID', 'Subject Node ID', 'Object Node ID', 'Full predicate IRI'],
  ['Agent Node ID', 'Agent value', 'Count of contributing paths'],
];

function Schemas({ data }: { data: HubsPage }) {
  return <div className="space-y-4">
    <p className={hint}>Why group by identity? The Node table has {num(data.nodes)} distinct IDs but only {num(data.schemas[0][2].distinct)} distinct values. A literal and an IRI can share the same text. Distinct counts include null when present.</p>
    {data.schemas.map((schema, i) => <section className={panel} key={i}>
      <h3 className="mb-3 font-semibold">{['Node · hubs.nodes.parquet', 'Link · hubs.links.parquet', 'Result · GQL RETURN'][i]} · {num([data.nodes, data.links, data.agents][i])} rows</h3>
      <div className="overflow-x-auto"><table className="w-full text-left text-sm whitespace-nowrap tabular-nums">
        <thead><tr>{['Field','Polars type','Nulls','Distinct','Meaning'].map(k => <th key={k} className="pr-6 pb-2 font-medium text-slate-500">{k}</th>)}</tr></thead>
        <tbody>{schema.map((field,j) => <tr key={field.name} className="border-t border-slate-100">
          <td className="py-2 pr-6 font-mono text-blue-800">{field.name}</td><td className="pr-6 font-mono">{field.dtype}</td>
          <td className="pr-6">{num(field.nulls)}</td><td className="pr-6">{num(field.distinct)}</td><td>{fields[i][j]}</td>
        </tr>)}</tbody>
      </table></div>
    </section>)}
  </div>;
}

function Script({ script }: { script: string }) {
  const [full, show] = useState(false);
  const query = script.match(/    \/\/ Follow rdf:type[\s\S]+?runner\.run\(\)\?;/)?.[0].replace(/^    /gm, '') ?? script;
  const distinct = script.match(/fn distinct_hubs[\s\S]+?\n}/)?.[0];
  return <section className={panel + ' space-y-3'}>
    <div className="flex flex-wrap items-center justify-between gap-2">
      <h3 className="font-semibold">gds/examples/dataset_bf_rdf.rs</h3>
      <button className={button} onClick={() => show(!full)}>{full ? 'Show query only' : 'Show full example'}</button>
    </div>
    <p className={hint}>This RustScript uses the Kernel’s typed GQL API. Collect &amp; verify runs the fixed Parquet study locally and compares its evidence with this recording.</p>
    <pre tabIndex={0} className={code}>{full ? script : query}</pre>
    {!full && distinct && <>
      <p className={hint}>Now project distinct Agent–Hub pairs and count again.</p>
      <pre tabIndex={0} className={code}>{distinct}</pre>
    </>}
    <p className={hint}>Run the same study from the Organon root.</p>
    <pre tabIndex={0} className={code}>cargo run --locked -p gds --example dataset_bf_rdf -- --parquet</pre>
  </section>;
}
