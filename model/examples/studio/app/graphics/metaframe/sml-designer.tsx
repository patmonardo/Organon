import { useEffect, useMemo, useRef, useState } from 'react';
import { ArrowUturnLeftIcon, BookmarkIcon, ClipboardDocumentIcon } from '@heroicons/react/24/outline';
import * as HOL from '@sdk/sdsl/hol';
import { calculate, examples, inspectSchema, sampleAt, type Design } from '@/data/metaframe/sml';
import { ClaimCase, type CaseSelection } from './claim-case';
import { useWidgetMonitor } from '../monitor/widgets';
import { at, derivative, difference, format } from '@/data/metaframe/polynomial';
import type { MetaFrameInput } from './index';
import { prepareMaxima, transformations, type Operation } from '@/data/metaframe/maxima';
import { Choices } from '../baseframe/choices';

const key = 'studio.sml.polynomials.v1';
type Example = keyof typeof examples;
const tabs = { algebra: 'Algebra', maxima: 'Maxima', cases: 'Cases', rsx: 'Pure RSX', hol: 'HOL Light' };
const cards = { algebra: 'algebra', maxima: 'maxima', cases: 'cases', rsx: 'pure-rsx', hol: 'hol' } as const;
const panel = 'min-w-0 rounded-xl border border-slate-200 bg-white p-4 sm:p-5';
const hint = 'text-sm leading-6 text-slate-600';
const label = 'text-xs font-semibold uppercase tracking-widest text-slate-500';
const action = 'inline-flex items-center gap-1.5 rounded-lg px-3 py-2 text-sm font-medium disabled:opacity-50';
const initial = { example: 'pairs' as Example, source: examples.pairs.source };
const math = (s: string) => s.replaceAll('*', '·').replaceAll('-', '−').replace(/\^(\d+)/g,
  (_, n: string) => n.replace(/\d/g, digit => '⁰¹²³⁴⁵⁶⁷⁸⁹'[Number(digit)]));

function Schema({ design: d }: { design: Design }) {
  const witness = d.counterexample;
  const verdict = d.identical ? 'Polynomial identity' : witness ? 'Counterexample' : 'Open conjecture';
  return <section className={panel + ' flex flex-col gap-4'} aria-label="Schema and judgment">
    <div className="flex flex-wrap items-center justify-between gap-2">
      <p className={label}>Schema</p>
      <span className="text-xs text-slate-500">ℝ denotes the real numbers</span>
    </div>
    <fieldset className="min-w-0 border-y border-l border-indigo-400 px-4 pb-3 font-serif text-lg leading-7 text-slate-900">
      <legend className="px-2 font-semibold text-indigo-900">{d.schema}</legend>
      <p className="mt-1">{d.name} : ℝ</p>
      {d.functions.map(f => <p key={f.name}>{f.name} : ℝ → ℝ <span className="ml-2 text-indigo-900">:= λ{f.parameter}. {math(f.body)}</span></p>)}
      <div className="my-2 -ml-4 w-1/3 border-t border-indigo-400" />
      {d.assumptions.map((a, i) => <p key={i}>{math(a)}</p>)}
      <p className="mt-1 text-indigo-900"><span className="font-sans text-xs uppercase tracking-wider">Claim</span> {math(d.claim)}</p>
    </fieldset>
    <div aria-live="polite" className={'mt-auto rounded-lg px-4 py-3 ' + (d.identical ? 'bg-teal-50 text-teal-950' : 'bg-amber-50 text-amber-950')}>
      <p className="font-semibold">{verdict}</p>
      <p className="mt-1 text-sm leading-5">{d.identical
        ? 'Both sides reduce to ' + format(d.left.poly, d.name) + '. Their difference is zero for every real input.'
        : witness ? 'At ' + d.name + ' = ' + witness.x + ', the left side gives ' + witness.left + ' and the right gives ' + witness.right + '.'
          : 'The polynomials differ, but the sampled integers give no counterexample under the bounds.'}</p>
    </div>
  </section>;
}

