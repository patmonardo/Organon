import { useState } from 'react';
import Link from 'next/link';
import { TokenStrip } from '@sdk/graphics/text/token-strip';
import type { LogicFrameModel } from '@/controller/logicframe';
import { catalog, directory } from '@/data/metaframe/supplier-coverage';
import { field, Json, message, primary, secondary } from '../operations';
import { useWidgetMonitor } from '../monitor/widgets';

const examples = ['Who supplies paper?', 'What does Alder Paper Co. supply?', 'Which suppliers offer boxes?', 'Who supplies Alder?'];
const card = 'min-w-0 space-y-3 rounded-xl border border-slate-200 bg-white p-5';
const heading = 'text-xs font-semibold uppercase tracking-widest text-slate-500';
type Reply = Awaited<ReturnType<LogicFrameModel['askSupplier']>>;

function GrammarInput({ question, plan }: { question: string; plan: Extract<Reply, { ok: true }>['plan'] }) {
  const monitor = useWidgetMonitor('questions');
  const [selected, select] = useState(0);
  const word = plan.terminals[selected];
  return <div className="space-y-2">
    <h4 className="font-medium">Select a token to follow it into the grammar</h4>
    <TokenStrip source={question} tokens={plan.tokens} selected={selected} onSelect={i => {
      select(i);
      monitor.local('Inspect grammar input', 'Token ' + (i + 1) + (plan.terminals[i] === null ? ' omitted before parsing.' : ' passed to the parser.'));
    }} />
    <p aria-live="polite" className="text-slate-600">
      {word === null ? 'Studio omits this punctuation before parsing the question.'
        : <>Studio sends <strong>{word}</strong> to the parser in lowercase.</>}
    </p>
    <div className="flex flex-wrap gap-1" aria-label="Grammar input">
      {plan.terminals.map((term, i) => term !== null && <code key={i}
        className={'rounded px-1.5 ' + (i === selected ? 'bg-teal-800 text-white' : 'bg-slate-100')}>{term}</code>)}
    </div>
  </div>;
}

export function SupplierQuestions({ askSupplier }: Pick<LogicFrameModel, 'askSupplier'>) {
  const monitor = useWidgetMonitor('questions');
  const [question, write] = useState(examples[0]);
  const [reply, show] = useState<Extract<Reply, { ok: true }>>();
  const [error, fail] = useState('');
  const [busy, wait] = useState(false);
  const plan = reply?.plan;
  const result = reply?.evidence;
  function edit(value: string) {
    write(value);
    show(undefined);
    fail('');
  }
  async function ask(execute: boolean) {
    wait(true);
    fail('');
    show(undefined);
    try {
      const response = await monitor.rpc(execute ? 'Run in Oculus' : 'Read question', 'LogicFrameController.askSupplier',
        execute ? 'Read the question, select offers and check the returned IDs.' : 'Tokenize and parse before binding a tool.',
        id => askSupplier(question, execute, id));
      if (!response.ok) throw response.error;
      show(response);
    } catch (e) { fail(message(e)); }
    finally { wait(false); }
  }

  return <section className="space-y-4 text-sm leading-6" aria-label="Supplier questions">
    <header>
      <h2 className="text-xl font-semibold">Ask the supplier directory</h2>
      <p className="mt-1 text-slate-600">Paper can name a product or occur inside a supplier’s name. See how a feature grammar
        tells them apart. Uses the <Link className="text-blue-700 underline" href="/metaframe?study=relations">sample offers</Link> only.</p>
    </header>
    <fieldset className={card} disabled={busy}>
      <div className="flex flex-wrap gap-2">{examples.map(q =>
        <button type="button" className={secondary} key={q} aria-pressed={question === q} onClick={() => edit(q)}>{q}</button>)}</div>
      <form className="flex flex-wrap items-end gap-3" action={() => ask(false)}>
        <label className="min-w-0 flex-1 basis-72 font-medium">Question
          <input className={field} value={question} maxLength={160} onChange={e => edit(e.target.value)} />
        </label>
        <button className={primary} disabled={!question.trim()}>Read question</button>
      </form>
      <details className="text-slate-600">
        <summary className="cursor-pointer font-medium text-blue-700">Which words can I use?</summary>
        <p>Who supplies [product]? · Which suppliers offer [product]? · What does [supplier] supply?</p>
        <p>Products · {catalog.join(', ')}</p>
        <p>Suppliers · {directory.map(s => s.name).join(', ')}. You can also use the first word of a name.</p>
      </details>
    </fieldset>
    {busy && <p role="status">Working on the question…</p>}
    {error && <p role="alert" className="rounded-lg bg-amber-50 p-4 text-amber-950">{error}</p>}
    {plan && <div className="grid gap-4 lg:grid-cols-2">
      <section className={card}>
        <h3 className={heading}>1 · LogicFrame Language</h3>
        <div className="flex flex-wrap items-center gap-2">
          <strong className="rounded-md bg-indigo-50 px-3 py-1 text-indigo-900">{plan.entity.name}</strong>
          <span>{plan.argument} · ID {plan.index}</span>
        </div>
        <code className="block font-semibold text-indigo-900">{plan.tool}({plan.argument}) → Set&lt;{plan.returns}&gt;</code>
        <p>The noun phrase fills the {plan.field} argument. The question asks for the {plan.project} at the other end of each offer.</p>
        <GrammarInput question={question} plan={plan} />
        <Json title="Tokenize · tokens and UTF-8 byte spans" value={plan.tokens} />
        <details>
          <summary className="cursor-pointer font-medium text-blue-700">Parse · words and feature grammar</summary>
          <pre className="overflow-auto rounded-lg bg-slate-50 p-3 text-xs leading-5">{plan.grammar}</pre>
        </details>
        <Json title="Root features · tool and entity ID" value={plan.features} />
        <pre className="overflow-auto rounded-lg bg-slate-50 p-3 text-xs leading-5">{plan.tree}</pre>
      </section>
      <section className={card}>
        <h3 className={heading}>2 · MetaFrame and Oculus</h3>
        <p>MetaFrame first keeps only offers where <code>{plan.field} = {JSON.stringify(plan.entity.key)}</code>.
          GQL then reads the selected links and returns {plan.project} IDs.</p>
        <pre className="overflow-auto rounded-lg bg-slate-950 p-3 text-sm whitespace-pre-wrap text-cyan-100">{plan.query.replace(' RETURN ', '\nRETURN ')}</pre>
        <Json title="Inspect the MetaFrame Model, Feature and Plan" value={plan.program} />
        <button className={primary} onClick={() => ask(true)}>Run in Oculus</button>
      </section>
    </div>}
    {result && plan && <section className={card}>
      <h3 className={heading}>3 · Checked against the sample offers</h3>
      <ul role="status" className="flex flex-wrap gap-3">{result.answers.map(a =>
        <li key={a.id} className="rounded-lg bg-teal-50 px-3 py-2 font-semibold text-teal-900">{a.name}
          <span className="ml-2 text-xs font-normal">ID {a.id}</span></li>)}</ul>
      <p>{result.edges.length} matching offers · {result.receipt.pluginId} · {result.receipt.judgment}</p>
      <Json title="Inspect the selected links and Oculus receipt" value={result} />
    </section>}
  </section>;
}
