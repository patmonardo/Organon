import { useEffect, useRef, useState } from 'react';
import { ArrowLeftIcon, PencilSquareIcon } from '@heroicons/react/24/outline';
import { categories, featureNames, notes, ruleFor, values } from '@/data/logicframe/grammar';
import type { Branch, Reading, GrammarInput } from '@/data/logicframe/dhatu';
import type { LogicFrameInput } from './index';
import { useWidgetMonitor } from '../monitor/widgets';
import { primary, secondary } from '../operations';

type Source = NonNullable<LogicFrameInput['dhatu']>;
const link = 'font-medium text-blue-700 hover:underline';
const caption = 'text-xs font-semibold uppercase tracking-widest text-slate-500';
const panel = 'min-w-0 rounded-xl border border-slate-200 bg-white p-4';
const colors: Record<string, string> = {
  CASE: 'bg-amber-50 text-amber-900', NUM: 'bg-blue-50 text-blue-800',
  GEN: 'bg-teal-50 text-teal-900', SEM: 'bg-violet-50 text-violet-900',
};
const tone = (name: string) => Object.hasOwn(colors, name) ? colors[name] : 'bg-slate-100 text-slate-800';
const lookup = (table: Record<string, string>, key: string) => Object.hasOwn(table, key) ? table[key] : key;

function SymbolRow({ text }: { text: string }) {
  const parts = /^([A-Za-z_]+)\[(.*)\]$/.exec(text);
  if (!parts) return <code className="font-semibold text-slate-800">{text}</code>;
  return <span className="flex flex-wrap items-center gap-1 font-mono text-xs leading-5">
    <b className="mr-1">{parts[1]}</b>
    {parts[2].split(/,\s*(?=\w+=)/).map((field, i) =>
      <span key={i} className={'rounded px-1.5 py-0.5 ' + tone(field.split('=')[0])}>{field}</span>)}
  </span>;
}

