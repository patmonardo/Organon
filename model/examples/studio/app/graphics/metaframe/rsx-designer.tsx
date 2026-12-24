'use client';

import { Fragment, useEffect, useRef, useState, type Ref } from 'react';
import { ArrowUturnLeftIcon, BookmarkIcon, CodeBracketIcon, CursorArrowRaysIcon, ClipboardDocumentIcon } from '@heroicons/react/24/outline';
import { example, examples, functionExample } from '@/data/metaframe';
import { evaluateStudy } from '@/data/metaframe/rsx';
import { baseFrame, operations, readings, type Design } from '@/data/metaframe/sets';

const storage = 'studio.rsx.readings.v1';
const initial = { source: example('intersection'), base: readings, focus: 'judgment' };
type Draft = typeof initial;
const action = 'inline-flex items-center gap-1.5 rounded-lg px-3 py-2 text-sm font-medium disabled:opacity-50';

function scoreColor(reader: 'A' | 'B', score: number, minimum?: number) {
  if (!minimum || score < minimum) return 'bg-slate-100 text-slate-600';
  return reader === 'A' ? 'bg-teal-700 text-white' : 'bg-violet-700 text-white';
}

function evaluate({ source, base }: Draft) {
  try { return { study: evaluateStudy(source, base) }; }
  catch (error) { return { error: (error as Error).message }; }
}

function Editor({ ref, source, edit, invalid }: {
  ref: Ref<HTMLTextAreaElement>; source: string; edit: (s: string) => void; invalid: boolean;
}) {
  const ink = useRef<HTMLPreElement>(null);
  const tokens = source.split(/(\b(?:study|mark|define|fun|A|B|w)\b|:=|>=|≥|[∩∪∖△&|^0-9-])/);
  const font = 'absolute inset-0 m-0 size-full resize-none overflow-auto whitespace-pre border-0 bg-transparent p-4 font-mono text-[13px] leading-7 @3xl/studio:p-5 @3xl/studio:text-sm';
  return <div className="relative min-h-56 flex-1 bg-[#101d32] focus-within:ring-2 focus-within:ring-inset focus-within:ring-cyan-300">
    <pre ref={ink} aria-hidden="true" className={font + ' pointer-events-none text-slate-100 [&::-webkit-scrollbar]:hidden'}>
      {tokens.map((token, i) => i % 2 === 0 ? token :
        <span key={i} className={/^(study|mark|define|fun)$/.test(token) ? 'text-violet-300'
          : /^[ABw]$/.test(token) ? 'text-cyan-300' : 'text-amber-300'}>{token}</span>)}{'\n'}
    </pre>
    <textarea ref={ref} aria-label="RSX source" aria-invalid={invalid} value={source} wrap="off" spellCheck={false}
      maxLength={1500} autoComplete="off" autoCapitalize="off" autoCorrect="off"
      className={font + ' text-transparent caret-white outline-none selection:bg-sky-400/30 forced-colors:text-white'}
      onScroll={event => ink.current?.scrollTo(event.currentTarget.scrollLeft, event.currentTarget.scrollTop)}
      onChange={event => edit(event.target.value)} />
  </div>;
}

