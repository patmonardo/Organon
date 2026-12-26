import Link from 'next/link';
import { useEffect, useRef, useState } from 'react';
import { ArrowDownTrayIcon, ArrowPathIcon, PlayIcon } from '@heroicons/react/24/outline';
import { sharedWitness, buddhaWitness, type Draft, type Reply } from '@/data/logicframe/dhatu';
import { FeatureGrammar } from './feature-grammar';
import { useWidgetMonitor } from '../monitor/widgets';
import { primary, secondary } from '../operations';
import type { LogicFrameInput } from './index';

type Source = NonNullable<LogicFrameInput['dhatu']>;
const card = 'min-w-0 space-y-3 rounded-xl border border-slate-200 bg-white p-4';
const caption = 'text-xs font-semibold uppercase tracking-widest';
const link = 'font-medium text-blue-700 hover:underline';
const editor = 'block w-full resize-y rounded-lg border-slate-300 bg-slate-50 font-mono text-xs leading-5 text-slate-900';
const modes = ['Corpus', 'Language', 'Logic'] as const;
const colors = ['bg-blue-50 text-blue-900', 'bg-teal-50 text-teal-900', 'bg-violet-50 text-violet-900'];

function Findings({ reply, draft, select }: {
  reply: Reply; draft: Draft; select: (start: number, end: number) => void;
}) {
  if (!reply.ok) return <p role="alert" className="whitespace-pre-wrap break-words rounded-lg bg-amber-50 p-3 text-amber-950">{reply.error}</p>;
  const { spans, sem, semTrue, verseMatches, proved, trace, goalTrue, checks } = reply.result;
  const words = draft.tokens.trim().split(/\s+/);
  return <>
    <div className="grid grid-cols-2 gap-2" role="status">
      <div className="rounded-lg bg-slate-900 p-3 text-white">
        <p className="text-xs text-slate-300">From the parse alone</p>
        <p className="mt-1 text-lg font-semibold">{proved ? 'Proved' : 'No proof found'}</p>
      </div>
      <div className="rounded-lg bg-teal-50 p-3 text-teal-950">
        <p className="text-xs text-teal-800">Goal in this model</p>
        <p className="mt-1 text-lg font-semibold">{goalTrue ? 'True' : 'False'}</p>
      </div>
    </div>
    {!semTrue && <p className="rounded-lg bg-amber-50 p-2">This valuation makes the parsed premise false.</p>}
    <details>
      <summary className={link + ' cursor-pointer'}>Tableau trace</summary>
      <pre className="mt-2 max-h-64 overflow-auto rounded-lg bg-slate-950 p-3 text-xs text-slate-100">{trace}</pre>
    </details>
    <h4 className={caption + ' border-t border-slate-200 pt-4 text-slate-500'}>One reading · {words.length} tokens</h4>
    <div className="space-y-1">{spans.map(({ label, start, end }, i) =>
      <button key={start} type="button" onClick={() => select(start, end)} title="Select in Corpus"
        className={'grid w-full grid-cols-[6rem_1fr] gap-1 rounded-md p-2 text-left hover:ring-1 ' + colors[i % colors.length]}>
        <span className="font-mono text-xs"><b>{label}</b><br/>[{start}, {end})</span>
        <span className="font-serif text-base">{words.slice(start, end).join(' ')}</span>
      </button>)}</div>
    <details>
      <summary className={link + ' cursor-pointer'}>Root SEM · {verseMatches ? 'matches verse formula' : 'differs from verse formula'}</summary>
      <pre className="mt-2 whitespace-pre-wrap rounded-lg bg-slate-100 p-3 text-xs leading-5">{sem.replaceAll(' & ', '\n  & ')}</pre>
    </details>
    <table className="w-full text-left text-xs leading-6">
      <caption className={caption + ' border-t border-slate-200 pb-2 pt-4 text-left text-slate-500'}>Finite model</caption>
      <thead><tr><th>Theory</th><th className="px-1">Expected</th><th>Actual</th></tr></thead>
      <tbody>{checks.map(row => <tr key={row.name} className={'border-t border-slate-100 ' + (row.truth !== row.expected ? 'bg-amber-100 font-bold' : '')}>
        <td>{row.name.replaceAll('_', ' ')}</td><td className="px-1">{String(row.expected)}</td><td>{String(row.truth)}</td>
      </tr>)}</tbody>
    </table>
  </>;
}