function Pairs({ n }: { n: number }) {
  const points = Array.from({ length: n + 1 }, (_, i) => {
    const angle = 2 * Math.PI * i / (n + 1);
    return { x: (84 + 67 * Math.sin(angle)).toFixed(3), y: (84 - 67 * Math.cos(angle)).toFixed(3) };
  });
  return <figure className="flex items-center gap-4">
    <svg className="w-32 shrink-0 sm:w-40" viewBox="0 0 168 168" role="img" aria-label={n + ' new pairs in teal'}>
      {points.map((a, i) => points.slice(i + 1).map((b, j) =>
        <line key={j} x1={a.x} y1={a.y} x2={b.x} y2={b.y} stroke={i ? '#cbd5e1' : '#0d9488'} strokeWidth={i ? 1.4 : 2.5} />))}
      {points.map((p, i) => <circle key={i} cx={p.x} cy={p.y} r={i ? 5 : 8} fill={i ? '#334155' : '#0d9488'} stroke="white" strokeWidth="2" />)}
    </svg>
    <figcaption className={hint}>
      <strong className="block text-base text-teal-800">{n} new pairs</strong>
      The new member joins each of the {n} existing members once.
      <span className="mt-1 block font-mono text-xs">{n * (n - 1) / 2} + {n} = {n * (n + 1) / 2}</span>
    </figcaption>
  </figure>;
}

function Algebra({ design: d, pairs, row, choose }: CaseSelection & { design: Design; pairs: boolean }) {
  const [index, select] = useState(0);
  const [formula, write] = useState('');
  const targets = [...d.functions].reverse().map(f => ({ name: f.name + '(' + d.name + ')', poly: f.poly }))
    .concat([{ name: 'Left side', poly: d.left.poly }, { name: 'Right side', poly: d.right.poly }, { name: 'Left − right', poly: d.residual }]);
  const custom = index === -1;
  const active = Math.min(index, targets.length - 1);
  let poly = targets[active]?.poly;
  let issue = '';
  if (custom) {
    try { poly = calculate(d, formula); }
    catch (error) { issue = (error as Error).message; }
  }
  const operations = [
    { name: 'Expand', run: () => poly },
    { name: 'Derivative', run: () => derivative(poly) },
    { name: 'Forward difference', run: () => difference(poly) },
  ];
  return <div className="grid min-w-0 gap-5 lg:grid-cols-[1.15fr_1fr]">
    <div className="min-w-0">
      <label className="flex flex-wrap items-center gap-3 text-sm font-medium">Work on
        <select aria-label="Algebra expression" value={active} className="max-w-full rounded-lg border-slate-300 py-1 text-sm" onChange={e => {
          if (e.target.value === '-1' && !formula) write(d.claim.split('=')[0].trim());
          select(Number(e.target.value));
        }}>
          {targets.map((t, i) => <option key={i} value={i}>{t.name}</option>)}
          <option value="-1">Custom expression</option>
        </select>
      </label>
      {custom && <input aria-label="Custom expression" spellCheck={false} value={formula} onChange={e => write(e.target.value)}
        className="mt-2 w-full rounded-lg border-slate-300 font-mono text-sm" maxLength={500} />}
      {issue ? <p role="alert" className="my-2 text-sm text-amber-900">{issue}</p> : <dl className="mt-3 divide-y divide-slate-100">
        {operations.map(op => {
          try {
            const result = op.run();
            return <div key={op.name} className="flex flex-wrap items-baseline justify-between gap-2 py-2">
              <dt className="text-sm text-slate-600">{op.name}</dt>
              <dd className="font-serif text-xl text-indigo-900">{format(result, d.name)}</dd>
            </div>;
          } catch (e) { return <div key={op.name}><dt>{op.name}</dt><dd>{(e as Error).message}</dd></div>; }
        })}
      </dl>}
      <p className={hint}>The derivative measures the rate at a point. The forward difference subtracts f({d.name}) from f({d.name} + 1).</p>
    </div>
    <div className="min-w-0 rounded-lg bg-slate-50 p-4">
      {row ? <>
        <label className="flex items-center gap-4">
          <strong className="shrink-0 font-mono text-sm">{d.name} = {row.x}</strong>
          <input className="min-w-0 flex-1 accent-indigo-700" type="range" aria-label="Sample input"
            min={d.samples[0].x} max={d.samples.at(-1)!.x} value={row.x} onChange={e => choose(Number(e.target.value))} />
        </label>
        {pairs && active === 0 ? <Pairs n={row.x} /> : <dl className="mt-3 space-y-2 text-sm">
          {[['Expression', issue ? '—' : at(poly, row.x).text], ['Claim · left', row.left], ['Claim · right', row.right]].map(([k, v]) =>
            <div key={k} className="flex justify-between gap-3"><dt>{k}</dt><dd className="font-mono">{v}</dd></div>)}
          <div className={row.matches ? 'text-teal-800' : 'text-amber-800'}>{row.matches ? 'Both sides agree here.' : 'This input refutes the claim.'}</div>
        </dl>}
      </> : <p className={hint}>No integers between −6 and 12 meet these bounds.</p>}
    </div>
  </div>;
}

