'use client';

import Link from 'next/link';
import { useSearchParams } from 'next/navigation';
import { useEffect, useRef, useState } from 'react';
import { BookmarkIcon, FolderIcon, DocumentTextIcon } from '@heroicons/react/24/outline';

type Bookmark = { file: string; line?: number };
const key = 'organon.studio.source.bookmarks.v1';
const button = 'rounded-md border border-slate-300 bg-white px-2.5 py-1.5 text-sm font-medium hover:bg-slate-50 aria-pressed:border-blue-600 aria-pressed:bg-blue-50 aria-pressed:text-blue-800';
const link = 'text-blue-700 hover:underline';
const href = ({ file, line }: Bookmark) => '/runtime/source?' + new URLSearchParams({ file, ...(line && { line: String(line) }) });
const parent = (file: string) => file.slice(0, file.lastIndexOf('/') + 1);

function Files({ paths, file }: { paths: string[]; file: string }) {
  const [open, showFiles] = useState(false);
  const [folder, setFolder] = useState(parent(file));
  const [filter, search] = useState('');
  const [limit, show] = useState(60);
  const query = filter.trim().toLowerCase();
  const entries = query ? paths.filter(path => path.toLowerCase().includes(query))
    : [...new Set(paths.filter(path => path.startsWith(folder)).map(path => {
      const slash = path.indexOf('/', folder.length);
      return slash === -1 ? path : path.slice(0, slash + 1);
    }))];
  return <div className="min-w-0">
    {file && <button type="button" className={button + ' w-full @3xl/studio:hidden'}
      aria-expanded={open} aria-controls="source-files" onClick={() => showFiles(!open)}>
      {open ? 'Hide files' : 'Browse files'}
    </button>}
    <div id="source-files" className={'space-y-3 ' + (!file ? '' : open ? '@max-3xl/studio:mt-3' : 'hidden @3xl/studio:block')}>
      <input type="search" aria-label="Find source files" placeholder="Find a file or path" value={filter}
        className="w-full rounded-lg border-slate-300 text-sm" onChange={e => { search(e.target.value); show(60); }} />
      <div className="flex flex-wrap gap-1 text-xs [overflow-wrap:anywhere]">
        {query ? <span>{entries.length} matching files</span> : <>
          <button className={link} onClick={() => setFolder('')}>Organon /</button>
          {folder.split('/').filter(Boolean).map((name, i, all) => <button key={i} className={link}
            onClick={() => setFolder(all.slice(0, i + 1).join('/') + '/')}>{name} /</button>)}
        </>}
      </div>
      <ul className="max-h-52 space-y-0.5 overflow-auto text-sm @3xl/studio:max-h-[60vh]">
        {entries.slice(0, limit).map(path => <li key={path}>
          {path.endsWith('/') ? <button className="flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left hover:bg-slate-100"
            onClick={() => { setFolder(path); show(60); }}>
            <FolderIcon className="size-4 shrink-0 text-blue-600" />{path.slice(folder.length, -1)}
          </button> : <Link onClick={() => showFiles(false)} href={href({ file: path })} prefetch={false} aria-current={file === path ? 'page' : undefined}
            className="flex items-start gap-2 rounded-md px-2 py-1.5 [overflow-wrap:anywhere] hover:bg-slate-100 aria-[current=page]:bg-blue-50 aria-[current=page]:text-blue-800">
            <DocumentTextIcon className="mt-0.5 size-4 shrink-0 text-slate-500" />{query ? path : path.slice(folder.length)}
          </Link>}
        </li>)}
        {entries.length > limit && <li><button className={link} onClick={() => show(limit + 60)}>Show more</button></li>}
      </ul>
    </div>
  </div>;
}