function Production({ line }: { line: string }) {
  const [head, rhs] = line.trim().split(/\s*->\s*/);
  if (!rhs) return <code className="text-xs text-slate-600">{line}</code>;
  return <span className="block space-y-1.5">
    <SymbolRow text={head}/>
    {rhs.split(/\s+(?=\w+\[)/).map((part, i) => <span key={i} className="flex items-baseline gap-2">
      <span className="font-mono text-slate-500">{i ? '+' : '→'}</span><SymbolRow text={part}/>
    </span>)}
  </span>;
}

function AllRules({ grammar, edit }: { grammar: string; edit: (n: number) => void }) {
  return <div className={panel + ' space-y-4'}>
    <p className="leading-6">Read each rule from top to bottom. The category above the arrow is built from the parts below it.
      A quoted word ends the expansion. A question mark introduces a variable local to one rule. Select any rule to edit it.</p>
    <div className="flex flex-wrap gap-2 text-xs">
      {['CASE · Case', 'NUM · Number', 'GEN · Gender', 'SEM · Meaning'].map(key =>
        <code key={key} className={'rounded px-2 py-1 ' + tone(key.split(' ')[0])}>{key}</code>)}
    </div>
    <div className="grid gap-2 @4xl/studio:grid-cols-2">
      {grammar.split('\n').map((line, i) => line.trim() && <button key={i} type="button" onClick={() => edit(i)}
        className={'flex items-start gap-3 rounded-lg border border-slate-200 px-3 py-2 text-left hover:border-blue-400 hover:bg-blue-50 ' +
          (line.startsWith('%') ? '@4xl/studio:col-span-2' : '')}>
        <span className="w-4 shrink-0 font-mono text-xs text-slate-500">{i + 1}</span>
        <Production line={line}/>
        <PencilSquareIcon aria-hidden className="ml-auto size-4 shrink-0 text-blue-700"/>
      </button>)}
    </div>
  </div>;
}

function Tree({ nodes, words, selected, choose }: {
  nodes: Branch[]; words: string[]; selected: number; choose: (index: number) => void;
}) {
  return <nav aria-label="Parse tree" className="space-y-0.5">
    {nodes.map(({ label, depth, start, end }, i) => {
      const leaf = !(nodes[i + 1]?.depth > depth);
      return <button key={i} type="button" aria-pressed={selected === i} onClick={() => choose(i)}
        className="flex w-full items-center gap-2 rounded-md py-1.5 pr-2 text-left hover:bg-slate-100 aria-pressed:bg-blue-100 aria-pressed:text-blue-950"
        style={{ paddingLeft: 6 + 13 * Math.min(depth, 5) }}>
        {depth > 0 && <span aria-hidden className="h-2 w-2 shrink-0 border-b border-l border-slate-400"/>}
        <span className={'rounded px-1.5 py-0.5 font-mono text-xs font-semibold ' + (leaf ? 'bg-teal-50 text-teal-800' : 'bg-slate-800 text-white')}>{label}</span>
        <span className={leaf ? 'font-serif text-base' : 'font-semibold'}>{leaf ? words.slice(start, end).join(' ') : lookup(categories, label)}</span>
        {!leaf && <span className="ml-auto text-xs tabular-nums text-slate-500">{start + 1}–{end}</span>}
      </button>;
    })}
  </nav>;
}

function Inspection({ nodes, words, selected, choose, source, input, edit, logic }: {
  nodes: Branch[]; words: string[]; selected: number; choose: (index: number) => void;
  source: Source; input: GrammarInput; edit: (line: number) => void; logic: () => void;
}) {
  const node = nodes[selected];
  const { label, start, end, features, sem } = node;
  const rule = ruleFor(input.grammar, words, nodes, selected);
  const lexical = end === start + 1 && source.lexicon.find(l => l.word === words[start]);
  const original = input.grammar === source.draft.grammar && input.tokens === source.draft.tokens;
  const note = original && Object.hasOwn(notes, label) && notes[label];
  const entries = Object.entries(features);
  return <article className={panel + ' space-y-4'} aria-label="Selected constituent">
    <div className="flex flex-wrap items-center justify-between gap-2">
      <h3 className="text-lg font-semibold">{lookup(categories, label)} <code className="ml-1 text-sm text-slate-500">{label}</code></h3>
      <span className="text-xs text-slate-500">{end === start + 1 ? 'Token ' + end : 'Tokens ' + (start + 1) + '–' + end}</span>
    </div>
    {lexical && <p className="font-serif text-xl">{lexical.word} · {lexical.gloss}
      <span className="mt-1 block font-sans text-sm text-slate-600">§3 · {lexical.morphology}</span></p>}
    {note && <p className="leading-6 text-slate-700">{note}</p>}
    {entries.length > 0 && <div className="flex flex-wrap gap-2">{entries.map(([key, value]) =>
      <span key={key} className={'rounded-md px-2 py-1 ' + tone(key)}>{lookup(featureNames, key)} · <b>{lookup(values, value)}</b></span>)}</div>}
    {rule ? <section className="space-y-2">
      <div className="flex items-center justify-between gap-2">
        <h4 className={caption}>Production · line {rule.number + 1}</h4>
        <button className={link} onClick={() => edit(rule.number)}>Edit rule</button>
      </div>
      <div className="rounded-lg border border-slate-200 p-3"><Production line={input.grammar.split('\n')[rule.number]}/></div>
    </section> :
      <p className="text-slate-600">No unique single-line production for this branch. See the full source.</p>}
    {original && selected === 0 && <div className="space-y-2 text-sm leading-6">
      <h4 className={caption}>How agreement works</h4>
      <p>Look for <code className={tone('NUM')}>?n</code> and <code className={tone('GEN')}>?g</code> on both phrases.
        A repeated variable must take the same value within this rule.</p>
      {rule?.children.slice(0, 2).map(child => <button key={child.label} onClick={() => choose(nodes.indexOf(child))}
        className="flex w-full flex-wrap items-center gap-2 rounded text-left hover:underline">
        <b className="w-24 font-mono text-xs">{child.label} →</b>
        <code className={'rounded px-2 ' + tone('NUM')}>?n = {child.features.NUM}</code>
        <code className={'rounded px-2 ' + tone('GEN')}>?g = {child.features.GEN}</code>
      </button>)}
      <p>Compare <button className={link} onClick={() => choose(nodes.findIndex(n => n.label === 'REL'))}>yaḥ</button> (nominative)
        {' '}and <button className={link} onClick={() => choose(nodes.findIndex(n => n.label === 'CORR'))}>tasmai</button> (dative).
        Both are masculine singular. The semantic rule connects them to one person.</p>
    </div>}
    <div className="space-y-2">
      <h4 className={caption}>SEM · {selected === 0 ? 'Premise for Logic' : 'Meaning of this branch'}</h4>
      {original && selected === 0 && <p className="leading-6">Read <code className={tone('SEM')}>?r(?h)(?a)</code> in two steps.
        Apply the relative clause to the homage, then apply that result to the announcement. The sentence below becomes the premise for the proof.</p>}
      {sem ? <pre className="whitespace-pre-wrap rounded-lg bg-violet-50 p-3 text-xs leading-5 text-violet-950">{sem.replaceAll(' & ', '\n  & ')}</pre>
        : <p>This branch has no separate SEM value.</p>}
      {selected === 0 ? <button className={link} onClick={logic}>Follow the sentence into Logic →</button> :
        <button className={link} onClick={() => choose(0)}>Return to the sentence ↑</button>}
    </div>
  </article>;
}

export function FeatureGrammar({ source, input, update, parse, close }: {
  source: Source; input: GrammarInput; update: (change: Partial<GrammarInput>) => void;
  parse: LogicFrameInput['parseDhatu']; close: (target: 'Language' | 'Logic') => void;
}) {
  const monitor = useWidgetMonitor('grammar');
  const [reading, setReading] = useState<Reading>();
  const [selected, choose] = useState(0);
  const [view, setView] = useState<'tree' | 'rules' | 'source'>('tree');
  const editor = useRef<HTMLTextAreaElement>(null);
  const [busy, setBusy] = useState(false);
  const started = useRef(false);
  async function read() {
    if (busy) return;
    setBusy(true);
    choose(0);
    try {
      const response = await monitor.rpc('Parse grammar', 'LogicFrameController.parseDhatu',
        'Parse the Corpus tokens with the draft feature grammar in local NLTK.', () => parse(input));
      setReading(response);
      setView(response.ok ? 'tree' : 'source');
    } catch {
      setReading({ ok: false, error: 'Could not reach the local parser.' });
    } finally { setBusy(false); }
  }
  useEffect(() => {
    if (!started.current) {
      started.current = true;
      void read();
    }
  }, []);
  function edit(line?: number) {
    setView('source');
    requestAnimationFrame(() => {
      const field = editor.current;
      if (!field) return;
      field.focus();
      field.scrollIntoView({ block: 'center' });
      if (line !== undefined) {
        const lines = field.value.split('\n');
        const start = lines.slice(0, line).reduce((n, row) => n + row.length + 1, 0);
        field.setSelectionRange(start, start + lines[line].length);
        field.scrollTop = Math.max(0, line - 3) * 24;
      }
    });
  }
  function change(next: Partial<GrammarInput>) { setReading(undefined); update(next); }
  const words = input.tokens.trim().split(/\s+/);
  const result = reading?.ok ? reading.result : null;
  const current = result?.nodes[selected];
  return <section aria-label="Feature Grammar minor mode" className="space-y-4 text-sm [overflow-wrap:anywhere]"
    onKeyDown={e => {
      if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) { e.preventDefault(); void read(); }
    }}>
    <header className="flex flex-wrap items-center justify-between gap-3">
      <div>
        <button className={link + ' flex items-center gap-1'} onClick={() => close('Language')}><ArrowLeftIcon className="size-4"/>Language · Dhātu 1.01</button>
        <h2 className="mt-1 text-2xl font-semibold tracking-tight">Feature Grammar</h2>
      </div>
      <div className="flex flex-wrap gap-2">
        {result && <button className={secondary} aria-pressed={view === 'tree'} disabled={busy} onClick={() => setView('tree')}>Parse tree</button>}
        <button className={secondary} aria-pressed={view === 'rules'} disabled={busy} onClick={() => setView('rules')}>All rules</button>
        <button className={secondary} aria-pressed={view === 'source'} onClick={() => edit()} disabled={busy}>Edit source</button>
        <button className={primary} disabled={busy} onClick={read}>{busy ? 'Parsing…' : 'Parse grammar'}</button>
      </div>
    </header>
    {reading && !reading.ok && <p className="whitespace-pre-wrap rounded-lg bg-amber-50 p-4 text-amber-950" role="alert">{reading.error}</p>}
    {view === 'rules' ? <AllRules grammar={input.grammar} edit={edit}/> : view === 'source' ? <fieldset disabled={busy} className={panel + ' space-y-4'}>
      <p>Edits carry back to the study. Press Ctrl or ⌘ + Enter to parse the draft.</p>
      <label className="block font-medium">Corpus tokens<textarea className="mt-1 w-full rounded-lg border-slate-300 font-mono text-sm"
        value={input.tokens} onChange={e => change({ tokens: e.target.value })} spellCheck={false} rows={3}/></label>
      <label className="block font-medium">Feature grammar<textarea aria-label="Feature grammar" ref={editor} wrap="off" spellCheck={false} rows={19}
        className="mt-1 block w-full rounded-lg border-slate-300 bg-slate-950 font-mono text-sm leading-6 text-slate-50"
        value={input.grammar} onChange={e => change({ grammar: e.target.value })}/></label>
      <div className="flex flex-wrap justify-between gap-3">
        <button className={link} onClick={() => change({ grammar: source.draft.grammar, tokens: source.draft.tokens })}>Restore Workbook grammar and tokens</button>
        {result && <button className={link} onClick={() => setView('tree')}>Return to tree</button>}
      </div>
    </fieldset> : result && current ? <>
      <div className="space-y-3 rounded-xl bg-slate-950 p-4 text-white">
        <div className="flex flex-wrap items-center justify-between gap-1 text-xs">
          <span className="font-semibold uppercase tracking-widest text-teal-300">Select a word or branch</span>
          <span className="text-slate-300">NLTK · {result.edges} chart edges · 1 complete reading</span>
        </div>
        <div className="flex flex-wrap gap-1">{words.map((word, i) =>
          <button key={i} className="rounded-md px-2 py-1 font-serif text-lg hover:bg-slate-700 aria-pressed:bg-teal-900 aria-pressed:text-teal-100"
            aria-pressed={i >= current.start && i < current.end} onClick={() =>
              choose(result.nodes.findLastIndex(node => i >= node.start && i < node.end))}>{word}</button>)}</div>
      </div>
      <div className="grid items-start gap-4 @4xl/studio:grid-cols-[minmax(18rem,2fr)_minmax(0,3fr)]">
        <div className={panel + ' space-y-3'}>
          <div className="flex justify-between"><h3 className={caption}>Parse tree</h3><span className="text-xs text-slate-500">Token positions</span></div>
          <div className="max-h-56 overflow-auto @4xl/studio:max-h-none">
            <Tree nodes={result.nodes} words={words} selected={selected} choose={choose}/>
          </div>
        </div>
        <Inspection nodes={result.nodes} words={words} selected={selected} choose={choose} source={source} input={input} edit={edit} logic={() => close('Logic')}/>
      </div>
    </> : busy && <p role="status">Reading the draft with the feature chart parser…</p>}
  </section>;
}