function PureRsx({ text, generic }: { text?: string; generic: boolean }) {
  const [status, setStatus] = useState('');
  async function copy() {
    if (!text) return;
    try {
      await navigator.clipboard.writeText(text);
      setStatus('Copied');
    } catch { setStatus('Select the text to copy it.'); }
  }
  const parts = text?.split(/(\b(?:study|mark|define|lambda|image|intersection|union|difference|symmetric|A|B|w)\b|>=|[12])/);
  return <section aria-label="Pure RSX" className="flex min-w-0 flex-col border-slate-200 bg-indigo-50/60 @min-[41rem]/studio:col-span-2 @min-[41rem]/studio:row-start-2 @min-[41rem]/studio:border-t @min-[62rem]/studio:col-span-1 @min-[62rem]/studio:row-start-auto @min-[62rem]/studio:border-r @min-[62rem]/studio:border-t-0">
    <header className="flex items-center justify-between gap-2 border-b border-slate-200 px-4 py-3.5 text-sm font-semibold">
      <span>Pure RSX</span>
      <button onClick={copy} disabled={!text} aria-label="Copy RSX"
        className="flex items-center gap-1 rounded text-xs font-medium text-blue-700 hover:underline disabled:opacity-40">
        <ClipboardDocumentIcon className="size-4" /><span role="status">{status || 'Copy RSX'}</span>
      </button>
    </header>
    {text ? <>
      <pre className="max-h-96 flex-1 overflow-auto p-4 font-mono text-[13px] leading-[22px] text-slate-800">
        {parts?.map((part, i) => i % 2 === 0 ? part :
          <span key={i} className={/^[ABw]$/.test(part) ? 'text-teal-800' : 'font-semibold text-indigo-700'}>{part}</span>)}
      </pre>
      <p className="border-t border-indigo-100 px-4 py-3 text-xs leading-5 text-slate-600">
        {generic ? <>The same function works on either set. <code>α</code> stands for <code>Token</code> in one call and <code>Word</code> in the other.</>
          : <>Read from the inside out. <code className="text-indigo-800">(image w A)</code> gives the words that reader A marked.</>}
      </p>
    </> : <p className="p-4 text-sm text-slate-600">Complete the study to see its S-expression.</p>}
  </section>;
}

type Study = ReturnType<typeof evaluateStudy>;

function describeResult({ term }: Study['results'][number], demo: boolean, plan?: Design['plan']) {
  if (typeof term === 'string') return `Use the words from ${term}.`;
  const tokens = term[0] === 'image';
  if (demo) return tokens ? 'Which occurrences did exactly one reader mark?' : 'Which words did exactly one reader mark?';
  if (plan === 'intersection') return tokens ? 'Which words did they mark in the same place?' : 'Which words did both readers mark anywhere?';
  if (term[0] === 'call') return `Apply ${term[1]} to produce a set of words.`;
  return tokens ? 'Find the tokens first, then read their words.' : 'Combine the sets of words.';
}

function ReadingGrid({ study, select }: { study: Study; select: (base: Draft['base']) => void }) {
  const cases = study.vary('judgment');
  const count = cases.filter(c => c.differences.length).length;
  const labels = [...new Set(cases.map(c => c.a))];
  return <section aria-label="All 16 readings" className="grid gap-5 rounded-2xl border border-slate-200 p-5 @3xl/studio:grid-cols-[1fr_1.2fr]">
    <div className="space-y-3 text-sm leading-6 text-slate-600">
      <h3 className="text-lg font-semibold tracking-tight text-slate-900">Does the order matter?</h3>
      <p>Each reader can mark the first “judgment”, the second, both, or neither. Keep the other four tokens fixed and run the same study all 16 ways.</p>
      <p><strong className="text-slate-900">{count} of 16</strong> readings give different results for <code>{study.results[0].name}</code> and <code>{study.results[1].name}</code>.</p>
      <p>Choose a square to try that reading. The blue outline follows your current scores.</p>
    </div>
    <div className="grid grid-cols-5 items-center gap-1.5 text-center text-xs font-medium">
      <span className="text-slate-500">Marks</span>
      {labels.map(label => <span key={label} className="text-violet-800">B · {label}</span>)}
      {cases.map(({ a, b, current, differences, base }, i) => <Fragment key={a + '/' + b}>
        {i % labels.length === 0 && <span className="text-teal-800">A · {a}</span>}
        <button aria-pressed={current} aria-label={`A ${a}, B ${b}, ${differences.length ? 'different' : 'same'}`}
          onClick={() => select(base)}
          className={'rounded-lg py-2 hover:brightness-95 aria-pressed:ring-2 aria-pressed:ring-blue-700 aria-pressed:ring-offset-1 ' +
            (differences.length ? 'bg-amber-100 text-amber-950' : 'bg-slate-100 text-slate-600')}>
          <span className="text-base">{differences.length ? '≠' : '='}</span>
          <span className="hidden @lg/studio:inline">{differences.length ? ' Differ' : ' Same'}</span>
        </button>
      </Fragment>)}
    </div>
  </section>;
}

