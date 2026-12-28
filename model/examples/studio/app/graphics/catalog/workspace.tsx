import type { Workspace } from '@/model/catalog';
import { widgetHref } from '@/data/directory/studio-links';
import Link from 'next/link';
import { useRouter, useSearchParams } from 'next/navigation';
import { useEffect, useRef, useState } from 'react';
import {
  ArrowTopRightOnSquareIcon, ChevronRightIcon, CodeBracketIcon, CubeIcon, FolderIcon, FolderOpenIcon,
  MagnifyingGlassIcon, Squares2X2Icon, XMarkIcon, CommandLineIcon, CubeTransparentIcon, CircleStackIcon,
} from '@heroicons/react/24/outline';
import { entryHref, methodHref, runtimeHref } from '@/data/directory/entries';
import { action, eyebrow, findMethods, methodGroups, relatedMethods, type Directory, type Member, type Plugin } from './entries';
import { DirectorySeal, Relationships, SourceMark } from './relationships';
import { branches, branchHref, KernelCatalog } from './kernel';

const icons = { operations: CommandLineIcon, components: CubeTransparentIcon, resources: CircleStackIcon };
const small = eyebrow + ' text-slate-500';
const primary = 'inline-flex items-center gap-2 rounded-lg bg-blue-700 px-3 py-2 text-sm font-semibold text-white hover:bg-blue-800';
const item = 'flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left text-sm hover:bg-slate-100 aria-[current=page]:bg-blue-100 aria-[current=page]:font-semibold aria-[current=page]:text-blue-800';

type Navigate = (path: string) => void;
const pluginHref = (id: string) => '/catalog?plugin=' + encodeURIComponent(id);
const sourceHref = (source: string) => '/catalog?source=' + encodeURIComponent(source);

function CatalogTree({ model, plugin, method, navigate, filtering, kernel }: {
  model: Directory; plugin?: Plugin; method?: Member; navigate: Navigate;
  filtering: boolean; kernel: Workspace['kernel'];
}) {
  const [sections, setSections] = useState<string[]>([plugin?.section ?? 'Design']);
  const [expanded, setExpanded] = useState<string[]>(plugin ? [plugin.id] : []);
  const tree = useRef<HTMLElement>(null);
  useEffect(() => {
    if (!plugin) return;
    setSections(ids => ids.includes(plugin.section) ? ids : [...ids, plugin.section]);
    setExpanded(ids => ids.includes(plugin.id) ? ids : [...ids, plugin.id]);
  }, [plugin, method]);
  useEffect(() => {
    const active = tree.current?.querySelector<HTMLElement>('[aria-current=page]');
    if (active && tree.current) {
      const container = tree.current;
      const offset = active.getBoundingClientRect().top - container.getBoundingClientRect().top;
      if (offset < 0 || offset + active.offsetHeight > container.clientHeight) {
        container.scrollTop += offset - container.clientHeight / 2;
      }
    }
  }, [plugin, method, expanded, sections]);
  return <nav ref={tree} aria-label="Catalog tree" className="max-h-80 space-y-2 overflow-y-auto p-3 @[54rem]/studio:max-h-[44rem]">
    <button onClick={() => navigate('/catalog')} aria-current={!plugin && !filtering && !kernel ? 'page' : undefined} className={item}>
      <Squares2X2Icon className="size-5 text-blue-700" />{model.application.name}
      <span className="ml-auto text-xs text-slate-500">{model.plugins.length}</span>
    </button>
    {[...new Set(model.plugins.map(p => p.section))].map(section => <div key={section}>
      <button className={small + ' flex w-full items-center gap-2 rounded px-2 py-2 hover:bg-slate-100'}
        aria-expanded={sections.includes(section)} onClick={() => setSections(sections.includes(section)
          ? sections.filter(s => s !== section) : [...sections, section])}>
        <ChevronRightIcon strokeWidth={2.5} className={'size-3.5 ' + (sections.includes(section) ? 'rotate-90' : '')} />
        {section}
      </button>
      {sections.includes(section) && model.plugins.filter(p => p.section === section).map(p => {
        const open = expanded.includes(p.id);
        const Folder = open ? FolderOpenIcon : FolderIcon;
        const children = model.methods.filter(m => m.plugin === p.id);
        return <div key={p.id}>
          <div className="flex items-center">
            <button aria-label={(open ? 'Collapse ' : 'Expand ') + p.name} aria-expanded={open}
              className="rounded py-2 pl-1 text-slate-500 hover:bg-blue-100"
              onClick={() => setExpanded(open ? expanded.filter(id => id !== p.id) : [...expanded, p.id])}>
              <ChevronRightIcon strokeWidth={2.5} className={'size-3.5 transition-transform ' + (open ? 'rotate-90' : '')} />
            </button>
            <button className={item} aria-current={p === plugin && !method ? 'page' : undefined} onClick={() => navigate(pluginHref(p.id))}>
              <Folder className="size-4 shrink-0 fill-blue-50 text-blue-600" />
              {p.name}<span className="ml-auto text-xs tabular-nums text-slate-500">{children.length}</span>
            </button>
          </div>
          {open && <div className="ml-[33px] border-l border-slate-200 pl-2">
            {children.map(m => <button key={m.id} className={item + ' font-mono text-xs'} aria-current={method === m ? 'page' : undefined}
              onClick={() => navigate(methodHref(m.id))}>
              <CodeBracketIcon className="size-4 text-slate-500" />{m.name}
            </button>)}
          </div>}
        </div>;
      })}
    </div>)}
    <div className="border-t border-slate-200 pt-4">
      <h3 className={small + ' mb-2 px-2'}>Kernel · Form Catalog</h3>
      {(Object.keys(branches) as (keyof typeof branches)[]).map(branch => {
        const Icon = icons[branch];
        return <Link key={branch} href={branchHref(branch, !!kernel?.saved)} prefetch={false}
          aria-current={kernel?.branch === branch ? 'page' : undefined} className={item}>
          <Icon className="size-4 text-blue-700" />{branches[branch]}
        </Link>;
      })}
    </div>
  </nav>;
}