function Cases({ design: d, row: selected, choose }: CaseSelection & { design: Design }) {
  return <div>
    <p className={hint}>Testing integers from −6 to 12 that meet the bounds. A single disagreement refutes the claim. Agreement on this sample leaves the general question open.</p>
    <table className="mt-3 w-full table-fixed text-left text-sm tabular-nums">
      <thead><tr>{[d.name, 'Left', 'Right', 'Equal?'].map((s, i) => <th key={i} className="p-2">{s}</th>)}</tr></thead>
      <tbody>{d.samples.map(row => <tr key={row.x} className={row.matches ? 'border-t border-slate-100' : 'border-t border-amber-100 bg-amber-50 text-amber-950'}>
        <td><button type="button" aria-pressed={selected === row} onClick={() => choose(row.x)}
          className="w-full rounded p-2 text-left font-semibold text-blue-700 hover:underline aria-pressed:bg-blue-700 aria-pressed:text-white">{row.x}</button></td>
        {[row.left, row.right, row.matches ? 'Yes' : 'No'].map((v, i) => <td key={i} className="p-2">{v}</td>)}
      </tr>)}</tbody>
    </table>
    {!d.samples.length && <p className={hint}>No sample meets the bounds.</p>}
  </div>;
}

function HolExport({ design }: { design: Design }) {
  const [plan, select] = useState<HOL.Plan>(design.holPlan);
  const monitor = useWidgetMonitor('hol');
  let command: string;
  try { command = HOL.light(design.holModel, plan); }
  catch (error) { return <p role="alert" className={hint}>{(error as Error).message}</p>; }
  return <div className="space-y-3">
    <div className="flex flex-wrap items-center justify-between gap-2">
      <h3 className="font-semibold">Model · {design.holModel.name}</h3>
      <Choices label="HOL Light plan" options={{ goal: 'Goal command', REAL_FIELD: 'Proof command' }}
        value={plan} select={next => {
          select(next);
          monitor.local('Change HOL plan', next);
        }} />
    </div>
    <Output key={plan} text={command} hol />
  </div>;
}

function Output({ text, hol }: { text: string; hol: boolean }) {
  const [status, show] = useState('Copy');
  return <div className="space-y-3">
    <div className="flex flex-wrap items-center justify-between gap-2">
      <p className={hint}>{hol ? 'Copy the command into HOL Light. Studio exports the claim without checking it. Run g to open a goal or prove to attempt the proof.'
        : 'Local RSX reading · The schema, assumptions and claim are displayed as nested expressions.'}</p>
      <button className={action + ' bg-slate-100'} onClick={async () => {
        try { await navigator.clipboard.writeText(text); show('Copied'); } catch { show('Select the text to copy'); }
      }}><ClipboardDocumentIcon className="size-4" />{status}</button>
    </div>
    <pre tabIndex={0} className="overflow-auto rounded-lg bg-slate-950 p-4 text-sm leading-6 whitespace-pre-wrap text-cyan-100">{text}</pre>
  </div>;
}

type MaximaProps = Pick<MetaFrameInput, 'maxima'>;

