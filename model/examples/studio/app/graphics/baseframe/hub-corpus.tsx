import { useEffect, useRef, useState } from 'react';
import { ArrowLeftIcon, ArrowRightIcon, MagnifyingGlassIcon } from '@heroicons/react/24/outline';
import type { CorpusPage, CorpusQuery } from '@/data/pinakes/hub-corpus';
import { findMentions } from '@/(controller)/baseframe/actions';
import { CountBars } from '@sdk/graphics/chart/count-bars';
import { HubCatalog } from './hubs';

const names = { titles: 'Titles', variants: 'Variant titles', headings: 'MARC headings', citations: 'Citations' };
const fields = Object.keys(names) as CorpusQuery['fields'];
const num = (n: number) => n.toLocaleString('en-US');
const label = 'text-xs font-semibold uppercase tracking-widest text-slate-500';
const link = 'font-medium text-blue-700 hover:underline disabled:text-slate-400';
const panel = 'min-w-0 rounded-xl border border-slate-200 bg-white';
const plural = (n: number, noun: string) => num(n) + ' ' + noun + (n === 1 ? '' : 's');

function Frequencies({ data, choose }: { data: CorpusPage; choose: (word: string) => void }) {
  return <section className={panel + ' p-5'} aria-label="Word frequencies">
    <h3 className="font-semibold">Frequent words</h3>
    <p className="mt-1 text-xs leading-5 text-slate-600">Top ten with four or more letters. Select a word to see it in context.</p>
    <div className="mt-3">
      <CountBars label="Word counts" selected={data.query.word.toLowerCase()} onSelect={choose}
        items={data.frequent.map(([term, count]) => ({ id: term, label: term, count }))} />
    </div>
    <p className="mt-4 border-t border-slate-200 pt-3 text-xs leading-5 text-slate-600">
      {num(data.tokens)} word tokens · {num(data.distinct)} distinct forms across {num(data.documents)} text entries.
    </p>
  </section>;
}

function Concordance({ data, open, turn }: {
  data: CorpusPage; open: (id: string) => void; turn: (page: number) => void;
}) {
  const { query, matches, hubs, rows, pageSize } = data;
  const start = query.page * pageSize;
  return <section className={panel + ' overflow-hidden'} aria-label="Concordance">
    <header className="flex flex-wrap items-center justify-between gap-3 bg-slate-900 px-5 py-4 text-white">
      <div>
        <p className="text-xs font-semibold uppercase tracking-widest text-teal-200">Concordance</p>
        <h3 className="mt-1 font-serif text-3xl">{query.word}</h3>
      </div>
      <p role="status" className="text-base tabular-nums">{plural(matches, 'mention')} · {plural(hubs, 'Hub')}</p>
    </header>
    {matches > 0 ? <p className="border-b border-slate-200 bg-slate-50 px-5 py-3 text-sm text-slate-600">
      Each highlighted word counts once. The same Hub can appear in several fields.
    </p> : <p className="p-5">No matches in this selection. Try another word, include more fields or clear the language filter.</p>}
    <ol className="divide-y divide-slate-200">
      {rows.map(row => <li key={[row.id, row.field, row.ordinal, row.start].join('/')} className="space-y-2 px-5 py-4">
        <div className="flex flex-wrap items-baseline justify-between gap-2">
          <span className={label}>{names[row.field]} · Entry {row.ordinal + 1}</span>
          <button type="button" onClick={() => open(row.id)} className={link + ' inline-flex items-center gap-1 text-xs'}>
            Open Hub {row.id}<ArrowRightIcon className="size-3.5" /></button>
        </div>
        <p className="whitespace-pre-wrap font-serif text-lg leading-7 text-slate-900" dir="auto">
          {row.before}<mark title={'UTF-8 bytes [' + row.start + ', ' + row.end + ')'} className="rounded bg-amber-200 px-0.5 font-semibold text-amber-950">{row.match}</mark>{row.after}
        </p>
        {row.field !== 'titles' && <p className="text-xs leading-5 text-slate-500">Catalog title · {row.title}</p>}
      </li>)}
    </ol>
    {matches > pageSize && <div className="flex items-center justify-between gap-2 border-t border-slate-200 p-4">
      <button className={link} disabled={query.page === 0} onClick={() => turn(query.page - 1)}>Previous</button>
      <span className="text-xs tabular-nums">{num(start + 1)}–{num(start + rows.length)} of {num(matches)}</span>
      <button className={link} disabled={start + rows.length >= matches} onClick={() => turn(query.page + 1)}>Next</button>
    </div>}
  </section>;
}