function Members({ members, navigate }: { members: Member[]; navigate: Navigate }) {
  return <div className="divide-y divide-slate-100 overflow-hidden rounded-lg border border-slate-200">
    {members.map(m => <button className="group flex w-full items-center gap-2 px-4 py-3 text-left hover:bg-blue-50" key={m.id}
      onClick={() => navigate(methodHref(m.id))}>
      <div className="min-w-0 grow">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <code className="font-semibold text-blue-800 [overflow-wrap:anywhere]">{m.id}</code>
          <SourceMark name={m.source} />
        </div>
        <p className="mt-1 text-sm leading-5 text-slate-600">{m.description}</p>
      </div>
      <ChevronRightIcon className="size-4 shrink-0 text-slate-400 group-hover:text-blue-700" />
    </button>)}
  </div>;
}

function MethodDetails({ method, model, navigate }: { method: Member; model: Directory; navigate: Navigate }) {
  const { peers, contracts } = relatedMethods(model.methods, method);
  function links(items: Member[]) {
    return <div className="flex flex-wrap gap-2">{items.map(m => <button key={m.id} onClick={() => navigate(methodHref(m.id))}
      className="break-all rounded-md bg-blue-50 px-2 py-1.5 font-mono text-xs text-blue-800 hover:bg-blue-100">{m.id}</button>)}</div>;
  }
  return <>
    <div className="divide-y divide-slate-200 rounded-lg border border-slate-200 px-4">
      <div className="flex flex-wrap items-center justify-between gap-2 py-3">
        <p className={small}>Declared source</p>
        <button onClick={() => navigate(sourceHref(method.source))} className="flex items-center gap-1 hover:underline">
          <SourceMark name={method.source} /><ChevronRightIcon className="size-3.5" />
        </button>
      </div>
      <Link prefetch={false} className={action + ' w-full justify-between py-3'} href={runtimeHref(method.id)}>
        Inspect Runtime binding <ChevronRightIcon className="size-4"/>
      </Link>
      {!!contracts.length && <Link prefetch={false} className={action + ' w-full justify-between py-3'}
        href={'/monitor?watch=' + method.id}>Watch Kernel calls <ChevronRightIcon className="size-4"/></Link>}
      {contracts.map(({ api, model, shared }) => <div key={model} className="space-y-2 py-4">
        <p className={small}>{api}</p>
        <Link href={'/runtime/map?model=' + model} className={action + ' break-all font-mono text-xs'}>{model}
          <ArrowTopRightOnSquareIcon className="size-4 shrink-0" /></Link>
        {!!shared.length && <><p className="text-sm text-slate-600">Other methods using this contract</p>{links(shared)}</>}
      </div>)}
    </div>
    {!!method.widgets.length && <section className="space-y-2">
      <h3 className="font-semibold">Related widgets</h3>
      {method.widgets.map(w => <Link key={w.id} prefetch={false} className={action + ' block'}
        href={widgetHref({ widget: w.id })}>{w.name} →</Link>)}
    </section>}
    {!!peers.length && <div className="space-y-2">
      <h3 className="font-semibold">Same name in other Plugins</h3>
      {links(peers)}
      {method.name === 'collect' && <Link className={action} href="/catalog?view=gql&query=counts">Count shared methods →</Link>}
    </div>}
    <details className="rounded-lg border border-slate-200">
      <summary className="cursor-pointer p-3 font-semibold">Example request · TSJSON</summary>
      <pre className="max-h-80 overflow-auto rounded-b-lg bg-slate-950 p-4 text-xs leading-5 text-slate-100">{method.example}</pre>
    </details>
  </>;
}