export function MajorMode({ source, check, parse, grammarOpen, toggleGrammar }: {
  source: Source; check: LogicFrameInput['checkDhatu']; parse: LogicFrameInput['parseDhatu'];
  grammarOpen: boolean; toggleGrammar: (open: boolean) => void;
}) {
  const language = useRef<HTMLButtonElement>(null);
  const logic = useRef<HTMLDivElement>(null);
  const monitor = useWidgetMonitor('dhatu');
  const corpus = useRef<HTMLTextAreaElement>(null);
  const results = useRef<HTMLElement>(null);
  const [draft, setDraft] = useState(source.draft);
  const [visible, show] = useState({ Corpus: true, Language: true, Logic: true });
  const [reply, setReply] = useState<Reply>();
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    const panel = results.current;
    if (reply && panel && panel.getBoundingClientRect().top > window.innerHeight - 160) {
      panel.scrollIntoView({ block: 'start' });
    }
  }, [reply]);
  const dirty = Object.keys(draft).some(k => draft[k as keyof Draft] !== source.draft[k as keyof Draft]);
  function select(start: number, end: number) {
    const words = [...draft.tokens.matchAll(/\S+/g)];
    show({ ...visible, Corpus: true });
    requestAnimationFrame(() => {
      corpus.current?.focus();
      corpus.current?.setSelectionRange(words[start].index, words[end - 1].index + words[end - 1][0].length);
    });
  }
  function edit(change: Partial<Draft>) {
    setReply(undefined);
    setDraft({ ...draft, ...change });
  }
  async function run() {
    if (busy) return;
    setBusy(true);
    setReply(undefined);
    try {
      setReply(await monitor.rpc('Check study', 'LogicFrameController.checkDhatu',
        'Check a parse, a tableau and a finite valuation in local NLTK.', () => check(draft)));
    } catch {
      setReply({ ok: false, error: 'Could not reach the local Studio server.' });
    } finally {
      setBusy(false);
    }
  }
  function buffer(name: keyof Draft, title: string, rows: number) {
    return <textarea ref={name === 'tokens' ? corpus : undefined} aria-label={title} rows={rows} className={editor} spellCheck={false}
      value={draft[name]} onChange={e => edit({ [name]: e.target.value })}/>;
  }
  if (grammarOpen) return <FeatureGrammar source={source} input={{ tokens: draft.tokens, grammar: draft.grammar }}
    parse={parse} update={edit} close={target => {
      show({ ...visible, [target]: true });
      toggleGrammar(false);
      requestAnimationFrame(() => (target === 'Logic' ? logic : language).current?.focus());
    }}/>;
  const hasBuddha = /^IsBuddha => \{teacher\}$/m.test(draft.valuation);
  const canToggle = hasBuddha || /^IsBuddha => \{\}$/m.test(draft.valuation);
  const button = <button type="button" onClick={run} disabled={busy} className={primary + ' inline-flex items-center gap-2'}>
    <PlayIcon className="size-4"/>{busy ? 'Checking…' : 'Check study'}
  </button>;
  return <section aria-label="LogicFrame Major Mode" className="space-y-4 text-sm [overflow-wrap:anywhere]"
    onKeyDown={event => {
      if ((event.ctrlKey || event.metaKey) && event.key === 'Enter') { event.preventDefault(); void run(); }
    }}>
    <header className="rounded-xl bg-slate-950 p-5 text-white">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className={caption + ' text-teal-300'}><Link href="/logic" className="hover:underline">Logic</Link> / Major Mode · Speculative</div>
        <Link href="/agent?verse=1.01" prefetch={false} className="text-blue-200 hover:underline">Dhātu 1.01 · Open Workbook ↗</Link>
      </div>
      <h2 className="mt-3 text-2xl font-semibold tracking-tight">Who received the homage?</h2>
      <p lang="sa-Latn" className="mt-3 whitespace-pre-line font-serif text-lg leading-7 text-slate-100">{source.verse}</p>
      <details className="mt-2 text-slate-300"><summary className="cursor-pointer text-blue-200">Literal translation</summary>
        <p className="mt-2">{source.translation}</p></details>
    </header>
    <div className="flex flex-wrap items-center justify-between gap-3">
      <div role="group" aria-label="Minor modes" className="flex flex-wrap items-center gap-1.5">
        <span className="mr-1 font-medium">Minor modes</span>
        {modes.map(name => <button key={name} className={secondary} aria-pressed={visible[name]}
          onClick={() => show({ ...visible, [name]: !visible[name] })}>{name}</button>)}
      </div>
      <div className="flex flex-wrap items-center gap-3">
        <button disabled={!dirty || busy} className={link + ' flex items-center gap-1 disabled:text-slate-400'} onClick={() => edit(source.draft)}>
          <ArrowPathIcon className="size-4"/>Reset</button>
        <a className={link + ' flex items-center gap-1'} download="dhatu-1.01.json"
          href={'data:application/json;charset=utf-8,' + encodeURIComponent(JSON.stringify({ source: 'VAK_1.01.md', draft, reply }, null, 2))}>
          <ArrowDownTrayIcon className="size-4"/>Download</a>
        {button}
      </div>
    </div>
    <div className="grid items-start gap-4 @4xl/studio:grid-cols-[minmax(0,1.3fr)_minmax(0,1fr)]">
      <fieldset disabled={busy} className="min-w-0 space-y-3">
        <div hidden={!visible.Corpus} className={card}>
          <h3 className="flex items-center justify-between font-semibold">Corpus <span className="text-xs font-normal text-slate-500">§3 · Normalized IAST</span></h3>
          {buffer('tokens', 'Corpus tokens', 3)}
        </div>
        <div hidden={!visible.Language} className={card}>
          <div className="flex flex-wrap items-center justify-between gap-2">
            <h3 className="font-semibold">Language</h3>
            <button ref={language} className="rounded-lg bg-blue-50 px-3 py-2 font-semibold text-blue-800 hover:bg-blue-100"
              onClick={() => { toggleGrammar(true); window.scrollTo(0, 0); }}>Feature Grammar <span aria-hidden>→</span></button>
          </div>
          {buffer('grammar', 'Feature grammar', 6)}
          <p className="text-xs text-slate-600">The parser uses the Corpus tokens above. Try changing the number of <i>yaḥ</i> from sg to pl.</p>
        </div>
        <div hidden={!visible.Logic} ref={logic} tabIndex={-1} className={card}>
          <h3 className="flex items-center justify-between font-semibold">Logic <span className="text-xs font-normal text-slate-500">§8 · Logical determination</span></h3>
          <p className="leading-6 text-slate-700">The proof asks what follows from the sentence’s meaning (SEM).
            The model asks whether the same goal is true given the facts you supply.
            Try adding the Buddha identification to the goal, then remove it from the model.</p>
          <div className="flex flex-wrap items-center gap-2">
            <span>Proof goal</span>
            <button className={secondary} aria-pressed={draft.goal === sharedWitness} onClick={() => edit({ goal: sharedWitness })}>Shared witness</button>
            <button className={secondary} aria-pressed={draft.goal === buddhaWitness} onClick={() => edit({ goal: buddhaWitness })}>Identify as Buddha</button>
          </div>
          {buffer('goal', 'Proof goal', 2)}
          <label className="flex items-center gap-2">
            <input type="checkbox" className="rounded text-blue-700" disabled={!canToggle} checked={hasBuddha}
              onChange={() => edit({ valuation: draft.valuation.replace(/^IsBuddha => \{(?:teacher)?\}$/m,
                hasBuddha ? 'IsBuddha => {}' : 'IsBuddha => {teacher}') })}/>
            Identify the teacher as Buddha in the model
          </label>
          <details><summary className={link + ' mb-2 cursor-pointer'}>Edit valuation</summary>{buffer('valuation', 'Valuation', 10)}</details>
          <details><summary className={link + ' mb-2 cursor-pointer'}>Edit theories and expectations</summary>{buffer('theories', 'Theories', 10)}</details>
        </div>
        {!Object.values(visible).some(Boolean) && <p className={card}>Enable a minor mode to edit its Forms. Hidden Forms still participate in the check.</p>}
        <div className="flex flex-wrap items-center justify-between gap-2 text-xs text-slate-600">
          <span>{dirty ? 'Edited draft' : 'From VAK_1.01.md'} · Download before leaving to keep edits.</span>{button}
        </div>
      </fieldset>
      <aside ref={results} className={card + ' @4xl/studio:sticky @4xl/studio:top-4'} aria-label="Study results">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <h3 className="font-semibold">Study results</h3>
          <span className="rounded bg-slate-100 px-2 py-1 text-xs text-slate-600">Local NLTK · Reference</span>
        </div>
        {reply ? <Findings draft={draft} reply={reply} select={select}/> : <div className="space-y-3 leading-6 text-slate-700">
          <p role="status" className="rounded-lg bg-blue-50 p-3 text-blue-950">{busy ? 'Parsing and checking this draft…' :
            'Check study runs all three Forms together. Use Ctrl or ⌘ + Enter while editing.'}</p>
          <ol className="list-decimal space-y-3 pl-5">
            <li>Does the parse bind the rescuer and the recipient of homage to the same witness? Check <b>Shared witness</b>.</li>
            <li>Choose <b>Identify as Buddha</b> and check again. What does the commentary add?</li>
            <li>Clear the identification in the model. Which result changes?</li>
          </ol>
        </div>}
        <p className="border-t border-slate-200 pt-3 text-xs leading-5 text-slate-600">
          The tableau uses only the parsed verse. The valuation tests the goal and theories separately.
          This prototype runs outside the BaseFrame–MetaFrame pipeline.
        </p>
      </aside>
    </div>
  </section>;
}