export function RsxDesigner({ exampleSource }: { exampleSource?: string }) {
  const editor = useRef<HTMLTextAreaElement>(null);
  const [draft, setDraft] = useState(() => exampleSource ? { ...initial, source: exampleSource } : initial);
  const [saved, setSaved] = useState<Draft>();
  const [notice, setNotice] = useState('');
  const { source, base, focus } = draft;
  const { study, error } = evaluate(draft);

  useEffect(() => {
    try {
      const text = localStorage.getItem(storage);
      if (!text) return;
      const value = JSON.parse(text);
      const base = baseFrame.parse(value.base);
      if (base.length !== readings.length || base.some((r, i) => r.id !== readings[i].id || r.word !== readings[i].word)
        || !base.some(row => row.word === value.focus) || typeof value.source !== 'string' || value.source.length > 1500) throw Error();
      evaluateStudy(value.source, base);
      const restored = { source: value.source, focus: value.focus, base };
      if (!exampleSource) setDraft(restored);
      setSaved(restored);
    } catch { setNotice('Could not open the saved study in this browser.'); }
  }, [exampleSource]);

  function change(patch: Partial<Draft>) {
    setDraft({ ...draft, ...patch });
    setNotice('');
  }
  function save() {
    try {
      localStorage.setItem(storage, JSON.stringify(draft));
      setSaved(draft);
      if (exampleSource) {
        const url = new URL(window.location.href);
        url.searchParams.delete('example');
        window.history.replaceState(null, '', url);
      }
      setNotice('Saved in this browser.');
    } catch { setNotice('Browser storage is unavailable.'); }
  }

  const minimum = study?.minimum;
  const selected = base.filter(row => row.word === focus);
  const ids = (field: 'first' | 'second') => selected.filter(row => minimum && row[field] >= minimum).map(r => r.id).join(', ');
  const a = ids('first'), b = ids('second');
  const split = a && b && !selected.some(r => minimum && r.first >= minimum && r.second >= minimum);
  const difference = study?.differences.length === 1 ? study.differences[0] : undefined;
  const unique = difference && study?.results.find(result => result.values.has(difference));
  const plans = Object.keys(examples) as Design['plan'][];
  const preset = (plan: Design['plan']) => study?.fn ? functionExample(minimum, plan) : example(plan, minimum);
  const active = plans.find(plan => source === preset(plan));
  const demo = !!study?.fn && active === 'symmetric';
  // Keep the draft even when a function is temporarily ill-typed.
  const hasFunction = /^[ \t]*\(fun\b/m.test(source);
  function editFunction() {
    if (!hasFunction) change({ source: functionExample(minimum) });
    const input = editor.current!;
    input.focus({ preventScroll: true });
    // Wait for the new example to reach the controlled textarea.
    requestAnimationFrame(() => {
      const body = input.value.match(/^[ \t]*\(fun\b.*?:=[ \t]*(.*)\)/dm)?.indices?.[1];
      if (body) input.setSelectionRange(...body);
      input.scrollIntoView({ block: 'center' });
    });
  }

  return <section aria-label="RSX Designer" className="space-y-5">
    <header className="space-y-2">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h2 className="text-xl font-semibold tracking-tight">Two readers, one word</h2>
        <div className="flex flex-wrap items-center gap-1">
          <button className={action + ' bg-indigo-50 text-indigo-800 hover:bg-indigo-100'} onClick={editFunction}>
            <span aria-hidden="true" className="font-serif text-lg italic leading-4">ƒ</span>
            {hasFunction ? 'Edit function' : 'Try a function'}
          </button>
          <button className={action + ' text-slate-600 hover:bg-slate-100'} onClick={() => change(initial)}>
            <ArrowUturnLeftIcon className="size-4" />Reset
          </button>
          {saved && saved !== draft && <button className={action + ' text-blue-700 hover:bg-blue-50'}
            onClick={() => { setDraft(saved); setNotice(''); }}>Restore saved</button>}
          <button className={action + ' bg-action text-white hover:bg-action-hover'} disabled={!study} onClick={save}>
            <BookmarkIcon className="size-4" />Save study
          </button>
        </div>
      </div>
      <div className="space-y-1 text-sm leading-6 text-slate-700">
        <p>A <strong>token</strong> is one occurrence of a word. The word “judgment” appears twice, at <code>t2</code> and <code>t3</code>.</p>
        <p>Two readers, <strong className="text-teal-800">A</strong> and <strong className="text-violet-800">B</strong>, score each token from 0 to 2.
          {' '}<span className={'inline-block rounded px-2 text-xs font-semibold ' + scoreColor('A', 2, minimum)}>A 2</span> means reader A gave that token a 2.
          {' '}<span className={'inline-block rounded px-2 text-xs font-semibold ' + scoreColor('B', 1, minimum)}>B 1</span> means reader B gave it a 1.
        </p>
      </div>
    </header>
    {notice && <p role="status" className="text-sm text-slate-600">{notice}</p>}

    <section className="space-y-4 rounded-2xl border border-slate-200 p-4 sm:p-5">
      <header className="flex flex-wrap items-center justify-between gap-3">
        <h3 className="flex items-center gap-2 font-semibold"><CursorArrowRaysIcon className="size-5 text-blue-700" />Six tokens, five words</h3>
        <p className="text-sm text-slate-600">
          {minimum && <>{minimum === 2 ? 'Only a 2 counts' : 'Both 1 and 2 count'} as a mark. Colored scores show marks. </>}
          Click a score to cycle through 0 → 1 → 2 → 0.
        </p>
      </header>
      <div className="grid grid-cols-2 gap-2 @lg/studio:grid-cols-3 @3xl/studio:grid-cols-6">
        {base.map((row, i) => <div key={row.id} className={'min-w-0 rounded-xl border p-2 ' +
          (row.word === focus ? 'border-blue-500 bg-blue-50 ring-1 ring-blue-500' : 'border-slate-200')}>
          <button className="block w-full rounded py-1 text-center hover:text-blue-700" aria-pressed={row.word === focus}
            onClick={() => change({ focus: row.word })}>
            <span className="block font-mono text-xs text-slate-500">{row.id}</span>
            <span className="font-serif text-lg">{row.word}</span>
          </button>
          <div className="mt-2 grid grid-cols-2 gap-1">
            {(['first', 'second'] as const).map((field, reader) => {
              const name = reader ? 'B' : 'A';
              return <button key={field} aria-label={row.id + ' reader ' + name + ' score ' + row[field]}
                onClick={() => change({ focus: row.word, base: base.map((r, j) => j !== i ? r :
                  { ...r, [field]: r[field] === 2 ? 0 : r[field] + 1 }) })}
                className={'rounded-md py-2 text-xs font-semibold hover:ring-2 hover:ring-blue-400 ' +
                  scoreColor(name, row[field], minimum)}>{name} {row[field]}</button>;
            })}
          </div>
        </div>)}
      </div>
      {study && <p aria-live="polite" className="text-sm leading-6 text-slate-700">
        For <strong>“{focus}”</strong>, <span className="font-semibold text-teal-800">A</span> marks {a || 'no token'} and{' '}
        <span className="font-semibold text-violet-800">B</span> marks {b || 'no token'}.
        {split && ' Same word, different tokens.'}
        {a && b && !split && ' The readers marked at least one token in common.'}
        {split && focus === 'judgment' && a === 't2' && selected[0].second === 1 &&
          <> Try clicking <strong>B 1</strong> under t2 so both readers mark the first occurrence.</>}
      </p>}
    </section>

    <div className="grid min-w-0 overflow-hidden rounded-2xl border border-slate-200 shadow-sm @min-[41rem]/studio:grid-cols-2 @min-[62rem]/studio:grid-cols-[1.1fr_1fr_1fr]">
      <section className="flex min-w-0 flex-col bg-[#152640] text-white">
        <header className="flex items-center gap-2 border-b border-white/10 px-5 py-3.5 text-sm">
          <CodeBracketIcon className="size-5 text-cyan-300" />
          <span className="font-mono">readings.sml</span>
          <span className="ml-auto text-xs text-slate-300">SML · editable</span>
        </header>
        <Editor ref={editor} source={source} invalid={!!error} edit={source => change({ source })} />
        <div className="mt-auto space-y-2.5 border-t border-white/10 px-4 py-4">
          {study?.fn && <div className="space-y-1 text-xs leading-5">
            <p className="text-slate-300">Inferred type of <code className="text-cyan-200">{study.fn.name}</code></p>
            <code className="text-sm text-cyan-200">{study.signature}</code>
          </div>}
          <div role="group" aria-label="Load an example" className="grid grid-cols-2 gap-1.5 @3xl/studio:flex @3xl/studio:flex-wrap">
            {plans.map(plan => <button key={plan} aria-pressed={active === plan}
              onClick={() => change({ source: preset(plan) })}
              className="inline-flex items-center justify-center gap-1.5 rounded-md bg-white/10 px-2.5 py-1.5 text-xs font-medium text-slate-100 hover:bg-white/20 aria-pressed:bg-cyan-200 aria-pressed:text-slate-950">
              <span className="text-base leading-5">{operations[plan].symbol}</span>{examples[plan]}
            </button>)}
          </div>
          <p className="text-xs leading-5 text-slate-300">{demo
            ? <>Try <code className="text-cyan-200">x &amp; y</code> in the function body to keep what both readers marked.</>
            : <>{hasFunction ? 'Edit the function body.' : 'Load an example or edit either formula.'} Use <code className="text-cyan-200">&amp; | - ^</code> to type operators.</>}</p>
        </div>
      </section>

      <PureRsx key={study?.rsx} text={study?.rsx} generic={!!study?.fn && !!active} />

      <section aria-live="polite" className="flex min-w-0 flex-col bg-white">
        <header className="flex items-center justify-between gap-3 border-b border-slate-200 px-5 py-3.5 text-sm font-semibold">
          <span>Evaluation</span>
          <span className="inline-flex shrink-0 items-center gap-1.5 text-xs font-medium text-slate-600">
            <span className={'size-2 rounded-full ' + (study ? 'bg-teal-500' : 'bg-amber-500')} />
            {study ? 'Live · TypeScript' : 'Editing'}
          </span>
        </header>
        {study ? <>
          <div className="divide-y divide-slate-100 px-5 pb-2 [overflow-wrap:anywhere]">
            {study.results.map(result => <div key={result.name} className="space-y-2 py-3">
              <div className="flex flex-wrap items-baseline justify-between gap-2">
                <h3 className="font-mono text-sm font-semibold">{result.name}</h3>
                <code className="text-sm text-slate-500">{result.formula}</code>
              </div>
              <p className="text-xs text-slate-600">{describeResult(result, demo, active)}</p>
              {result.tokens && <div className="flex flex-wrap items-center gap-1 text-xs text-slate-600">
                <span className="mr-1">Tokens</span>
                {result.tokens.length ? result.tokens.map(id => <code key={id}
                  className={'rounded px-1.5 py-0.5 ' + (selected.some(r => r.id === id) ? 'bg-blue-100 text-blue-900' : 'bg-slate-100')}>{id}</code>) : '∅'}
              </div>}
              <div className="flex min-h-8 flex-wrap items-center gap-2">
                {result.values.size ? [...result.values].map(word =>
                  <button key={word} aria-pressed={focus === word} onClick={() => change({ focus: word })}
                    className="rounded-md bg-slate-100 px-3 py-1.5 text-sm font-medium text-slate-700 hover:bg-slate-200 aria-pressed:bg-blue-700 aria-pressed:text-white">
                    {word}
                  </button>) : <span className="text-sm text-slate-500">∅ Empty set</span>}
              </div>
            </div>)}
          </div>
          <div className="mx-5 mb-4 flex items-center gap-3 rounded-lg bg-slate-50 p-3 text-sm [overflow-wrap:anywhere]">
            <span className="font-serif text-3xl text-blue-700">{study.differences.length ? '≠' : '='}</span>
            {unique ? <p>Only <code>{unique.name}</code> includes <strong>“{difference}”</strong>.</p>
              : study.differences.length ? <p>The results differ on <strong>{study.differences.join(', ')}</strong>.</p>
              : <p>Both results contain the same words.</p>}
          </div>
        </> : <div className="space-y-2 p-5 text-sm leading-6 text-amber-900 [overflow-wrap:anywhere]">
          <h3 className="font-semibold">Check the expression</h3>
          <p role="alert">{error}</p>
          <p>Choose an example to start again.</p>
        </div>}
      </section>
    </div>
    {study && <ReadingGrid study={study} select={base => change({ base, focus: 'judgment' })} />}
  </section>;
}