function MaximaStudy({ source, design, maxima }: MaximaProps & { source: string; design: Design }) {
  const monitor = useWidgetMonitor('maxima');
  const lhs = design.claim.split('=')[0].trim();
  const [formula, write] = useState(lhs);
  const [op, choose] = useState<Operation>('ratsimp');
  const [busy, wait] = useState(false);
  const [result, show] = useState<Awaited<ReturnType<typeof maxima>>>();
  let request, error;
  try { request = prepareMaxima(source, formula, op); }
  catch (e) { error = (e as Error).message; }

  async function run() {
    wait(true);
    show(undefined);
    try {
      const result = await monitor.rpc('Run Maxima', 'MetaFrame · maxima',
        'Run ' + op + ' in a local Maxima process on the Studio server. No Kernel dispatch.', async () => {
          const reply = await maxima(source, formula, op);
          return { ok: !reply.error, reply };
        });
      show(result.reply);
    }
    catch { show({ error: 'Could not reach the Studio server.' }); }
    finally { wait(false); }
  }

  return <div className="space-y-4">
    <fieldset disabled={busy} className="min-w-0 space-y-3">
      <div className="flex flex-wrap items-center gap-3">
        <label className="flex min-w-0 grow flex-col gap-1 text-sm font-medium">SML expression
          <input className="rounded-lg border-slate-300 font-mono text-sm" value={formula} maxLength={500} spellCheck={false}
            onChange={e => { write(e.target.value); show(undefined); }} />
        </label>
        <button className={action + ' mt-5 bg-slate-100'} onClick={() => { write(lhs); show(undefined); }}>Use left side</button>
      </div>
      <Choices label="Maxima operation" options={{ ratsimp: 'ratsimp', expand: 'expand', factor: 'factor', diff: 'diff' }}
        value={op} select={value => { choose(value); show(undefined); }} />
      <p className={hint}>{transformations[op]} {design.name !== 'n' && <>Maxima uses <code>n</code> for <code>{design.name}</code>.</>}</p>
      {request ? <div className="flex flex-wrap items-center gap-3">
        <code className="min-w-0 grow rounded-lg bg-slate-950 p-3 text-sm text-cyan-100">{request.command};</code>
        <button className={action + ' bg-indigo-700 text-white hover:bg-indigo-800'} onClick={run}>
          {busy ? 'Running…' : 'Run Maxima'}
        </button>
      </div> : <p role="alert" className="text-sm text-amber-900">{error}</p>}
    </fieldset>
    {result?.error && <p role="alert" className="text-sm text-amber-900">{result.error}</p>}
    {request && result && 'tree' in result && <>
      <div role="status" className="grid gap-4 rounded-lg bg-slate-50 p-4 sm:grid-cols-2">
        <div><p className={label}>Maxima result</p><code className="mt-2 block text-lg">{result.text}</code></div>
        <div><p className={label}>Studio polynomial</p><p className="mt-1 font-serif text-xl">{result.normalized}</p>
          <p className={result.matches ? 'text-sm text-teal-800' : 'text-sm text-amber-900'}>
            {result.matches ? 'Exact coefficients agree.' : 'Disagreement. Studio expected ' + result.expected + '.'}
          </p>
        </div>
      </div>
      <div className="space-y-2">
        <h3 className="font-medium">Read the expression trees</h3>
        <p className={hint}>Read each list from its first operator. MPLUS adds, MTIMES multiplies, MEXPT raises a power and RAT represents a fraction. $N names the variable.</p>
        {[[ 'SML input in RSX', request.input ], [ 'Maxima Lisp result', result.tree ], [ 'Result in RSX', result.reading ]].map(([title, text]) =>
          <div key={title} className="grid min-w-0 gap-1 border-t border-slate-100 pt-2 text-sm sm:grid-cols-[10rem_1fr]">
            <strong>{title}</strong><code className="min-w-0 text-indigo-900">{text}</code>
          </div>)}
      </div>
    </>}
    <p className={hint}>Try <code>{design.name}^2 - 1</code> with <strong>factor</strong>. Look for two sums under one product.
      Studio checks the returned tree using exact arithmetic. HOL proofs remain separate.</p>
  </div>;
}