export function CatalogWorkspace({ studio: model, kernel }: Workspace) {
  const router = useRouter();
  const params = useSearchParams();
  const initial = kernel?.initialFrame ?? params.get('q') ?? '';
  const [query, search] = useState(initial);
  useEffect(() => { search(initial); }, [initial]);
  const [showTree, toggle] = useState(false);
  const source = params.get('source') ?? '';
  const method = model.methods.find(m => m.id === params.get('method'));
  const plugin = model.plugins.find(p => p.id === (method?.plugin ?? params.get('plugin')));
  const path = method?.path ?? plugin?.path ?? model.application.path;
  const members = model.methods.filter(m => m.plugin === plugin?.id);
  const groups = methodGroups(model.methods);
  const set = params.get('set');
  const group = groups.find(g => g.id === (set === 'direct' ? 'collections' : set));
  const subset = source && plugin ? members : group?.items ?? model.methods;
  const found = findMethods(subset, query, source);
  const filtering = !!(query || source || group);
  const missing = (params.has('method') && !method) || (params.has('plugin') && !plugin);
  const Icon = method ? CodeBracketIcon : CubeIcon;

  const top = useRef<HTMLDivElement>(null);
  function filterMethods(methodSet: string, methodSource: string) {
    const url = new URL('/catalog', location.origin);
    if (query) url.searchParams.set('q', query);
    if (methodSet) url.searchParams.set('set', methodSet);
    if (methodSource) url.searchParams.set('source', methodSource);
    if (plugin && source && !methodSet) url.searchParams.set('plugin', plugin.id);
    window.history.pushState(null, '', url);
    toggle(false);
  }
  function navigate(href: string) {
    if (kernel) return router.push(href);
    if (top.current && top.current.getBoundingClientRect().top < 0) top.current.scrollIntoView();
    // Preserve a search when following a result and going Back.
    const previous = new URL(location.href);
    if (query) previous.searchParams.set('q', query);
    else previous.searchParams.delete('q');
    if (previous.href !== location.href) window.history.replaceState(null, '', previous);
    search('');
    toggle(false);
    if (href !== location.pathname + location.search) window.history.pushState(null, '', href);
  }
  function openPlugin(id: string) { navigate(pluginHref(id)); }
  return <div ref={top} className="scroll-mt-4 overflow-hidden rounded-xl border border-slate-200 bg-white text-sm shadow-sm">
    <div className="flex flex-wrap items-center gap-3 border-b border-slate-200 bg-slate-50/70 p-3">
      <div className="relative min-w-0 flex-1 basis-60">
        <MagnifyingGlassIcon className="absolute left-3 top-2.5 size-5 text-slate-500" />
        <input type="search" aria-label={kernel ? 'Search ' + branches[kernel.branch] : 'Search Plugin methods'} value={query} onChange={e => { search(e.target.value); toggle(false); }}
          placeholder={kernel ? 'Search ' + branches[kernel.branch].toLowerCase() : 'Find a method, path or Kernel model'} className="h-10 w-full rounded-lg border-slate-300 pl-10 text-sm" />
      </div>
      {!kernel && <>
        <select aria-label="Method group" value={group?.id ?? ''}
          onChange={event => filterMethods(event.target.value, source)} className="h-10 rounded-lg border-slate-300 text-sm">
          <option value="">Method group</option>
          {groups.map(g => <option key={g.id} value={g.id}>{g.label}</option>)}
        </select>
        <select aria-label="Method source" value={source} onChange={event => filterMethods(group?.id ?? '', event.target.value)}
          className="h-10 rounded-lg border-slate-300 text-sm">
          <option value="">All sources</option>
          {[...new Set(model.methods.map(m => m.source))].sort().map(name => <option key={name}>{name}</option>)}
        </select>
      </>}
      <button className={action + ' @[54rem]/studio:hidden'} aria-expanded={showTree} onClick={() => toggle(!showTree)}>
        <FolderOpenIcon className="size-5" />Browse tree
      </button>
    </div>
    <div className="grid @[54rem]/studio:grid-cols-[15.5rem_minmax(0,1fr)]">
      <div className={'border-slate-200 bg-slate-50/60 @[54rem]/studio:block @[54rem]/studio:border-r ' + (showTree ? 'border-b' : 'hidden')}>
        <CatalogTree model={model} plugin={filtering || kernel ? undefined : plugin} method={filtering || kernel ? undefined : method}
          filtering={filtering} kernel={kernel} navigate={navigate} />
      </div>
      <article className="min-w-0 space-y-5 p-4 @[40rem]/studio:p-6">
        {kernel ? <KernelCatalog model={kernel} query={query} setQuery={search} /> : filtering ? <>
          <div className="flex flex-wrap items-center justify-between gap-2">
            <h2 className="text-lg font-semibold">{source && plugin && plugin.name + ' · '}{group?.label ?? ((source || 'All') + ' methods')} <span className="ml-1 text-sm font-normal text-slate-500" aria-live="polite">{found.length} of {model.methods.length}</span></h2>
            <button className={action} onClick={() => navigate('/catalog')}><XMarkIcon className="size-4" />Clear filters</button>
          </div>
          {group?.id === 'shared' && <p className="text-slate-600">Each method below shares a Kernel contract with at least one other method. Open a method to see which one.</p>}
          {found.length ? <Members members={found} navigate={navigate} /> : <p role="status">No matching methods. Try another source or name.</p>}
        </> : missing ? <p role="alert">This Directory entry is not installed. <button className={action} onClick={() => navigate('/catalog')}>Return to Directory</button></p>
        : plugin ? <>
          <nav aria-label="Directory path" className="flex flex-wrap items-center gap-2 text-sm text-slate-500">
            <button onClick={() => navigate('/catalog')} className="hover:text-blue-700">{model.application.name}</button>
            <ChevronRightIcon className="size-3" /><button onClick={() => openPlugin(plugin.id)} className="hover:text-blue-700">{plugin.name}</button>
            {method && <><ChevronRightIcon className="size-3" /><span>{method.name}</span></>}
            <Link className={action + ' ml-auto'} href={entryHref(path)}>Open in Query <ArrowTopRightOnSquareIcon className="size-4" /></Link>
          </nav>
          <header className="space-y-3 border-b border-slate-200 pb-5">
            <div className="flex items-center gap-3">
              <span className="rounded-xl bg-blue-50 p-2.5 text-blue-700"><Icon className="size-6" /></span>
              <div className="min-w-0">
                <p className={small}>{method ? 'Method' : plugin.section + ' · Plugin'}</p>
                <h2 className="text-2xl font-semibold tracking-tight [overflow-wrap:anywhere]">{method?.id ?? plugin.name}</h2>
              </div>
            </div>
            <p className="leading-6 text-slate-600">{method?.description ?? plugin.description}</p>
            <Link className="inline-block break-all font-mono text-xs text-slate-600 hover:text-blue-700" href={entryHref(path)}>{path}</Link>
            <div className="flex flex-wrap items-center gap-x-5 gap-y-2">
              {method?.frameCollector && <Link href={'/monitor?method=' + method.id} className={primary}>Try in Monitor →</Link>}
              <Link className={action} href={plugin.href}>Open {plugin.name} →</Link>
              <Link className={action} href={'/catalog/grammar?name=' + (method?.id ?? plugin.id)}>Parse name →</Link>
              <Link className={action} href={'/model?plugin=' + plugin.id}>Inspect MVC →</Link>
              <Link className={action} href={'/runtime/map?topic=' + plugin.id}>Runtime map →</Link>
            </div>
          </header>
          {method ? <MethodDetails key={method.id} method={method} model={model} navigate={navigate} />
            : <div className="space-y-3">
            {plugin.components.map(child => <Link key={child.id} href={child.href} className={action}>
              Component · {plugin.id}.{child.id} →
            </Link>)}
            <h3 className="font-semibold">Methods · {members.length}</h3>
              <Members members={members} navigate={navigate} />
            </div>}
          </> : <>
            <header className="relative isolate overflow-hidden rounded-xl bg-gradient-to-br from-[#101e40] via-[#183772] to-[#075878] p-5 text-white @[40rem]/studio:pr-48">
              <DirectorySeal directory={model} />
              <p className={eyebrow + ' text-teal-200'}>Application</p>
              <h2 className="mt-1 text-2xl font-semibold tracking-tight">{model.application.name}</h2>
              <div className="mt-2 flex flex-wrap items-baseline gap-x-4 gap-y-1 text-sm text-blue-100">
                <span><strong className="text-white">{model.plugins.length}</strong> Plugins</span>
                <button onClick={() => navigate('/catalog?set=all')} className="hover:underline"><strong className="text-white">{model.methods.length}</strong> methods</button>
                <Link className="font-medium text-teal-200 hover:underline" href={entryHref(path)}>Open in Query →</Link>
              </div>
            </header>
            <Relationships directory={model} openPlugin={openPlugin}
              openSource={(name, owner) => navigate(sourceHref(name) + (owner ? '&plugin=' + encodeURIComponent(owner) : ''))} />
        </>}
      </article>
    </div>
  </div>;
}