export function HubCorpus({ initialWord, remember }: { initialWord: string; remember: (word: string) => void }) {
  const [input, edit] = useState(initialWord);
  const [query, submit] = useState<CorpusQuery>({ fields, word: initialWord, english: false, page: 0 });
  const [data, show] = useState<CorpusPage>();
  const [hub, open] = useState<string>();
  const [error, fail] = useState('');
  const [busy, wait] = useState(true);
  const top = useRef<HTMLDivElement>(null);
  useEffect(() => {
    let active = true;
    wait(true);
    fail('');
    findMentions(query).then(reply => {
      if (!active) return;
      if (reply.ok) show(reply.page);
      else fail(reply.error.message);
    }, () => { if (active) fail('Could not read the catalog. Check the Kernel connection and retry.'); })
      .finally(() => { if (active) wait(false); });
    return () => { active = false; };
  }, [query]);

  function search(word: string) {
    edit(word);
    submit({ ...query, word, page: 0 });
    remember(word);
  }
  function inspect(id?: string) {
    open(id);
    top.current?.scrollIntoView({ block: 'start' });
  }
  return <div ref={top} className="scroll-mt-3 space-y-4 text-sm">
    {hub ? <>
      <button className={link + ' inline-flex items-center gap-2'} onClick={() => inspect()}>
        <ArrowLeftIcon className="size-4" /> Back to “{query.word}” in context</button>
      <HubCatalog key={hub} initialHub={hub} />
    </> : <>
      <fieldset className={panel + ' space-y-4 p-5'} disabled={busy}>
        <div className="flex flex-wrap items-end justify-between gap-4">
          <div className="min-w-0 flex-1 basis-80">
            <h3 className="text-lg font-semibold">Read the catalog as a corpus</h3>
            <p className="mt-1 text-slate-600">Find a whole word in the original catalog text. Capitalization is ignored.</p>
          </div>
          <form className="flex w-full min-w-0 gap-2 sm:w-auto" onSubmit={e => { e.preventDefault(); search(input.trim()); }}>
            <input aria-label="Corpus word" type="search" className="min-w-0 flex-1 rounded-lg border-slate-300 text-sm"
              maxLength={80} value={input} onChange={e => edit(e.target.value)} required />
            <button className="inline-flex items-center gap-2 rounded-lg bg-blue-700 px-4 py-2 font-semibold text-white hover:bg-blue-800 disabled:opacity-60"
              disabled={!input.trim()}><MagnifyingGlassIcon className="size-4" />Find word</button>
          </form>
        </div>
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
            <span className={label}>Try</span>
            {['Hegel', 'Mathematics', 'Bach', 'Philosophy'].map(word =>
              <button key={word} className={link} onClick={() => search(word)}>{word}</button>)}
          </div>
          <label className="flex items-center gap-2">
            <input type="checkbox" className="rounded text-blue-700" checked={query.english}
              onChange={e => submit({ ...query, english: e.target.checked, page: 0 })} />
            Only Hubs tagged English
          </label>
        </div>
        <div className="grid grid-cols-2 gap-2 lg:grid-cols-4">
          {fields.map(field => {
            const selected = query.fields.includes(field);
            const count = data?.counts.find(c => c.field === field);
            return <label key={field} className={'rounded-lg border p-3 ' + (selected
              ? 'border-blue-300 bg-blue-50 text-blue-950' : 'border-slate-200 text-slate-600')}>
              <span className="flex items-center gap-2 font-semibold">
                <input type="checkbox" aria-label={names[field]} checked={selected} disabled={selected && query.fields.length === 1}
                  className="rounded text-blue-700" onChange={() => submit({ ...query, page: 0,
                    fields: selected ? query.fields.filter(f => f !== field) : [...query.fields, field] })} />
                {names[field]}
              </span>
              <span className="mt-1 block text-xs leading-5 tabular-nums">{count && !busy && !error
                ? (selected ? plural(count.mentions, 'mention') : 'Excluded') + ' · ' + num(count.size) + ' entries' : '—'}</span>
            </label>;
          })}
        </div>
      </fieldset>
      {busy ? <p className={panel + ' p-5'} role="status">{data ? 'Reading the selection…' : 'Building the Corpus word index from the recorded Hubs…'}</p>
        : error ? <p role="alert" className="rounded-lg bg-amber-50 p-4 text-amber-950">{error}{' '}
          <button className={link} onClick={() => submit({ ...query })}>Retry</button></p>
        : data && <div className="grid items-start gap-4 lg:grid-cols-[minmax(0,7fr)_minmax(16rem,3fr)]">
          <Concordance data={data} open={inspect} turn={page => { submit({ ...query, page }); top.current?.scrollIntoView(); }} />
          <Frequencies data={data} choose={word => { search(word); top.current?.scrollIntoView(); }} />
        </div>}
      <details className={panel + ' p-4 leading-6 text-slate-600'}>
        <summary className="cursor-pointer font-medium text-slate-900">How Corpus counts words</summary>
        <p className="mt-2">Each selected field value forms one document. The Rust Corpus Component indexes runs of letters,
          combining marks and numbers. Case is ignored, accents are retained, and punctuation separates words.
          The frequency chart filters to words of four or more letters. The concordance includes short words and numbers.</p>
        <p className="mt-2">MARC tags and subfield codes are masked during indexing. Original headings appear here unchanged.
          Studio translations are excluded. A language tag applies to the Hub, so individual fields can be multilingual.</p>
        <a className={link} href="/catalog?view=pinakes&method=logicframe.wordIndex">Inspect the Corpus contract →</a>
      </details>
    </>}
  </div>;
}