export function SmlDesigner({ maxima, perspective }: MaximaProps & { perspective?: string }) {
  const [draft, setDraft] = useState(initial);
  const [message, report] = useState('');
  const [revision, restart] = useState(0);
  const [tab, setTab] = useState<keyof typeof tabs>(
    perspective && Object.hasOwn(tabs, perspective) ? perspective as keyof typeof tabs : 'algebra');
  const monitor = useWidgetMonitor(cards[tab]);
  function select(next: keyof typeof tabs) {
    setTab(next);
    const url = new URL(window.location.href);
    url.searchParams.set('perspective', next);
    window.history.replaceState(null, '', url);
  }
  const editor = useRef<HTMLTextAreaElement>(null);
  const edited = useRef(false);
  const { source, example } = draft;
  const lesson = examples[example];
  const [point, choose] = useState(5);
  const result = useMemo(() => inspectSchema(source), [source]);
  const d = result.design;
  const selection = { row: d && sampleAt(d, point), choose: (input: number) => {
    choose(input);
    monitor.local('Select case', 'Input ' + input + ' · Shared by Algebra, Cases and Pure RSX.');
  } };

  function restore() {
    try {
      const value = localStorage.getItem(key);
      if (!value) { report('No saved schema in this browser.'); return; }
      const saved = JSON.parse(value);
      if (!Object.hasOwn(examples, saved.example) || typeof saved.source !== 'string' || saved.source.length > 3000) throw new Error();
      setDraft(saved); choose(5); restart(v => v + 1); report('Restored from this browser.');
    } catch { report('Could not read a saved schema.'); }
  }
  useEffect(() => {
    try { if (localStorage.getItem(key)) restore(); }
    catch { report('Browser storage is unavailable.'); }
  }, []);
  function edit(source: string) {
    edited.current = true;
    setDraft({ example, source });
    report('');
  }
  function insert(symbol: string) {
    const el = editor.current;
    if (!el) return;
    const { selectionStart: a, selectionEnd: b } = el;
    if (source.length - (b - a) + symbol.length > 3000) return;
    edit(source.slice(0, a) + symbol + source.slice(b));
    el.focus();
    requestAnimationFrame(() => el.setSelectionRange(a + symbol.length, a + symbol.length));
  }
  function save() {
    try {
      localStorage.setItem(key, JSON.stringify(draft));
      report('Saved in this browser.');
    } catch { report('Storage unavailable. Copy your source before leaving.'); }
  }

  return <section aria-label="SML Designer" className="space-y-4">
    <header className="flex flex-wrap items-center justify-between gap-3">
      <div>
        <p className="text-xs font-semibold uppercase tracking-widest text-indigo-700">Standard Modeling Language</p>
        <h2 className="mt-1 text-xl font-semibold">SML Designer</h2>
      </div>
      <div className="flex flex-wrap items-center gap-2">
        <select aria-label="SML example" className="rounded-lg border-slate-300 text-sm" value={example}
          onChange={e => {
            const next = e.target.value as Example;
            setDraft({ example: next, source: examples[next].source }); choose(5); select('algebra'); report('');
          }}>
          {Object.entries(examples).map(([id, item]) => <option key={id} value={id}>{item.title}</option>)}
        </select>
        <button className={action + ' text-slate-600'} onClick={restore}>Restore</button>
        <button className={action + ' bg-indigo-700 text-white hover:bg-indigo-800'} onClick={save}>
          <BookmarkIcon className="size-4" />Save schema</button>
      </div>
    </header>
    {message && <p role="status" className={hint}>{message}</p>}
    {source === lesson.source && <p className="text-base font-medium">{lesson.question}</p>}
    <div className="grid gap-4 lg:grid-cols-2">
      <section className="flex min-w-0 flex-col overflow-hidden rounded-xl bg-slate-950 text-white">
        <header className="flex items-center justify-between border-b border-slate-700 px-4 py-2">
          <span className="text-sm font-medium text-slate-200">SML source</span>
          <button className={action} onClick={() => { edit(lesson.source); edited.current = false; choose(5); restart(v => v + 1); select('algebra'); }}>
            <ArrowUturnLeftIcon className="size-4" />Reset example</button>
        </header>
        <textarea aria-label="SML source" ref={editor} aria-invalid={!d} spellCheck={false} maxLength={3000}
          className="min-h-52 w-full flex-1 resize-y border-0 bg-transparent px-4 py-3 font-mono text-sm leading-7 text-cyan-100 focus:ring-inset"
          rows={8} value={source} onChange={e => edit(e.target.value)}
          onBlur={() => {
            if (edited.current) monitor.local('Edit SML', d
              ? 'Rebuilt the RSX reading and ' + d.samples.length + ' sample cases.'
              : 'Invalid draft · Studio withheld the previous reading.');
            edited.current = false;
          }} />
        <div aria-label="Insert symbol" role="group" className="flex flex-wrap gap-1 border-t border-slate-700 p-2">
          {['λ', '→', ':=', '≥', '≤', '²', '³', '×'].map(s =>
            <button key={s} className="rounded-md bg-slate-800 px-3 py-1 font-mono hover:bg-indigo-700" onClick={() => insert(s)}>{s}</button>)}
        </div>
      </section>
      {d ? <Schema design={d} /> : <section className={panel + ' bg-amber-50'}>
        <h3 className="font-semibold text-amber-950">Check the schema</h3>
        <p className="mt-2 text-sm text-amber-900" role="alert">{result.error}</p>
        <p className={'mt-4 ' + hint}>Open the syntax guide below or reset the example. Results return when the source is valid.</p>
      </section>}
    </div>
    {source === lesson.source && <p className={hint}><strong className="text-slate-900">Try it.</strong> {lesson.try}</p>}
    {d && <section className={panel + ' space-y-4'}>
      <div className="flex flex-wrap items-center justify-between gap-2">
        <Choices label="SML perspective" options={tabs} value={tab} select={next => {
          monitor.local('Change perspective', tabs[tab] + ' → ' + tabs[next] + ' · Keep the SML draft.');
          select(next);
        }} />
        <span className="text-xs font-medium text-slate-500">{tab === 'hol' ? 'Export only · Unchecked' :
          tab === 'rsx' ? 'Local translation' : tab === 'maxima' ? 'Local Maxima · Run on demand' : 'Local evaluation · Exact fractions'}</span>
      </div>
      <div hidden={tab !== 'algebra'}><Algebra key={example + revision} design={d} pairs={source === examples.pairs.source} {...selection} /></div>
      {tab === 'maxima' && <MaximaStudy key={source} source={source} design={d} maxima={maxima} />}
      {tab === 'cases' && <Cases design={d} {...selection} />}
      {tab === 'hol' && <HolExport key={source} design={d} />}
      {tab === 'rsx' && <>
        <Output key={source} text={d.rsx} hol={false} />
        <p className={hint}>Studio evaluates both sides from the SML model. Change the input here and follow it into Cases or Algebra. The RSX text stays fixed.</p>
        <ClaimCase design={d} {...selection} />
      </>}
    </section>}
    <details className={panel + ' text-sm leading-6 text-slate-600'}>
      <summary className="cursor-pointer font-medium text-slate-900">SML syntax and scope</summary>
      <p className="mt-3">Read the schema above the line for declarations and below it for assumptions and the claim.
        The claim is the equality we want to establish.</p>
      <p className="mt-2">Declare one real variable and up to six functions. A function can use its own parameter
        and earlier functions. Write <code>f : real → real := λx. x^2</code> and apply it with <code>f(n + 1)</code>.
        Type a backslash for λ, <code>-&gt;</code> for → and <code>&gt;=</code> for ≥.</p>
      <p className="mt-2">Use integer coefficients, +, −, *, division by nonzero constants and powers from 0 to 24.
        The optional where section accepts one comparison per line against an integer. The claim is one equality.
        Algebra compares polynomials over all real inputs. The bounds restrict Cases and appear in the HOL goal.</p>
      <p className="mt-2">Save schema replaces one local draft. Switching examples replaces unsaved edits.
        HOL Light export inlines functions as typed lambdas and adds v_ to variable names.</p>
    </details>
  </section>;
}
