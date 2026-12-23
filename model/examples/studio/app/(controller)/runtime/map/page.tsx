import Link from 'next/link';
import { headers } from 'next/headers';
import { runtimeContract } from '@/model/runtime-contract';
import { topics } from '@/model/code-map';
import { localHost } from '@/model/monitor';
import { locate, workspace } from '@/model/source';
import { RuntimeNav } from '@/graphics/runtime-nav';
import { H1 } from '@/runtime/ui';

export const metadata = { title: 'Code map' };
const groups = [...new Set(topics.map(t => t.group))];
const link = 'font-medium text-blue-700 hover:underline';

export default async function CodeMap({ searchParams }: { searchParams: Promise<{ topic?: string; scope?: string; model?: string }> }) {
  const query = await searchParams;
  const contract = runtimeContract(query.model);
  const model = contract?.model;
  const topic = contract?.topic ?? (query.model ? 'evidence' : query.topic);
  const scope = query.scope;
  const current = topics.find(t => t.id === topic) ?? topics[0];
  const repo = localHost((await headers()).get('host')) ? await workspace().catch(() => null) : null;
  const files = new Set(current.sections.flatMap(s => s.steps.map(step => step.file)));
  const packages = [...new Set([...files].map(path => path.split('/')[0]))];
  const selected = packages.find(name => name === scope);
  const sections = current.sections.map(s => ({
    ...s, steps: s.steps.filter(step => !selected || step.file.startsWith(selected + '/')),
  })).filter(s => s.steps.length);
  const sources = new Map(await Promise.all([...files].map(async file => [file, await repo?.read(file) ?? null] as const)));
  return <main className="mx-auto w-full max-w-6xl space-y-5">
    <H1 className="text-3xl font-semibold">Organon Runtime</H1>
    <RuntimeNav active="Code map" />
    <div className="grid gap-6 @3xl/studio:grid-cols-[11rem_minmax(0,1fr)]">
      <nav aria-label="Code map" className="space-y-4">
        {groups.map(group => <div key={group}>
          <h2 className="mb-1 px-2 text-xs font-semibold uppercase tracking-wider text-slate-500">{group}</h2>
          <div className="flex flex-wrap @3xl/studio:flex-col">
            {topics.filter(t => t.group === group).map(t => <Link key={t.id} href={'/runtime/map?topic=' + t.id}
              prefetch={false} aria-current={current === t ? 'page' : undefined}
              className="rounded-md px-2 py-1 text-sm hover:bg-slate-50 aria-[current=page]:bg-blue-50 aria-[current=page]:font-semibold aria-[current=page]:text-blue-800">
              {t.name}
            </Link>)}
          </div>
        </div>)}
      </nav>
      <article className="min-w-0 space-y-6">
        <header className="space-y-2">
          <div className="flex flex-wrap items-baseline justify-between gap-2">
            <h2 className="text-2xl font-semibold">{current.name}</h2>
            {current.href && <Link href={current.href} prefetch={false} className={link + ' text-sm'}>Open {current.name} →</Link>}
          </div>
          {model && <p className="text-sm text-slate-600">Kernel model · <code className="[overflow-wrap:anywhere]">{model}</code>
            {' '}<Link href={'/generator?model=' + encodeURIComponent(model)} prefetch={false} className={link}>Inspect in Generator →</Link>
          </p>}
          <p className="leading-6 text-slate-600">{current.summary}</p>
          {current.methods && <div className="flex flex-wrap items-center gap-2 text-xs">
            <span className="text-slate-600">Inspect in Generator</span>
            {current.methods.map(id => <Link key={id} href={'/generator?operation=' + id} prefetch={false}
              className={link + ' rounded bg-blue-50 px-2 py-1 font-mono [overflow-wrap:anywhere]'}>{id}</Link>)}
          </div>}
          {!repo && <p className="text-sm text-amber-800">Open Studio on localhost in the Organon checkout to read source files.</p>}
        </header>
        {packages.length > 1 && <nav aria-label="Filter by package" className="flex flex-wrap gap-1 text-xs">
          {['All packages', ...packages].map((name, i) => <Link key={name} prefetch={false}
            href={{ pathname: '/runtime/map', query: { topic: current.id, model, ...(i && { scope: name }) } }}
            aria-current={selected === (i ? name : undefined) ? 'true' : undefined}
            className="rounded-md border border-slate-200 px-3 py-1.5 hover:bg-slate-50 aria-current:bg-slate-800 aria-current:text-white">
            {name}
          </Link>)}
        </nav>}
        {sections.map(({ title, steps }) => <section key={title}>
          <h3 className="mb-2 font-semibold">{title}</h3>
          <ol className="divide-y divide-slate-200 rounded-xl border border-slate-200">
            {steps.map(({ file, anchor, note }, i) => {
              const at = locate(sources.get(file) ?? null, anchor);
              const path = file + (at?.line ? ':' + at.line : '');
              return <li key={file + anchor} className="flex gap-3 p-3 text-sm">
                <span className="w-5 shrink-0 text-center font-mono text-slate-500">{i + 1}</span>
                <div className="min-w-0 space-y-1">
                  <p>{note}</p>
                  <div className="flex flex-wrap items-baseline gap-x-2 text-xs [overflow-wrap:anywhere]">
                    {at ? <Link prefetch={false} className={link + ' font-mono'}
                      href={{ pathname: '/runtime/source', query: { file, line: at.line ?? 1 } }}>{path}</Link>
                      : <code>{file}</code>}
                    {at?.generated && <span className="text-teal-800">Generated</span>}
                    {repo && !at && <span className="text-amber-800">File unavailable</span>}
                    {at && !at.line && <span className="text-amber-800">Anchor moved</span>}
                  </div>
                </div>
              </li>;
            })}
          </ol>
        </section>)}
      </article>
    </div>
  </main>;
}