function Reader({ file, source, marks, toggle }: {
  file: string; source: string; marks: Bookmark[]; toggle: (mark: Bookmark) => void;
}) {
  const params = useSearchParams();
  const line = Number(params.get('line'));
  const lines = source.replace(/\r?\n$/, '').split(/\r?\n/);
  const selected = Number.isInteger(line) && line > 0 && line <= lines.length;
  const panel = useRef<HTMLDivElement>(null);
  const [wrap, setWrap] = useState(false);
  const saved = new Set(marks.filter(m => m.file === file).map(m => m.line));
  useEffect(() => {
    const container = panel.current;
    const target = container?.querySelector<HTMLElement>('[aria-current="location"]');
    if (container && target) container.scrollTop = target.offsetTop - container.clientHeight / 3;
  }, [line]);
  function select(number: number) {
    window.history.replaceState(null, '', href({ file, line: number }));
  }
  function bookmark(number?: number) {
    const active = saved.has(number);
    const label = number ? 'line ' + number : 'file';
    return <button className={button + ' inline-flex items-center gap-1.5'} aria-pressed={active}
      onClick={() => toggle({ file, line: number })}>
      <BookmarkIcon className={'size-4' + (active ? ' fill-current' : '')} />
      {active ? 'Saved ' : 'Bookmark '}{label}
    </button>;
  }
  return <article className="min-w-0 space-y-3">
    <h2 className="font-mono text-sm font-semibold [overflow-wrap:anywhere]">{file}</h2>
    <div className="flex flex-wrap items-center gap-2">
      {bookmark()}{selected && bookmark(line)}
      <button className={button} aria-pressed={wrap} onClick={() => setWrap(!wrap)}>Wrap</button>
      <form className="flex items-center gap-1" onSubmit={event => {
        event.preventDefault();
        select(Number(new FormData(event.currentTarget).get('number')));
      }}>
        <input className="w-24 rounded-md border-slate-300 px-2 py-1.5 text-sm" name="number" type="number" min={1} max={lines.length}
          aria-label="Go to line" required placeholder="Line" />
        <button className={button}>Go</button>
      </form>
    </div>
    <p className="text-xs text-slate-600">{lines.length} lines · {source.startsWith('// Generated by') ? 'Generated · ' : ''}
      {params.has('line') && !selected ? 'That line is outside this file.' : 'Select a line number to bookmark it.'}</p>
    <div ref={panel} tabIndex={0} aria-label="Source code" role="region"
      className="relative max-h-[65vh] overflow-auto rounded-xl bg-slate-950 py-2 font-mono text-[13px] leading-6 text-slate-100">
      <div className={wrap ? 'w-full' : 'w-max min-w-full'}>
        {lines.map((text, i) => <div key={i} className={'flex ' + (i + 1 === line ? 'bg-blue-900' : 'hover:bg-slate-900')}>
          <button aria-label={'Select line ' + (i + 1)} aria-current={i + 1 === line ? 'location' : undefined}
            className={'sticky left-0 w-14 shrink-0 self-start bg-slate-900 pr-3 text-right select-none hover:text-white aria-[current=location]:bg-blue-800 ' +
              (saved.has(i + 1) ? 'text-amber-300' : 'text-slate-400')}
            onClick={() => select(i + 1)}>{i + 1}</button>
          <code className={'px-3 ' + (wrap ? 'min-w-0 whitespace-pre-wrap [overflow-wrap:anywhere]' : 'whitespace-pre')}>{text}</code>
        </div>)}
      </div>
    </div>
  </article>;
}

export function SourceBrowser({ paths, file, source, saved }: {
  paths: string[]; file: string; source: string | null; saved: boolean;
}) {
  const [marks, setMarks] = useState<Bookmark[]>([]);
  const [warning, warn] = useState('');
  useEffect(() => {
    function load() {
      try {
        const items = JSON.parse(localStorage.getItem(key) ?? '[]');
        setMarks(items.filter((item: Bookmark) => typeof item?.file === 'string' &&
          (item.line === undefined || Number.isSafeInteger(item.line))));
      } catch { warn('Could not read local bookmarks.'); }
    }
    load();
    window.addEventListener('storage', load);
    return () => window.removeEventListener('storage', load);
  }, []);
  function toggle(mark: Bookmark) {
    const remaining = marks.filter(m => href(m) !== href(mark));
    const next = marks.length === remaining.length ? [mark, ...marks] : remaining;
    try {
      localStorage.setItem(key, JSON.stringify(next));
      setMarks(next);
      warn('');
    } catch { warn('Could not save bookmarks in this browser.'); }
  }
  return <>
    {warning && <p role="alert" className="text-amber-800">{warning}</p>}
    {saved ? <section className="space-y-4">
      <h2 className="text-xl font-semibold">Bookmarks</h2>
      <p className="text-sm text-slate-600">Saved in this browser for this Studio address. Line numbers stay fixed as files change.</p>
      {!marks.length ? <p><Link href="/runtime/source" className={link}>Browse source</Link> to save a file or a line.</p> :
        <ul className="divide-y divide-slate-200">{marks.map(mark => <li key={href(mark)} className="flex flex-wrap items-center justify-between gap-2 py-3">
          <Link prefetch={false} className={link + ' font-mono text-sm [overflow-wrap:anywhere]'} href={href(mark)}>
            {mark.file}{mark.line && ':' + mark.line}
          </Link>
          <button className={button} onClick={() => toggle(mark)}>Remove</button>
        </li>)}</ul>}
    </section> :
      <div className="grid min-w-0 gap-5 @3xl/studio:grid-cols-[15rem_minmax(0,1fr)]">
        <Files paths={paths} file={file} />
        {source !== null ? <Reader key={file} file={file} source={source} marks={marks} toggle={toggle} />
          : file ? <p role="alert">Source unavailable. Choose a file in the checkout under 512 KiB.</p>
          : <section className="space-y-3 rounded-xl border border-slate-200 p-5">
            <h2 className="text-xl font-semibold">Organon source</h2>
            <p className="text-sm leading-6 text-slate-600">Browse {paths.length.toLocaleString('en-US')} source paths in the local checkout. This view includes uncommitted work.</p>
            <p className="text-sm">Start with the <Link className={link} href={href({ file: 'model/examples/studio.ts' })}>Studio Application Idea</Link> or
              {' '}<Link className={link} href="/runtime/map">follow a Plugin through the code map</Link>.</p>
          </section>}
      </div>}
  </>;
}
